use crate::event::ChainEvent;

pub struct SourceStub {
    pub name: String,
    pub chain: String,
}

impl SourceStub {
    pub fn new(name: &str, chain: &str) -> Self {
        Self {
            name: name.to_owned(),
            chain: chain.to_owned(),
        }
    }

    pub fn poll(&self) -> ChainEvent {
        let mut event = ChainEvent::stub();
        event.source = format!("{}-{}", self.chain, self.name);
        event
    }
}

pub struct SourceRegistry {
    sources: Vec<SourceStub>,
}

impl SourceRegistry {
    pub fn default_sources() -> Self {
        Self {
            sources: vec![
                SourceStub::new("scanner", "ethereum"),
                SourceStub::new("mempool", "polygon"),
            ],
        }
    }

    pub fn poll(&self) -> Vec<ChainEvent> {
        self.sources.iter().map(|src| src.poll()).collect()
    }
}
