use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};

use super::*;

const KEY: &str = "sk-secret-1234";

struct Keys(Result<ApiKey, String>);

impl ApiKeySource for Keys {
    fn api_key(&self, reference: &str) -> Result<ApiKey, String> {
        assert!(reference.starts_with("keychain:"));
        self.0.clone()
    }
}

struct Received {
    /// Method and path.
    line: String,
    /// In lower case.
    headers: String,
    body: Value,
}

fn receive(stream: &TcpStream) -> Received {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let (mut headers, mut length) = (String::new(), 0);
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        if header.trim().is_empty() {
            break;
        }
        if let Some(value) = header.to_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        }
        headers += &header;
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    Received {
        line: line.trim().trim_end_matches(" HTTP/1.1").to_string(),
        headers,
        body: serde_json::from_slice(&body).unwrap_or_default(),
    }
}

/// A server that sends these answers one after another: status, further headers, and content.
fn serve(answers: Vec<(u16, &'static str, String)>) -> (String, Receiver<Received>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", listener.local_addr().unwrap());
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        for (status, headers, body) in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = sender.send(receive(&stream));
            let length = body.len();
            let head = format!("HTTP/1.1 {status} X\r\nContent-Length: {length}\r\n{headers}");
            write!(stream, "{head}Connection: close\r\n\r\n{body}").unwrap();
        }
    });
    (address, receiver)
}

/// Settings with a key that was entered for this server.
fn config(kind: HostedKind, endpoint: &str, model: &str) -> ProviderConfig {
    let mut config = ProviderConfig {
        endpoint: Some(endpoint.into()),
        model: Some(model.into()),
        ..ProviderConfig::default()
    };
    let name = HostedProvider::key_name(kind, &config);
    config.api_key_ref = name.map(|name| format!("keychain:{name}"));
    config
}

fn provider(kind: HostedKind, config: &ProviderConfig) -> HostedProvider {
    let keys = Arc::new(Keys(Ok(ApiKey::new(KEY).unwrap())));
    let mut provider = HostedProvider::new(kind, config, keys).unwrap();
    provider.first_delay = Duration::from_millis(1);
    provider
}

fn request(cancellation: CancellationToken) -> AiRequest {
    let image = ImagePayload {
        bytes: b"photo".to_vec(),
        media_type: "image/jpeg",
        width: 1,
        height: 1,
    };
    AiRequest {
        capability: AiCapability::AutoTagging,
        image: Some(image),
        parameters: Value::Null,
        cancellation,
    }
}

async fn tags(provider: &HostedProvider) -> Result<Vec<String>, AiError> {
    match provider
        .run(request(CancellationToken::new()))
        .await?
        .result
    {
        AiResult::Tags(tags) => Ok(tags),
        _ => panic!("wrong kind of result"),
    }
}

fn chat(text: &str) -> String {
    json!({"choices": [{"finish_reason": "stop", "message": {"content": text}}]}).to_string()
}

#[tokio::test]
async fn test_keywords_from_servers_like_openai() {
    for kind in [HostedKind::Mistral, HostedKind::OpenAiCompatible] {
        let (address, received) = serve(vec![(200, "", chat("sea, dog"))]);
        let provider = provider(kind, &config(kind, &address, "small"));
        assert_eq!(tags(&provider).await.unwrap(), ["sea", "dog"]);
        let received = received.recv().unwrap();
        assert_eq!(received.line, "POST /v1/chat/completions");
        let key = format!("authorization: Bearer {KEY}");
        assert!(received.headers.contains(&key), "{}", received.headers);
        assert_eq!(received.body["model"], "small");
        let content = &received.body["messages"][0]["content"];
        assert_eq!(content[0]["text"], keywords::PROMPT);
        let url = &content[1]["image_url"]["url"];
        assert_eq!(url, "data:image/jpeg;base64,cGhvdG8=");
    }
}

