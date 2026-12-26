# Design: AI Integration Foundation

## Parts

| Part | File |
|---|---|
| Provider trait, capability enum, request/response types | `crates/lumenark-ai/src/lib.rs` |
| Provider registry | `crates/lumenark-ai/src/registry.rs` |
| Stub provider (testing) | `crates/lumenark-ai/src/stub.rs` |
| AI settings (routing, provider configs) | `crates/lumenark-app/src/settings.rs` |
| AI settings UI | `crates/lumenark-app/src/settings.rs` |
| Cloud warning dialog | `crates/lumenark-app/src/app.rs` |

## New Crate: `lumenark-ai`

A new crate keeps AI types separate from image processing. It depends only on
`serde`, `async-trait`, and `tokio` — no image or GPU dependencies.

### Provider Trait

```rust
#[async_trait]
pub trait AiProvider: Send + Sync {
    fn id(&self) -> &str;
    fn display_name(&self) -> &str;
    fn capabilities(&self) -> &[AiCapability];
    fn is_remote(&self) -> bool;
    fn configure(&mut self, config: &ProviderConfig) -> Result<(), AiError>;
    async fn health_check(&self) -> Result<ProviderHealth, AiError>;
    async fn run(&self, request: AiRequest) -> Result<AiResponse, AiError>;
}
```

### Capability Enum

All 10 capabilities from the spec: Denoise, Sharpen, SuperResolution,
SubjectMasking, SkyMasking, BackgroundMasking, AutoTagging, CullingAssist,
ContentAwareRemove, NaturalLanguageEdit.

### Request/Response Types

```rust
pub struct AiRequest {
    pub capability: AiCapability,
    pub image: Option<ImagePayload>,   // None for text-only operations
    pub parameters: serde_json::Value,
    pub cancellation: CancellationToken,
}

pub struct AiResponse {
    pub result: AiResult,
    pub provider_id: String,
    pub duration_ms: u64,
    pub was_remote: bool,
}

pub enum AiResult {
    Image(Vec<u8>),           // PNG-encoded result image
    Mask(Vec<u8>),            // Grayscale mask
    Tags(Vec<String>),        // Keyword suggestions
    Scores(Vec<(String, f32)>), // Culling scores per image
    Text(String),             // Natural language response
    EditOps(serde_json::Value), // Edit graph modifications
}
```

### Provider Registry

A simple `HashMap<String, Box<dyn AiProvider>>` with registration and lookup.
Providers register at startup. The routing table in settings maps capability →
provider ID.

### Stub Provider

A no-op provider that returns empty results. Used for:
- Testing the routing table without real models
- Demonstrating the provider interface
- CI tests that need a provider but can't download models

## Settings

```rust
pub struct AiSettings {
    /// Maps capability name → provider ID. Empty = not configured.
    pub routing: HashMap<String, String>,
    /// Provider-specific configuration (endpoints, model paths, etc.)
    /// API keys are NOT stored here — they go in the OS keychain.
    pub providers: HashMap<String, ProviderConfigEntry>,
    /// Whether the user has acknowledged the cloud warning.
    pub cloud_warning_acknowledged: bool,
}
```

## UI

Settings panel gets an "AI" section:
- Table: rows = capabilities, columns = registered providers
- Radio button per cell to assign a provider to a capability
- Cloud icon (☁) next to remote providers
- Health status indicator per provider
- "Configure" button per provider for API keys, endpoints, model paths
