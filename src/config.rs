use std::time::Duration;

/// Session configuration that can grow with new CLI flags.
#[derive(Debug)]
pub struct SessionConfig {
    pub focus_chain: String,
    pub lookback: Duration,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            focus_chain: "ethereum".to_owned(),
            lookback: Duration::from_secs(600),
        }
    }
}

impl SessionConfig {
    pub fn describe(&self) -> String {
        format!(
            "studying {} for the last {}s",
            self.focus_chain,
            self.lookback.as_secs()
        )
    }

    pub fn with_focus(mut self, focus: String) -> Self {
        self.focus_chain = focus;
        self
    }
}
