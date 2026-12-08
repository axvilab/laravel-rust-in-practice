use laravel::config::Section;
use serde::Serialize;

/// What the browser needs to connect to Reverb. Only public values: never the secret.
#[derive(Debug, Clone, Serialize, Section)]
pub struct Realtime {
    #[env("REVERB_APP_KEY")]
    pub key: Option<String>,
    #[env("REVERB_HOST", default = "localhost")]
    pub host: String,
    #[env("REVERB_PORT", default = 8080)]
    pub port: u16,
    #[env("REVERB_SCHEME", default = "http")]
    pub scheme: String,
}
