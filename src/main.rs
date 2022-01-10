mod config;
mod event;

use config::SessionConfig;
use event::ChainEvent;

fn main() {
    let config = SessionConfig::default();
    let events = vec![ChainEvent::stub()];

    println!(
        "EchoCircuit in evening mode, {} for this run with {} preview events.",
        config.describe(),
        events.len()
    );

    for event in events {
        println!("  - {}", event.header());
    }
}
