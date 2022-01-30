use echocircuit::{cache::EventCache, event::ChainEvent};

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
