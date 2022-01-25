use std::time::{Duration, SystemTime};

#[derive(Clone, Debug)]
pub struct ChainEvent {
    pub source: String,
    pub description: String,
    pub timestamp: SystemTime,
    pub confidence: Duration,
}

impl ChainEvent {
    pub fn stub() -> Self {
        Self {
            source: "echo.api".into(),
            description: "Simple block watcher line".into(),
            timestamp: SystemTime::now(),
            confidence: Duration::from_secs(30),
        }
    }

    pub fn header(&self) -> String {
        format!("{} @ {:?}", self.source, self.timestamp)
    }
}
