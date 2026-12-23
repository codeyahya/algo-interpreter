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

## Framework import roots

`Importer "A2D.algoxh"` works when the declaration is beside the importing `.algo` file or inside a configured import root. The A2D runner searches the importer directory first, then each `--import-root` in the order supplied, then its bundled A2D declarations. Nested imports use the directory of the file containing each import before trying the same roots.

```powershell
cargo run --manifest-path A2D/Cargo.toml --bin a2d -- MyGame/main.algo --import-root AlgoLibraries/A2D
```

The option can appear before or after the entry file and can be repeated. `--import-root=AlgoLibraries/A2D` is also accepted. Root paths are relative to the runner's current working directory.

## Images and textures (M5)

`Image` stores CPU-side RGBA8 pixels with row zero at the top. Create/load/unload images independently of the GPU, mutate pixel colors, resize with triangle (bilinear) filtering, crop within bounds, flip on either axis, rotate in degrees, and export PNG, JPEG, BMP, or TGA. Right-angle rotations swap dimensions as needed; arbitrary rotations use a transparent expanded bounding box and nearest-neighbor sampling. Image dimensions are non-zero and capped at 64 million pixels; decoders also receive 16,384 dimension and 256 MiB allocation limits. Out-of-range pixel and crop requests return runtime diagnostics.

`Texture` is a GPU upload made from an image or path. Textures default to linear filtering and clamp wrapping; nearest/linear filters and clamp/repeat/mirrored-repeat wrapping can be selected. `UpdateTexture` requires the same dimensions and replaces the texture snapshot. Texture and Image use separate generational, type-tagged integer handles wrapped in distinct Algo value types. Unloaded/stale handles fail validation. Queued draw batches retain the immutable pixel snapshot and sampler settings, so later image edits, texture updates, or unloads cannot invalidate a frame already queued. GPU allocations are cached while a texture is used and released when it is no longer referenced by submitted frames or when the application closes.

Textured quads share the M3 vertex stream and render pass. Ordered batches split only when texture identity/sampler, blend, or scissor state changes. Camera transforms are applied by the existing vertex emission path; scissor rectangles remain screen-space. Source rectangles map to normalized UVs with half-texel insets to reduce atlas bleeding under linear filtering. `DrawTexturePro` supports destination position/size, origin, rotation, and tint; source rectangles must be within texture bounds and have positive dimensions. `DrawTexture`, `DrawTextureEx`, and `DrawTextureRec` are convenience forms.

Relative image paths resolve against the native execution working directory. The A2D runner sets that directory to the entry `.algo` file's parent; an explicit CLI working-directory override takes precedence. Absolute paths remain absolute. Missing, corrupt, and unsupported files return runtime diagnostics.

`Images.algo`, `Textures.algo`, and `SpriteSheet.algo` use the included original [sprite sheet](examples/assets/sprites.png).

## Fonts and text (M6)

Text layout uses `cosmic-text` advanced shaping and bidi processing with its font fallback, fontdb and Swash rasterizer. A2D rasterizes each laid-out text surface to RGBA and submits it as a cached M5 texture in the existing ordered vertex stream. Text therefore shares the same render pass, alpha blending, camera transforms and scissor state as geometry and images; repeated text reuses a CPU raster and GPU texture. The glyph raster cache is shared by the application, while text surfaces have a bounded cache (128 entries and 16 million pixels total).

`LoadFont` accepts TTF and OTF files and returns a typed generational Font handle. `UnloadFont` invalidates it, and `SetDefaultFont` selects the font used by `DrawText`. Without a selected default, `DrawText` uses the platform sans-serif family. Shaping uses advanced mode, Unicode bidirectional layout and font fallback across loaded fonts and fonts found on the system. Load a known fallback font as an asset for portable coverage; the examples include Noto Sans and Noto Sans Arabic under the SIL Open Font License.

`DrawTextEx` accepts character and line spacing in logical pixels. `DrawTextWrapped` adds a maximum line width and uses word wrapping with glyph wrapping for overlong words. `MeasureText` and `MeasureTextEx` return shaped advance width and line height as `Vector2`. Newlines, extended Latin, combining marks and Arabic are supported. Text calls are tinted with the supplied Color and remain in call order with other drawing commands.

The API does not expose explicit paragraph-direction or text-alignment controls; bidi direction is derived from Unicode text. Font fallback quality outside bundled assets depends on fonts available to the host. Arbitrarily large text is rejected before raster allocation; very large but valid surfaces can render without entering the bounded text cache.

`Fonts.algo`, `TextRendering.algo`, and `UnicodeText.algo` demonstrate font loading, measurement, spacing, wrapping, clipping, camera transforms, extended Latin, combining marks, Arabic and mixed-direction text.

## Camera2D (M4)