#[tokio::test]
async fn test_keywords_from_claude() {
    let content = json!([
        {"type": "thinking", "thinking": ""},
        {"type": "text", "text": "sea, dog"},
    ]);
    let answer = json!({"stop_reason": "end_turn", "content": content}).to_string();
    let (address, received) = serve(vec![(200, "", answer)]);
    let provider = provider(
        HostedKind::Anthropic,
        &config(HostedKind::Anthropic, &address, ""),
    );
    assert_eq!(tags(&provider).await.unwrap(), ["sea", "dog"]);
    let received = received.recv().unwrap();
    assert_eq!(received.line, "POST /v1/messages");
    assert!(received.headers.contains(&format!("x-api-key: {KEY}")));
    assert!(received.headers.contains("anthropic-version: 2026-10-21"));
    assert!(!received.headers.contains("anthropic-beta"));
    let body = &received.body;
    assert_eq!(body["model"], "claude-opus-5-6");
    assert_eq!(body["output_config"]["effort"], "low");
    let image = &body["messages"][0]["content"][0]["source"];
    let expected = json!({"type": "base64", "media_type": "image/jpeg", "data": "cGhvdG8="});
    assert_eq!(*image, expected);
}

#[test]
fn test_only_new_models_of_claude_get_new_options() {
    let image = request(CancellationToken::new()).image.unwrap();
    for (endpoint, model, fallback, effort) in [
        ("", "", true, true),
        (
            "https://api.anthropic.com/v1/",
            "claude-sonnet-5-6",
            true,
            true,
        ),
        ("", "claude-haiku-5-5", false, true),
        ("", "claude-haiku-4-5", false, false),
        (
            "https://proxy.example.com/v1",
            "claude-opus-5-6",
            false,
            true,
        ),
    ] {
        let provider = provider(
            HostedKind::Anthropic,
            &config(HostedKind::Anthropic, endpoint, model),
        );
        let (_, body) = provider.question(&image);
        assert_eq!(
            body["fallbacks"] == "default",
            fallback,
            "{endpoint} {model}"
        );
        assert_eq!(body["output_config"].is_object(), effort, "{model}");
    }
}

#[tokio::test]
async fn test_declined_and_unusable_answers() {
    let parts = json!([{"type": "thinking", "thinking": []}, {"type": "text", "text": "sea"}]);
    let answer = json!({"choices": [{"message": {"content": parts}}]}).to_string();
    let (address, _received) = serve(vec![(200, "", answer)]);
    let mistral = provider(
        HostedKind::Mistral,
        &config(HostedKind::Mistral, &address, ""),
    );
    assert_eq!(tags(&mistral).await.unwrap(), ["sea"]);

    let refused = json!({"stop_reason": "refusal", "content": []});
    let filtered = json!({"choices": [{"finish_reason": "content_filter", "message": {}}]});
    for (kind, answer, expected) in [
        (HostedKind::Anthropic, refused.to_string(), "declined"),
        (
            HostedKind::OpenAiCompatible,
            filtered.to_string(),
            "declined",
        ),
        (HostedKind::Mistral, "{}".into(), "no usable answer"),
        (HostedKind::Mistral, "<html>".into(), "no usable answer"),
    ] {
        let (address, _received) = serve(vec![(200, "", answer)]);
        let provider = provider(kind, &config(kind, &address, "a"));
        let error = tags(&provider).await.unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
        assert!(!error.affects_all());
    }
}

#[tokio::test]
async fn test_errors_say_what_to_do() {
    let explained = json!({"error": {"message": format!("Bad\n thing with {KEY}")}}).to_string();
    for (status, expected, affects_all) in [
        (302, "has moved", true),
        (
            400,
            "rejected the photo (400 Bad Request): Bad thing with …",
            false,
        ),
        (
            401,
            "does not accept the API key. Check it in the settings",
            true,
        ),
        (402, "no credit", true),
        (403, "does not allow", true),
        (404, "does not have the model small", true),
    ] {
        let headers = "Location: http://127.0.0.1:1/\r\n";
        let (address, _received) = serve(vec![(status, headers, explained.clone())]);
        let provider = provider(
            HostedKind::Mistral,
            &config(HostedKind::Mistral, &address, "small"),
        );
        let error = tags(&provider).await.unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
        assert!(!error.to_string().contains(KEY), "{error}");
        assert_eq!(error.affects_all(), affects_all, "{status}");
    }
    let provider = provider(
        HostedKind::Mistral,
        &config(HostedKind::Mistral, "http://127.0.0.1:1/v1", ""),
    );
    let error = tags(&provider).await.unwrap_err();
    assert!(
        error
            .to_string()
            .contains("http://127.0.0.1:1 cannot be reached")
    );
    assert!(error.affects_all());
}

