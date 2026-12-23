# A2D

A2D is an independent crate nested under `algo-interpreter/A2D`; it registers functions through the interpreter's generic typed native registry. Its application host is separate from the interpreter and future subsystems can add modules and register natives without changing the loop.

## Lifecycle

An Algo application defines exactly these required callbacks:

```algo
Procedure Init()
Fin
Procedure Update(deltaTime: reel)
Fin
Procedure Draw()
Fin
```

The program calls `Run()` once from its main `Debut` block. A2D validates callback names, procedure kind, arity and `Update`'s `reel` argument before opening the event loop. On the event-loop thread it creates the window and GPU, calls `Init()` once, then repeats OS event handling, `Update(deltaTime)`, `Draw()`, GPU submission and presentation until close. `deltaTime` is monotonic elapsed seconds, clamped to one second after long stalls. Scheduling targets 60 frames per second and waits between frames. Algo callbacks execute synchronously on the event-loop thread, so interpreter state is never shared concurrently. Callback errors end the loop and return a runtime diagnostic; Rust ownership releases window and GPU resources.

There is no mandatory user event-processing or cleanup callback and no user game loop. Programs import `A2D.algoxh`; the runner registers A2D's Rust implementations and scopes them to declarations imported by that program.

## Implemented API

`Run`, window configuration, colors, rectangles/circles, vector math, the M3 primitive API, and the complete keyboard/mouse/cursor API declared in `A2D.algoxh` are registered. CPU geometry is appended to one frame vertex stream. Adjacent geometry with identical blend and scissor state shares a draw range; state changes create ordered ranges. A reusable GPU vertex buffer grows only when a frame needs more capacity, then one render pass submits every range. The renderer has alpha, additive, and opaque pipelines. Coordinates use top-left logical window pixels, positive x right and positive y down. `CreateWindow` configures dimensions/title before `Run`; omitting it uses 800x600 defaults.

Filled polygons use ear clipping and support simple concave polygons in either winding order. Self-intersecting polygons are unsupported. `DrawPolygon` and `DrawPolyline` accept a string in `x,y;x,y;...` form because the current generic `.algoxh` declarations cannot express a dynamic array parameter; polyline paths stay open. This representation is compact but callers must supply finite numeric coordinates. Geometry rejects invalid dimensions and non-finite coordinates, limits a frame to one million vertices, and limits parsed paths to 10,000 points.

Line width is measured in logical pixels. `DrawLineEx` uses its explicit width; `DrawLine`, outlines, and points use `SetLineWidth`. Rounded rectangle radii clamp to half the smaller side. Circle and ellipse tessellation uses 12–256 segments based on radius. Blend modes are `BlendAlpha` (source-over), `BlendAdditive` (source color scaled by alpha added to destination), and `BlendOpaque` (replace destination). Each draw snapshots the active mode and scissor, so later state changes do not affect queued geometry.

Scissor rectangles use logical coordinates and convert to physical framebuffer pixels at render time. Nested `BeginScissorMode` calls intersect their rectangles; each `EndScissorMode` restores the previous clip. `SetScissor` sets a clip directly until the next matching end or frame reset. Rectangles are clamped to framebuffer bounds. Color interpolation operates on normalized RGBA channel values from the existing 8-bit color representation, without linear-light color correction. `Fade` multiplies current alpha by its amount; `ColorAlpha` replaces alpha.

`Quit`, frame timing getters/setters, textures, text, audio, and general resource handles remain unsupported. Window, GPU, and input state are owned by A2D. Future file, asset, logging, profiler, texture, font, audio, camera, physics, animation and shader subsystems should live in separate modules and use the shared registration/error conventions; they are not declared as placeholders.

## Keyboard and mouse (M2)

Keyboard and mouse events are consumed by the same winit loop. Input is updated before `Update`; pressed/released edges and wheel accumulation remain visible in both `Update` and `Draw`, then clear after presentation. Held state persists until release or focus loss. Repeat keydown events do not create another pressed transition or key-press queue item. The window enables IME input so composed Unicode text reaches the character queue; while an IME composition is active, winit may withhold physical keyboard events. `GetKeyPressed` and `GetCharPressed` pop one queued event each, returning `0` when empty; character values are Unicode scalar values.

Key IDs are stable integers: letters and digits use uppercase ASCII codes, Space is 32, Escape 256, Enter 257, Tab 258, Backspace 259, arrows 260–263, Shift 264, Control 265 and Alt 266. Public constants are provided for letters, digits and common controls. Mouse IDs are left 0, right 1, middle 2, back 3, forward 4; other platform buttons use 5–15. Unknown IDs safely return false.

Mouse coordinates use logical window pixels, top-left origin, positive x right and positive y down; high-DPI physical event coordinates are scaled before exposure. When the pointer leaves the window, its last position is retained and `IsCursorOnScreen()` is false. Wheel movement is accumulated in line units for the frame (pixel deltas are converted using 100 physical pixels per line and the window scale factor). Cursor IDs 0–6 select default, pointer, text, crosshair, grab, horizontal resize and vertical resize. `SetMousePosition` accepts logical window coordinates and the warp is applied on the event-loop thread after `Draw`.

## Run

From `algo-interpreter/`:

```powershell
cargo run --manifest-path A2D/Cargo.toml --bin a2d -- A2D/examples/HelloWindow.algo
```

Requires a desktop session and a working GPU backend. `Shapes.algo` and `MovingRectangle.algo` are also provided.
`KeyboardAndMouse.algo` and `InputDemo.algo` demonstrate the M2 input API.
`GraphicsPrimitives.algo` demonstrates the M3 primitive set. `DrawingPlayground.algo` combines M2 input with movement, alpha, blend state and nested clipping.
`Camera2D.algo` shows a rotated and zoomed world alongside fixed screen-space UI. `CameraControls.algo` moves/rotates/zooms a camera and draws a world-space marker at the mouse-derived world coordinate.

## Camera2D (M4)

`Camera2D` is an Algo value with target, offset, rotation in degrees, and positive zoom. Construct it with `CreateCamera2D`; the `SetCamera...` functions return an updated value, so assign the result back (for example, `camera = SetCameraZoom(camera, zoom)`). This keeps camera selection explicit and avoids hidden mutable global camera state. Zero, negative, non-finite zoom and non-finite target/offset/rotation values are rejected. Rotation is normalized to `[-180, 180]` degrees.

Positive camera rotation is clockwise: world-to-screen subtracts the target, rotates by negative camera rotation, scales by zoom, then adds the offset. Screen-to-world is its inverse. Both conversion natives call the same math used by rendering. `BeginCamera2D(camera)` and `EndCamera2D()` form nested scopes. CPU vertices are transformed when emitted, so changing or ending a camera affects later draws only; ordered M3 blend batches remain intact. An unmatched `EndCamera2D` warns and restores screen space. Unclosed scopes are cleared at the end of `Draw()` with a warning.

Scissors remain screen-space logical rectangles while cameras transform world geometry. Mouse positions also remain screen-space; call `GetScreenToWorld(camera, GetMousePosition())` to obtain world coordinates. `GetVectorX` and `GetVectorY` read `Vector2` coordinates from Algo because `.algoxh` custom types do not expose fields directly.

```powershell
cargo fmt --manifest-path A2D/Cargo.toml -- --check
cargo check --manifest-path A2D/Cargo.toml
cargo test --manifest-path A2D/Cargo.toml
```