`Camera2D` is an Algo value with target, offset, rotation in degrees, and positive zoom. Construct it with `CreateCamera2D`; the `SetCamera...` functions return an updated value, so assign the result back (for example, `camera = SetCameraZoom(camera, zoom)`). This keeps camera selection explicit and avoids hidden mutable global camera state. Zero, negative, non-finite zoom and non-finite target/offset/rotation values are rejected. Rotation is normalized to `[-180, 180]` degrees.

Positive camera rotation is clockwise: world-to-screen subtracts the target, rotates by negative camera rotation, scales by zoom, then adds the offset. Screen-to-world is its inverse. Both conversion natives call the same math used by rendering. `BeginCamera2D(camera)` and `EndCamera2D()` form nested scopes. CPU vertices are transformed when emitted, so changing or ending a camera affects later draws only; ordered M3 blend batches remain intact. An unmatched `EndCamera2D` warns and restores screen space. Unclosed scopes are cleared at the end of `Draw()` with a warning.

Scissors remain screen-space logical rectangles while cameras transform world geometry. Mouse positions also remain screen-space; call `GetScreenToWorld(camera, GetMousePosition())` to obtain world coordinates. `GetVectorX` and `GetVectorY` read `Vector2` coordinates from Algo because `.algoxh` custom types do not expose fields directly.

```powershell
cargo fmt --manifest-path A2D/Cargo.toml -- --check
cargo check --manifest-path A2D/Cargo.toml
cargo test --manifest-path A2D/Cargo.toml
```

## Audio (M7)

M7 uses Kira with CPAL output and Symphonia decoding. Sound effects are decoded on A2D's audio worker and may overlap; music uses Kira's streaming decoder. The worker owns the device manager and all playback handles, so Algo calls queue commands without blocking the render/event thread. The device is opened only by `InitializeAudio` or first playback, leaving graphics-only programs independent of audio hardware. `Run` closes the device and invalidates outstanding audio handles on shutdown; asset handles should not be used after `Run` returns.

`LoadSound` and `LoadMusic` return typed generational handles and begin loading asynchronously. Poll `IsSoundReady` or `IsMusicReady` before playback when you need a loading state. `PlaySound` and `PlayMusic` return per-playback handles. Volume and master volume use `0.0..1.0`, pitch uses `0.25..4.0`, and sound pan uses `-1.0..1.0`. `PlayMusic(music, true)` loops the stream. Supported codecs are WAV PCM, OGG Vorbis, MP3, and FLAC through Symphonia; these features are selected explicitly in the A2D manifest. Included generated example WAVs are CC0; see `examples/assets/AUDIO-ASSETS.txt`.

## Collision detection and physics (M8)

Physics uses Rapier2D 0.36.1 and runs separately from rendering. Create a world explicitly with `CreatePhysicsWorld(pixelsPerUnit)`; one Rapier metre maps to that many logical screen pixels. Positions, collider dimensions, velocities, gravity and ray distances use pixels (and seconds), with screen coordinates increasing downwards. Angles use clockwise degrees. Force, impulse, torque, mass and density use SI units. A dynamic body's mass includes its colliders' density-derived mass plus any value set by `SetBodyMass` as additional mass.

Each world advances with a 1/60 second fixed step, up to eight steps per rendered frame by default. `SetPhysicsTimeStep` accepts 1/240 through 0.1 seconds; `SetPhysicsSubsteps` sets a maximum of 1 through 32. The app advances every world after `Update(deltaTime)` and before `Draw()`. Collision start/end lists are snapshots scoped to that rendered frame. `GetCollisionPoint` reports the midpoint between collider centers, while contact normals and impulses come from Rapier; sensor events have zero impulse. Destroying bodies, colliders, or worlds immediately invalidates their typed generational handles and removes cached event/raycast references.

`CreateBody` accepts `PhysicsStatic`, `PhysicsDynamic`, or `PhysicsKinematic`. Multiple circle, box, capsule, and convex-hull polygon colliders can attach to a body; sensors participate in overlap events without physical response. `Raycast` returns the nearest hit and stores its result for the `GetRaycast...` accessors. Physics debug drawing currently outlines each collider's axis-aligned bounds through the regular renderer; it is a diagnostic overlay rather than an exact shape renderer. No joints are exposed in M8.

`PhysicsBasics.algo`, `PlatformerPhysics.algo`, `CollisionEvents.algo`, and `PhysicsQueries.algo` demonstrate fixed-step falling, a controllable platformer body, sensor overlap and collision events, and raycast hits.

Run `Audio.algo`, `Music.algo`, and `AudioControls.algo` through the A2D runner. They use generated local assets and demonstrate asynchronous loading, overlapping effects, looping music, playback control, panning, pitch and master volume.
