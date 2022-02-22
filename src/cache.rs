use crate::event::ChainEvent;

pub struct EventCache {
    events: Vec<ChainEvent>,
    limit: usize,
}

impl EventCache {
    pub fn new(limit: usize) -> Self {
        Self {
            events: Vec::with_capacity(limit),
            limit,
        }
    }

    pub fn add(&mut self, event: ChainEvent) {
        if self.events.len() >= self.limit {
            self.events.remove(0);
        }
        self.events.push(event);
    }

    pub fn summary(&self) -> String {
        format!("{} cached events, limit {}", self.events.len(), self.limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::ChainEvent;

    #[test]
    fn cache_respects_limit_and_summary() {
        let mut cache = EventCache::new(2);
        cache.add(ChainEvent::stub());
        assert_eq!(cache.summary(), "1 cached events, limit 2");

        cache.add(ChainEvent::stub());
        assert_eq!(cache.summary(), "2 cached events, limit 2");

        cache.add(ChainEvent::stub());
        assert_eq!(cache.summary(), "2 cached events, limit 2");
    }
}
