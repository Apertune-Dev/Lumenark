//! Exact JSON-RPC frame budgets for rendered MCP responses.

use std::collections::HashMap;
use std::error::Error as StdError;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use rmcp::{
    ErrorData,
    model::{ClientRequest, JsonRpcError, JsonRpcMessage, RequestId},
    service::{RoleServer, RxJsonRpcMessage, TxJsonRpcMessage},
    transport::Transport,
};
use serde_json::json;

pub(crate) const TOOL_FRAME_BUDGET: usize = 8 * 1024 * 1024;
pub(crate) const THUMBNAIL_FRAME_BUDGET: usize = 2 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum RenderFrameTransportError<E>
where
    E: StdError + Send + Sync + 'static,
{
    #[error(transparent)]
    Inner(E),
    #[error("cannot serialize a JSON-RPC frame: {0}")]
    Json(serde_json::Error),
    #[error(
        "render response is {actual} bytes; the {budget}-byte frame cannot echo its request ID"
    )]
    FrameTooLarge { actual: usize, budget: usize },
    #[error("the MCP transport is closed")]
    Closed,
}

impl<E> From<serde_json::Error> for RenderFrameTransportError<E>
where
    E: StdError + Send + Sync + 'static,
{
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// Wrap a server transport with exact outgoing budgets for render and search calls.
/// Other requests and responses pass through unchanged.
type Pending = Arc<Mutex<HashMap<RequestId, Option<usize>>>>;

pub struct RenderFrameTransport<T> {
    inner: Option<T>,
    pending: Pending,
    close_pending: bool,
    close_signal: Arc<AtomicBool>,
}

enum Outgoing<T, F, E> {
    Send(F),
    Close(Option<T>, E),
    Fail(E),
}

fn response_id(item: &TxJsonRpcMessage<RoleServer>) -> Option<RequestId> {
    match item {
        JsonRpcMessage::Response(response) => Some(response.id.clone()),
        JsonRpcMessage::Error(error) => error.id.clone(),
        _ => None,
    }
}

fn is_thumbnail_uri(uri: &str) -> bool {
    uri.starts_with("lumenark://image/") && uri.ends_with("/thumbnail")
}

fn has_tool_frame_budget(name: &str) -> bool {
    matches!(name, "develop_export_render" | "library_search")
}

impl<T> RenderFrameTransport<T> {
    pub fn new(inner: T) -> Self {
        Self {
            inner: Some(inner),
            pending: Arc::new(Mutex::new(HashMap::new())),
            close_pending: false,
            close_signal: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Signaled for server-initiated fatal closure, which may need to interrupt
    /// a blocking stdio runtime rather than wait for client EOF.
    pub fn close_signal(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.close_signal)
    }

    fn pending_budget(&self, id: &RequestId) -> Option<Option<usize>> {
        self.pending
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(id)
            .copied()
    }

    fn completion(&self, item: &TxJsonRpcMessage<RoleServer>) -> Option<(RequestId, Pending)> {
        let id = response_id(item)?;
        let pending = Arc::clone(&self.pending);
        let tracked = pending
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(&id);
        tracked.then_some((id, pending))
    }
}

impl<T> RenderFrameTransport<T>
where
    T: Transport<RoleServer>,
    T::Error: StdError + Send + Sync + 'static,
{
    fn budget(request: &ClientRequest) -> Option<usize> {
        match request {
            ClientRequest::CallToolRequest(call) if has_tool_frame_budget(&call.params.name) => {
                Some(TOOL_FRAME_BUDGET)
            }
            ClientRequest::ReadResourceRequest(read) if is_thumbnail_uri(&read.params.uri) => {
                Some(THUMBNAIL_FRAME_BUDGET)
            }
            ClientRequest::CustomRequest(custom) => {
                let params = custom.params.as_ref()?;
                match custom.method.as_str() {
                    "tools/call"
                        if params
                            .get("name")
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(has_tool_frame_budget) =>
                    {
                        Some(TOOL_FRAME_BUDGET)
                    }
                    "resources/read"
                        if params
                            .get("uri")
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(is_thumbnail_uri) =>
                    {
                        Some(THUMBNAIL_FRAME_BUDGET)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn prepare(
        &mut self,
        item: TxJsonRpcMessage<RoleServer>,
    ) -> Result<TxJsonRpcMessage<RoleServer>, RenderFrameTransportError<T::Error>> {
        let id = response_id(&item);
        let Some(budget) = id.as_ref().and_then(|id| self.pending_budget(id)) else {
            return Ok(item);
        };
        let Some(budget) = budget else {
            return Ok(item);
        };
        let actual = frame_len(&item)?;
        if actual <= budget {
            return Ok(item);
        }

        let error = |id| {
            JsonRpcMessage::Error(JsonRpcError::new(
                id,
                ErrorData::internal_error(
                    format!("render response is {actual} bytes; the frame limit is {budget}"),
                    Some(json!({
                        "kind": "response_too_large",
                        "actual": actual,
                        "limit": budget,
                    })),
                ),
            ))
        };
        let with_id = error(id.clone());
        if frame_len(&with_id)? <= budget {
            return Ok(with_id);
        }
        self.close_pending = true;
        self.close_signal.store(true, Ordering::Release);
        Err(RenderFrameTransportError::FrameTooLarge { actual, budget })
    }
}

fn frame_len<T>(message: &T) -> Result<usize, serde_json::Error>
where
    T: serde::Serialize,
{
    Ok(serde_json::to_vec(message)?.len().saturating_add(1))
}

impl<T> Transport<RoleServer> for RenderFrameTransport<T>
where
    T: Transport<RoleServer> + 'static,
    T::Error: StdError + Send + Sync + 'static,
{
    type Error = RenderFrameTransportError<T::Error>;

    fn send(
        &mut self,
        item: TxJsonRpcMessage<RoleServer>,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send + 'static {
        let completion = self.completion(&item);
        let outgoing = match self.prepare(item) {
            Ok(item) => match self.inner.as_mut() {
                Some(inner) => Outgoing::Send(inner.send(item)),
                None => Outgoing::Fail(RenderFrameTransportError::Closed),
            },
            Err(error @ RenderFrameTransportError::FrameTooLarge { .. }) => {
                Outgoing::Close(self.inner.take(), error)
            }
            Err(error) => Outgoing::Fail(error),
        };
        async move {
            match outgoing {
                Outgoing::Send(pending) => {
                    let result = pending.await.map_err(RenderFrameTransportError::Inner);
                    if result.is_ok()
                        && let Some((id, pending)) = completion
                    {
                        // The ID remains outstanding through the actual flush, not
                        // merely through response preparation.
                        pending
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                            .remove(&id);
                    }
                    result
                }
                Outgoing::Close(mut inner, error) => {
                    if let Some(inner) = inner.as_mut() {
                        // Preserve the frame error, but never leave the peer waiting.
                        let _ = inner.close().await;
                    }
                    Err(error)
                }
                Outgoing::Fail(error) => Err(error),
            }
        }
    }

    async fn receive(&mut self) -> Option<RxJsonRpcMessage<RoleServer>> {
        if self.close_pending {
            return None;
        }
        let inner = self.inner.as_mut()?;
        let message = inner.receive().await?;
        if let JsonRpcMessage::Request(request) = &message {
            let duplicate = self
                .pending
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .contains_key(&request.id);
            if duplicate {
                // Reusing an outstanding ID makes responses ambiguous and can
                // associate the wrong frame budget. Close instead of dispatching it.
                tracing::warn!("closing MCP session after a duplicate outstanding request ID");
                self.close_pending = true;
                self.close_signal.store(true, Ordering::Release);
                return None;
            }
            let budget = Self::budget(&request.request);
            // Keep every ID until its response is flushed, including after
            // cancellation, so late responses cannot remove or inherit a budget.
            self.pending
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(request.id.clone(), budget);
        }
        Some(message)
    }

    fn close(&mut self) -> impl Future<Output = Result<(), Self::Error>> + Send {
        let inner = self.inner.take();
        async move {
            match inner {
                Some(mut inner) => inner
                    .close()
                    .await
                    .map_err(RenderFrameTransportError::Inner),
                None => Ok(()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::io;
    use std::sync::Arc;

    use serde_json::Value;
    use tokio::sync::Notify;

    use super::*;

    #[derive(Default)]
    struct MockTransport {
        incoming: VecDeque<RxJsonRpcMessage<RoleServer>>,
        send_started: Option<Arc<Notify>>,
        send_release: Option<Arc<Notify>>,
    }

    impl Transport<RoleServer> for MockTransport {
        type Error = io::Error;

        fn send(
            &mut self,
            _item: TxJsonRpcMessage<RoleServer>,
        ) -> impl Future<Output = Result<(), Self::Error>> + Send + 'static {
            let started = self.send_started.clone();
            let release = self.send_release.clone();
            async move {
                if let Some(started) = started {
                    started.notify_one();
                }
                if let Some(release) = release {
                    release.notified().await;
                }
                Ok(())
            }
        }

        async fn receive(&mut self) -> Option<RxJsonRpcMessage<RoleServer>> {
            self.incoming.pop_front()
        }

        fn close(&mut self) -> impl Future<Output = Result<(), Self::Error>> + Send {
            std::future::ready(Ok(()))
        }
    }

    fn message(value: Value) -> RxJsonRpcMessage<RoleServer> {
        serde_json::from_value(value).unwrap()
    }

    fn request(id: &str, method: &str, params: Value) -> RxJsonRpcMessage<RoleServer> {
        message(json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        }))
    }

    fn request_id(id: &str) -> RequestId {
        serde_json::from_value(json!(id)).unwrap()
    }

    fn error_message(id: RequestId, data: Value) -> TxJsonRpcMessage<RoleServer> {
        JsonRpcMessage::Error(JsonRpcError::new(
            Some(id),
            ErrorData::internal_error("original error", Some(data)),
        ))
    }

    #[test]
    fn malformed_typed_render_params_keep_their_frame_budget() {
        let value = json!({
            "jsonrpc": "2.0",
            "id": "tool",
            "method": "tools/call",
            "params": {"name": "develop_export_render", "arguments": []}
        });
        let JsonRpcMessage::Request(request) = message(value) else {
            panic!("expected a request");
        };
        assert!(matches!(&request.request, ClientRequest::CustomRequest(_)));
        assert_eq!(
            RenderFrameTransport::<MockTransport>::budget(&request.request),
            Some(TOOL_FRAME_BUDGET)
        );

        let thumbnail = "lumenark://image/00000000-0000-0000-0000-000000000000/thumbnail";
        for (method, params, expected) in [
            (
                "tools/call",
                json!({"name": "develop_export_render", "arguments": []}),
                Some(TOOL_FRAME_BUDGET),
            ),
            (
                "resources/read",
                json!({"uri": thumbnail}),
                Some(THUMBNAIL_FRAME_BUDGET),
            ),
            (
                "tools/call",
                json!({"name": "library_search", "arguments": []}),
                Some(TOOL_FRAME_BUDGET),
            ),
        ] {
            let request =
                ClientRequest::CustomRequest(rmcp::model::CustomRequest::new(method, Some(params)));
            assert_eq!(
                RenderFrameTransport::<MockTransport>::budget(&request),
                expected
            );
        }
    }

    #[tokio::test]
    async fn duplicate_outstanding_ids_close_without_replacing_the_original_budget() {
        let id = request_id("same");
        let first = request(
            "same",
            "resources/read",
            json!({"uri": "lumenark://image/00000000-0000-0000-0000-000000000000/thumbnail"}),
        );
        let cancelled = message(json!({
            "jsonrpc": "2.0",
            "method": "notifications/cancelled",
            "params": {"requestId": "same"},
        }));
        let duplicate = request(
            "same",
            "tools/call",
            json!({"name": "develop_export_render", "arguments": {}}),
        );
        let mock = MockTransport {
            incoming: VecDeque::from([first, cancelled, duplicate]),
            ..MockTransport::default()
        };
        let mut transport = RenderFrameTransport::new(mock);
        let close_signal = transport.close_signal();

        assert!(transport.receive().await.is_some());
        assert_eq!(
            transport.pending_budget(&id),
            Some(Some(THUMBNAIL_FRAME_BUDGET))
        );
        assert!(transport.receive().await.is_some());
        assert_eq!(
            transport.pending_budget(&id),
            Some(Some(THUMBNAIL_FRAME_BUDGET)),
            "cancellation must not discard late-response protection"
        );
        assert!(transport.receive().await.is_none());
        assert_eq!(
            transport.pending_budget(&id),
            Some(Some(THUMBNAIL_FRAME_BUDGET)),
            "a duplicate must not overwrite the original budget"
        );
        assert!(close_signal.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn an_id_can_be_reused_after_its_response() {
        let id = request_id("7");
        let first = request("7", "tools/list", json!({}));
        let second = request("7", "tools/list", json!({}));
        let mock = MockTransport {
            incoming: VecDeque::from([first, second]),
            ..MockTransport::default()
        };
        let mut transport = RenderFrameTransport::new(mock);

        assert!(transport.receive().await.is_some());
        assert_eq!(transport.pending_budget(&id), Some(None));
        transport
            .send(error_message(id.clone(), Value::Null))
            .await
            .unwrap();
        assert_eq!(transport.pending_budget(&id), None);
        assert!(transport.receive().await.is_some());
    }

    #[tokio::test]
    async fn duplicate_id_is_rejected_while_the_response_send_is_pending() {
        let id = request_id("blocked");
        let first = request(
            "blocked",
            "tools/call",
            json!({"name": "develop_export_render", "arguments": {}}),
        );
        let duplicate = request("blocked", "tools/list", json!({}));
        let started = Arc::new(Notify::new());
        let release = Arc::new(Notify::new());
        let mock = MockTransport {
            incoming: VecDeque::from([first, duplicate]),
            send_started: Some(Arc::clone(&started)),
            send_release: Some(Arc::clone(&release)),
        };
        let mut transport = RenderFrameTransport::new(mock);
        let close_signal = transport.close_signal();
        assert!(transport.receive().await.is_some());

        let send = tokio::spawn(transport.send(error_message(id.clone(), Value::Null)));
        started.notified().await;
        assert_eq!(
            transport.pending_budget(&id),
            Some(Some(TOOL_FRAME_BUDGET)),
            "preparing a response must not release its ID"
        );

        assert!(transport.receive().await.is_none());
        assert!(close_signal.load(Ordering::Acquire));
        assert_eq!(
            transport.pending_budget(&id),
            Some(Some(TOOL_FRAME_BUDGET)),
            "a blocked or failed send must not make the ID reusable"
        );
        release.notify_one();
        send.await.unwrap().unwrap();
    }

    #[test]
    fn oversized_error_is_replaced_with_an_echoed_id_when_it_fits() {
        let id_text = "x".repeat(THUMBNAIL_FRAME_BUDGET - 32 * 1024);
        let id = RequestId::String(id_text.clone().into());
        let mut transport = RenderFrameTransport::new(MockTransport::default());
        transport
            .pending
            .lock()
            .unwrap()
            .insert(id.clone(), Some(THUMBNAIL_FRAME_BUDGET));
        let item = error_message(id, json!({"blob": "x".repeat(64 * 1024)}));

        let prepared = transport.prepare(item).unwrap();
        let value = serde_json::to_value(&prepared).unwrap();
        assert_eq!(value.get("id"), Some(&json!(id_text)));
        assert_eq!(
            value.pointer("/error/data/kind"),
            Some(&json!("response_too_large"))
        );
        assert!(frame_len(&prepared).unwrap() <= THUMBNAIL_FRAME_BUDGET);
    }

    #[test]
    fn unechoable_errors_return_a_transport_error_for_both_budgets() {
        for budget in [THUMBNAIL_FRAME_BUDGET, TOOL_FRAME_BUDGET] {
            let id = RequestId::String("x".repeat(budget + 1).into());
            let mut transport = RenderFrameTransport::new(MockTransport::default());
            transport
                .pending
                .lock()
                .unwrap()
                .insert(id.clone(), Some(budget));
            let item = error_message(id, json!({"blob": "x"}));

            assert!(matches!(
                transport.prepare(item),
                Err(RenderFrameTransportError::FrameTooLarge {
                    budget: actual_budget,
                    ..
                }) if actual_budget == budget
            ));
        }
    }
}