#[tokio::test]
async fn test_a_busy_provider_is_asked_again() {
    let busy = |headers| (429, headers, "{}".to_string());
    let answers = vec![busy(""), (529, "", String::new()), (200, "", chat("sea"))];
    let (address, received) = serve(answers);
    let mistral = provider(
        HostedKind::Mistral,
        &config(HostedKind::Mistral, &address, ""),
    );
    assert_eq!(tags(&mistral).await.unwrap(), ["sea"]);
    assert_eq!(received.iter().count(), 3);

    let quota = json!({"error": {"code": "insufficient_quota"}}).to_string();
    for (answers, attempts) in [
        (vec![busy(""); 5], 4),
        // Too long to wait without telling the user.
        (vec![busy("Retry-After: 3600\r\n"); 2], 1),
        (vec![(429, "", quota); 2], 1),
    ] {
        let (address, received) = serve(answers);
        let provider = provider(
            HostedKind::Mistral,
            &config(HostedKind::Mistral, &address, ""),
        );
        let error = tags(&provider).await.unwrap_err();
        assert!(error.affects_all() && error.to_string().contains("credit"));
        assert_eq!(received.try_iter().count(), attempts);
    }
}

#[tokio::test]
async fn test_canceling_closes_the_connection() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let cancellation = CancellationToken::new();
    let token = cancellation.clone();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        receive(&stream);
        token.cancel();
        // Ends when the app closes the connection.
        stream.read(&mut [0; 1]).unwrap_or(0)
    });
    let provider = provider(
        HostedKind::Mistral,
        &config(HostedKind::Mistral, &address, ""),
    );
    let result = provider.run(request(cancellation)).await;
    assert!(matches!(result, Err(AiError::Cancelled)));
    // The connection is closed in the background.
    let server = tokio::task::spawn_blocking(move || server.join().unwrap());
    assert_eq!(server.await.unwrap(), 0);
}

#[tokio::test]
async fn test_checks_find_models() {
    let list = json!({"data": [
        {"id": "small-1", "aliases": ["small"], "capabilities": {"vision": true}},
        {"id": "text", "capabilities": {"vision": false}},
        {"id": "other"},
    ]});
    let claude = |sees: bool| json!({"capabilities": {"image_input": {"supported": sees}}});
    let compatible = HostedKind::OpenAiCompatible;
    for (kind, model, status, answer, path, works, expected) in [
        (
            HostedKind::Mistral,
            "small",
            200,
            &list,
            "/v1/models",
            true,
            "Ready",
        ),
        (compatible, "other", 200, &list, "/v1/models", true, "Ready"),
        (
            compatible,
            "text",
            200,
            &list,
            "/v1/models",
            false,
            "cannot see",
        ),
        (
            compatible,
            "new",
            200,
            &list,
            "/v1/models",
            false,
            "does not have",
        ),
        (
            compatible,
            "new",
            404,
            &json!({}),
            "/v1/models",
            true,
            "does not say",
        ),
        (
            HostedKind::Anthropic,
            "a",
            200,
            &claude(true),
            "/v1/models/a",
            true,
            "Ready",
        ),
        (
            HostedKind::Anthropic,
            "a",
            200,
            &claude(false),
            "/v1/models/a",
            false,
            "cannot see",
        ),
    ] {
        let (address, received) = serve(vec![(status, "", answer.to_string())]);
        let provider = provider(kind, &config(kind, &address, model));
        let health = provider.health_check().await.unwrap();
        assert_eq!(health.available, works, "{}", health.message);
        assert!(health.message.contains(expected), "{}", health.message);
        let received = received.recv().unwrap();
        assert_eq!(received.line, format!("GET {path}"));
        // No photo is sent.
        assert_eq!(received.body, Value::Null);
    }
    for status in [401, 404] {
        let (address, _received) = serve(vec![(status, "", String::new())]);
        let provider = provider(
            HostedKind::Anthropic,
            &config(HostedKind::Anthropic, &address, "a"),
        );
        assert!(provider.health_check().await.is_err());
    }
}

#[tokio::test]
async fn test_keys_are_only_needed_where_the_user_entered_one() {
    let (address, received) = serve(vec![(200, "", chat("sea"))]);
    let without = ProviderConfig {
        api_key_ref: None,
        ..config(HostedKind::OpenAiCompatible, &address, "a")
    };
    let local = provider(HostedKind::OpenAiCompatible, &without);
    assert_eq!(tags(&local).await.unwrap(), ["sea"]);
    assert!(!received.recv().unwrap().headers.contains("authorization"));

    let keys = Arc::new(Keys(Err("The keychain is locked".into())));
    let config = config(HostedKind::OpenAiCompatible, "http://127.0.0.1:1", "a");
    let locked = HostedProvider::new(HostedKind::OpenAiCompatible, &config, keys).unwrap();
    let error = tags(&locked).await.unwrap_err();
    assert_eq!(error.to_string(), "The keychain is locked");
}

