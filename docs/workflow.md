## Nightly workflow sketch

I run EchoCircuit locally with `cargo run` and a short config to keep the CLI lean:

1. Pick a chain (`focus_chain`) and a lookback window.
2. Poll the stubbed sources to warm the cache.
3. Print a few insights on what the light sensors noticed.

The plan is to keep this doc updated as I iterate on new sources or reporting hooks.
