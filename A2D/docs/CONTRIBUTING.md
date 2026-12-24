# Contributing

Read repository [`AGENTS.md`](../../AGENTS.md), this documentation's [AI guide](AI_GUIDE.md), and the relevant interpreter language guide before editing Algo samples. Keep the public declaration, typed native registration and Rust implementation synchronized. Define validation, ownership, and shutdown behavior; add a test and complete executable example where appropriate; update docs and status together.

From `algo-interpreter`:

```powershell
cargo fmt --manifest-path A2D/Cargo.toml -- --check
cargo check --manifest-path A2D/Cargo.toml
cargo test --manifest-path A2D/Cargo.toml
```

GUI examples need a desktop/GPU and are not necessarily suitable for headless CI. Report build/test/example execution independently.
