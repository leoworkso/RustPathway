mod cache;
mod config;
mod event;

use cache::EventCache;
use config::SessionConfig;
use event::ChainEvent;

fn main() {
    let config = SessionConfig::default();
    let mut cache = EventCache::new(5);
    let events = vec![ChainEvent::stub()];

    println!(
        "EchoCircuit in evening mode, {} for this run with {} preview events.",
        config.describe(),
        events.len()
    );

    for event in events {
        cache.add(event);
        println!("  - {}", event.header());
    }

    println!("Cache snapshot: {}", cache.summary());
}
