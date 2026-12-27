//! Production reqwest transport for curated model downloads.

use std::future::Future;
use std::time::Duration;

use async_trait::async_trait;
use lumenark_ai::{ModelDownloadError, model_url_origin};
use reqwest::{Url, header};
use tokio_util::sync::CancellationToken;

use crate::ai::model_download::{ModelDownloadTransport, TransportResponse};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const IO_TIMEOUT: Duration = Duration::from_secs(60);

pub(crate) struct ReqwestModelTransport {
    client: reqwest::Client,
}

impl ReqwestModelTransport {
    pub(crate) fn new() -> Result<Self, ModelDownloadError> {
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(CONNECT_TIMEOUT)
            .tls_built_in_native_certs(false)
            .build()
            .map_err(|error| ModelDownloadError::Transport(error.to_string()))?;
        Ok(Self { client })
    }

    fn build_request(&self, url: &Url) -> reqwest::RequestBuilder {
        self.client
            .get(url.clone())
            .header(header::USER_AGENT, "Lumenark")
    }
}

#[async_trait]
impl ModelDownloadTransport for ReqwestModelTransport {
    type Response = reqwest::Response;

    async fn request(
        &self,
        url: &Url,
        cancellation: &CancellationToken,
    ) -> Result<TransportResponse<Self::Response>, ModelDownloadError> {
        if cancellation.is_cancelled() {
            return Err(ModelDownloadError::Cancelled);
        }
        let request = self.build_request(url).send();
        let timeout_message = format!("request to {} timed out", model_url_origin(url));
        let response = with_io_timeout(request, cancellation, IO_TIMEOUT, &timeout_message)
            .await?
            .map_err(|error| request_error(url, error))?;
        let status = response.status().as_u16();
        let content_length = response.content_length();
        let location = response
            .headers()
            .get(header::LOCATION)
            .map(|value| {
                value.to_str().map(str::to_owned).map_err(|_| {
                    ModelDownloadError::Transport("invalid redirect location".to_string())
                })
            })
            .transpose()?;
        Ok(TransportResponse {
            status,
            content_length,
            location,
            response,
        })
    }

    async fn next_chunk(
        &self,
        response: &mut Self::Response,
        cancellation: &CancellationToken,
    ) -> Result<Option<Vec<u8>>, ModelDownloadError> {
        if cancellation.is_cancelled() {
            return Err(ModelDownloadError::Cancelled);
        }
        let chunk = with_io_timeout(
            response.chunk(),
            cancellation,
            IO_TIMEOUT,
            "download made no progress for 60 seconds",
        )
        .await?
        .map_err(|error| {
            ModelDownloadError::Transport(format!("response body failed: {}", error.without_url()))
        })?;
        Ok(chunk.map(|chunk| chunk.to_vec()))
    }
}

pub(crate) async fn with_io_timeout<F>(
    future: F,
    cancellation: &CancellationToken,
    timeout: Duration,
    timeout_message: &str,
) -> Result<F::Output, ModelDownloadError>
where
    F: Future,
{
    if cancellation.is_cancelled() {
        return Err(ModelDownloadError::Cancelled);
    }
    tokio::select! {
        _ = cancellation.cancelled() => Err(ModelDownloadError::Cancelled),
        result = tokio::time::timeout(timeout, future) => {
            result.map_err(|_| ModelDownloadError::Transport(timeout_message.to_string()))
        }
    }
}

fn request_error(url: &Url, error: reqwest::Error) -> ModelDownloadError {
    ModelDownloadError::Transport(format!(
        "{}: {}",
        model_url_origin(url),
        error.without_url()
    ))
}

#[cfg(test)]
mod tests {
    use std::future::pending;

    use super::*;

    #[test]
    fn request_headers_are_constant_and_credential_free() {
        let transport = ReqwestModelTransport::new().expect("client should build");
        let url = Url::parse("https://example.com/model.onnx").unwrap();
        let request = transport
            .build_request(&url)
            .build()
            .expect("request should build");

        assert_eq!(
            request.headers().get(header::USER_AGENT).unwrap(),
            "Lumenark"
        );
        for name in [header::AUTHORIZATION, header::COOKIE, header::REFERER] {
            assert!(request.headers().get(name).is_none());
        }
    }

    #[tokio::test]
    async fn stalled_io_times_out() {
        let result = with_io_timeout(
            pending::<()>(),
            &CancellationToken::new(),
            Duration::from_millis(10),
            "stalled",
        )
        .await;

        assert!(matches!(
            result,
            Err(ModelDownloadError::Transport(message)) if message == "stalled"
        ));
    }

    #[tokio::test]
    async fn stalled_io_observes_cancellation() {
        let cancellation = CancellationToken::new();
        let task_cancellation = cancellation.clone();
        let task = tokio::spawn(async move {
            with_io_timeout(
                pending::<()>(),
                &task_cancellation,
                Duration::from_secs(60),
                "unused",
            )
            .await
        });
        tokio::task::yield_now().await;
        cancellation.cancel();

        assert!(matches!(
            task.await.expect("timeout task should not panic"),
            Err(ModelDownloadError::Cancelled)
        ));
    }
}
