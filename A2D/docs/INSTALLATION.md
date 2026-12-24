# Installation and running

A2D is the Rust package in `algo-interpreter/A2D`, built with the workspace's Algo interpreter crate. It is optional to Algo programs: import `A2D.algoxh` and run them with the A2D binary. A desktop session and working GPU backend are required to open a window. Audio additionally requires an available CPAL output device and is initialized lazily.

```powershell
cargo run --manifest-path A2D/Cargo.toml --bin a2d -- A2D/examples/HelloWindow.algo
```

Run from the repository's `algo-interpreter` directory. The runner uses the entry file's parent as the working directory for relative assets. `--working-directory PATH` overrides it. Declaration lookup checks the importing file's directory, each `--import-root` in argument order, then bundled declarations. Example: `cargo run --manifest-path A2D/Cargo.toml --bin a2d -- MyGame/main.algo --import-root AlgoLibraries/A2D`.

Dependencies and enabled codec/features are declared in [`Cargo.toml`](../Cargo.toml); notable systems include winit/wgpu, Kira/CPAL/Symphonia, Rapier2D, cosmic-text, and image decoding. Build and test commands are in [Contributing](CONTRIBUTING.md).
