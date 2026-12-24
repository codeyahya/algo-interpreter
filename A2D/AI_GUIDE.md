# A2D Game Runtime AI Guide

- Keep `Run()` as the only application/event loop. M11 is optional; old `Init()`, `Update(deltaTime)`, and `Draw()` programs do not need to adopt it.
- In `Init()`, call `InitializeGameRuntime()`, register callback procedure names, then push a state and/or switch to a scene.
- Callback signatures are checked at registration: state and scene enter/load/unload/draw callbacks take no arguments; state/scene update and fixed-update take one `reel`; entity update takes `(Entity, reel)` and entity draw takes `(Entity)`.
- Empty callback strings mean no hook. Callback names are case-sensitive like Algo procedure names.
- A modal state can use `PushGameState(pause, vrai, faux)` to render lower states without updating them. Use `IsGameStateInputActive(state)` before polling global input from a state callback.
- Scene switching loads the target before unloading the old scene. Failed target load preserves the old active scene. A scene transition owns its tracked entities and explicitly tracked textures; global/untracked assets are not implicitly destroyed.
- `Track...Texture(owner, texture, ownsLifetime)` opts a texture into state/scene/entity cleanup. When multiple owners track an owned texture, it is unloaded after the final owner is released. Images and other A2D resources retain their normal explicit ownership APIs.
- Entity positions, rotation and scale are local. `SetEntityParent` composes transforms, rejects cycles and cross-scene parent links; destroying a parent preserves child world transforms.
- `Update(deltaTime)` always receives real frame time. Game callbacks, game time, physics, animation, and particles use the scaled game delta. Pause and zero time scale do not stop application `Update`, so menus and input can continue.
- Physics remains on its M8 per-world fixed accumulator and is advanced once per application frame. M11 fixed callbacks are a separate gameplay scheduling hook and must not step physics themselves unless intentionally replacing the standard integration.

For examples, use the five `Game*.algo` / `*Management.algo` M11 samples in the A2D `examples` folder and the exact declarations in `A2D.algoxh`.
