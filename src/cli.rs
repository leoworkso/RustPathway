use crate::config::SessionConfig;

/// Load a session config from environment hints and fall back to defaults.
pub fn load_config() -> SessionConfig {
    let focus = std::env::var("ECHOCHAIN_FOCUS").unwrap_or_else(|_| "ethereum".into());
    SessionConfig::default().with_focus(focus)
}
