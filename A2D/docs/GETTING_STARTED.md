# Getting started

## Smallest application

Save as `Hello.algo` and run with the command below. `Run()` validates the three required callbacks and owns the repeating event loop.

```algo
Importer "A2D.algoxh"
Algorithme Hello
Variables
    window: Window
    background: Color
Procedure Init()
Debut
    background = CreateColor(24, 32, 48, 255)
Fin
Procedure Update(deltaTime: reel)
Debut
Fin
Procedure Draw()
Debut
    ClearBackground(background)
    DrawRectangle(100, 100, 160, 90, CreateColor(80, 170, 240, 255))
Fin
Debut
    window = CreateWindow("Hello A2D", 800, 600)
    Run()
Fin
```

From the `algo-interpreter` directory: `cargo run --manifest-path A2D/Cargo.toml --bin a2d -- A2D/examples/HelloWindow.algo`. See [installation](INSTALLATION.md) for requirements and [examples](EXAMPLES.md) for more.

`Init`, `Update(reel)`, and `Draw` must be procedures with those exact names/signatures. Create/configure the window before `Run`. A2D calls initialization once, then processes events, updates, draws, submits/presents, and repeats until close. `deltaTime` is elapsed seconds clamped to one second. See [lifecycle](APPLICATION_LIFECYCLE.md).
