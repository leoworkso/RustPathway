mod config;

use config::SessionConfig;

fn main() {
    let config = SessionConfig::default();
    println!(
        "EchoCircuit in evening mode, {} for this run.",
        config.describe()
    );
}