#[test]
fn test_settings() {
    let compatible = HostedKind::OpenAiCompatible;
    let new = |kind, config: &ProviderConfig| {
        let keys = Arc::new(Keys(Err(String::new())));
        HostedProvider::new(kind, config, keys)
    };
    for (kind, endpoint, model, expected) in [
        (HostedKind::Mistral, "", "", "https://api.mistral.ai/v1"),
        (
            HostedKind::Anthropic,
            " ",
            "",
            "https://api.anthropic.com/v1",
        ),
        (
            compatible,
            "ai.example.com/v1/",
            "a",
            "https://ai.example.com/v1",
        ),
        (
            compatible,
            "localhost:1234/v1",
            "org/a:7b",
            "http://localhost:1234/v1",
        ),
    ] {
        let provider = new(kind, &config(kind, endpoint, model)).unwrap();
        assert_eq!(provider.endpoint, expected);
        assert_eq!(provider.is_remote(), !expected.contains("localhost"));
    }
    for (kind, endpoint, model, expected) in [
        (compatible, "", "a", "Enter the address"),
        (compatible, "https://a", "", "Enter the name of a model"),
        (
            compatible,
            "https://a",
            "../../b",
            "not the name of a model",
        ),
        (compatible, "https://a", "a?b", "not the name of a model"),
        (compatible, "http://nas:80", "a", "must start with https"),
        (compatible, "ftp://a", "a", "not an address"),
        (compatible, "https://user:secret@a", "a", "not an address"),
        (compatible, "https://a/?key=b", "a", "not an address"),
        (compatible, "a b", "a", "not an address"),
    ] {
        let error = new(kind, &config(kind, endpoint, model)).err().unwrap();
        assert!(error.to_string().contains(expected), "{endpoint}: {error}");
    }
    let without = |endpoint, model| ProviderConfig {
        api_key_ref: None,
        ..config(compatible, endpoint, model)
    };
    let error = new(HostedKind::Mistral, &without("", "")).err().unwrap();
    assert!(error.to_string().contains("API key"));
    // No key that others could read.
    assert!(new(compatible, &without("http://nas:80", "a")).is_ok());
}

#[test]
fn test_keys_belong_to_one_server() {
    let name = |endpoint| {
        let config = config(HostedKind::OpenAiCompatible, endpoint, "");
        HostedProvider::key_name(HostedKind::OpenAiCompatible, &config)
    };
    let expected = Some("openai-compatible https://a.example".to_string());
    assert_eq!(name("a.example/v1"), expected);
    assert_eq!(name("https://A.example:443/v2"), expected);
    assert_ne!(name("https://b.example"), expected);
    assert_ne!(name("http://a.example"), expected);
    assert_eq!(name(""), None);

    // The address was changed after the key was entered.
    let kind = HostedKind::Mistral;
    let mut config = config(kind, "https://a.example/v1", "");
    assert!(HostedProvider::key_reference(kind, &config).is_some());
    config.endpoint = Some("https://b.example/v1".into());
    assert_eq!(HostedProvider::key_reference(kind, &config), None);
    let keys = Arc::new(Keys(Ok(ApiKey::new(KEY).unwrap())));
    let error = HostedProvider::new(kind, &config, keys).err().unwrap();
    assert!(error.to_string().contains("Enter your API key"));
}

#[test]
fn test_users_see_who_gets_their_photos() {
    for (kind, endpoint, expected) in [
        (HostedKind::Mistral, "", "Mistral AI"),
        (
            HostedKind::OpenAiCompatible,
            "https://ai.example.com:8443/v1",
            "ai.example.com:8443",
        ),
    ] {
        let provider = provider(kind, &config(kind, endpoint, "seer"));
        assert_eq!(provider.name, expected);
    }
}

#[tokio::test]
async fn test_photos_for_ollama_do_not_follow_to_another_server() {
    let (other, received) = serve(vec![(200, "", json!({"response": "sea"}).to_string())]);
    let location: &'static str = format!("Location: {other}\r\n").leak();
    let (address, _first) = serve(vec![(307, location, String::new())]);
    let provider = crate::OllamaProvider::with_config(&address, "llava");
    assert!(
        provider
            .run(request(CancellationToken::new()))
            .await
            .is_err()
    );
    assert!(received.try_recv().is_err());
}
