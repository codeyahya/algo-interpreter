# Examples

All runnable samples are under [`../examples/`](../examples/). Run one from `algo-interpreter` with `cargo run --manifest-path A2D/Cargo.toml --bin a2d -- A2D/examples/NAME.algo`. Asset paths resolve relative to each entry file.

| Topic | Samples |
|---|---|
| Window, primitives | `HelloWindow.algo`, `GraphicsPrimitives.algo`, `DrawingPlayground.algo` |
| Input, timing | `InputDemo.algo`, `KeyboardAndMouse.algo`, `TimeManagement.algo` |
| Camera | `Camera2D.algo`, `CameraControls.algo` |
| Images, texture, text | `Images.algo`, `Textures.algo`, `SpriteSheet.algo`, `Fonts.algo`, `UnicodeText.algo` |
| Audio | `Audio.algo`, `Music.algo`, `AudioControls.algo` |
| Physics | `PhysicsBasics.algo`, `PlatformerPhysics.algo`, `CollisionEvents.algo`, `PhysicsQueries.algo` |
| Optional game runtime and maps | `GameLifecycle.algo`, `GameStates.algo`, `SceneManagement.algo`, `EntityManagement.algo`, `BasicTilemap.algo`, `TiledImport.algo` |
| Rendering effects | `RenderTextures.algo`, `ShaderBasics.algo`, `PostProcessing.algo`, `LightingBasics.algo` |

These are repository examples, not a claim that every sample has been executed in this audit. Most graphics examples require a desktop/GPU; audio examples require audio output and assets included with A2D.
