mod cache;
mod config;
mod event;
mod sources;

use cache::EventCache;
use config::SessionConfig;
use event::ChainEvent;
use sources::SourceRegistry;

fn main() {
    let config = SessionConfig::default();
    let mut cache = EventCache::new(5);
    let registry = SourceRegistry::default_sources();
    let events = registry.poll();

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
