# EchoCircuit

EchoCircuit is a personal research companion for tracing and caching on-chain activity, designed
for solo evenings when I want to quickly synthesize emerging patterns without diving into heavy
deployments. It combines a CLI dashboard, lightweight event modeling, and a slim cache layer so
that I can stay in rhythm with multiple chains while keeping the tooling simple enough to tweak
in short bursts.

## Goals

- Keep every module tiny so I can tweak pieces independently.
- Favor descriptive diagnostics over opaque abstractions.
- Record discoveries in markdown snippets so the project feels like a journal.

## Next steps

1. Flesh out the CLI dispatcher and config helpers.
2. Add synthetic sources that mimic on-chain fetches.
3. Layer a reporting pipeline that summarizes cached events.
