# Dino Dash

A Chrome Dino inspired endless runner written in Algo with A2D.

## Run

From the `algo-interpreter` directory:

```powershell
cargo run --manifest-path A2D/Cargo.toml --bin a2d -- A2D/examples/full-games/DinoGame.algo --import-root A2D
```

Space or Up starts and jumps. Hold Down to crouch. P or Escape pauses and resumes. R, Space, or Up restarts after a crash.

## Changes in this revision

- Removed time-of-day labels and all day/sunset/night state and texture loading.
- The active-play HUD is unboxed: current score left, best score right, both on one line in white Press Start 2P at 12px.
- Running uses the two leg-motion frames at sprite-sheet source rectangles `(936,2,44,47)` and `(980,2,44,47)`. Idle uses `(848,2,44,47)`, jump `(1024,2,44,47)`, and death `(1070,4,40,43)`.
- Crouching alternates the two genuine duck poses `(1112,19,40,30)` and `(1156,19,40,30)` at 12 fps. The unrelated material at x=1200 is not a third duck pose. Both frames share a center anchor and ground line, and the crouch hitbox tracks the low posture.
- The four cactus graphics were separated by their connected opaque pixels, keeping neighboring cactus pixels transparent. Their original sheet bounds are `(228,2,102,35)`, `(332,2,49,50)`, `(382,2,68,50)`, and `(445,2,35,50)`. They are stored as transparent PNGs in `assets/imgs/obstacles/` and drawn at matching aspect ratios.
- The game keeps its 704×396 logical design in an 880×495 logical window. `UpdateViewport` uses live logical client dimensions from A2D to calculate a uniform `Camera2D` scale and centered letterbox offsets. The native renderer applies DPI scaling once when mapping logical vertices to the physical drawable surface. The camera fit updates during window resizes and DPI changes.
- The game-over dialog is centered in the logical viewport. Its title, score, high score, and restart instruction are each centered within the dialog with consistent spacing.
- `parallax_field.png` is a 1600×180 atlas of five 320×180 depth layers, not a left-to-right panorama. The layers are extracted unchanged to `assets/imgs/parallax_parts/` and composited in source order: blue canopy base, blossom canopy, rolling ridge, forest ridge, and far ridge. `parallax_field_composite.png` is the aligned composite preview.
- Each layer has a seamless mirrored loop in `assets/imgs/parallax_tiles/`. A2D draws the layers full-screen at their original 16:9 aspect ratio, using a 320×180 source window at different scroll rates (0.08, 0.24, 0.38, 0.52, and 0.68). The mirrored edge pixels meet exactly, and modulo scrolling keeps the background covered throughout the run.

## A2D APIs used

Window and lifecycle: `CreateWindow`, `GetScreenWidth`, `GetScreenHeight`, `GetDrawableWidth`, `GetDrawableHeight`, `GetDpiScale`, `Run`, `Init`, `Update`, `Draw`.

Textures and rendering: `LoadTexture`, `SetTextureFilter`, `DrawTexturePro`, `UnloadTexture`, `ClearBackground`, `DrawRectangle`, `DrawRectangleRounded`, `DrawRectangleLines`, `CreateCamera2D`, `BeginCamera2D`, `EndCamera2D`.

Fonts and text: `LoadFont`, `SetDefaultFont`, `DrawText`, `DrawTextEx`, `MeasureTextEx`, `GetVectorX`, `UnloadFont`.

Input and timing: `IsKeyPressed`, `IsKeyDown`, callback `deltaTime`.

Audio: `LoadSound`, `IsSoundReady`, `PlaySound`.

## Limits

The high score persists for the application session; this A2D version has no persistent storage API. Sound loads asynchronously and is played after its handle reports ready. The original sprite sheet, supplied `parallax_field.png`, and licensing files remain intact.
