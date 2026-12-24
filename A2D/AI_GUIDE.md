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

## Constructing a tile world from supplied assets

1. Inspect the atlas dimensions and identify tile width/height, margin, spacing, and whether the image is a uniform grid. Use `AddTilemapTileset`; it validates the grid against the loaded texture.
2. Prefer a finite orthogonal Tiled JSON map when one exists. Put external `.tsj` files and images in predictable folders. References resolve relative to the file containing each reference, including an external tileset's image.
3. Inspect `GetTilemapLayerName` and `GetTilemapLayerKind` in source layer order. Keep ground, decoration, foreground, collision and object layers separate where useful. Configure visibility, opacity, and offsets independently.
4. Set each solid tile's `solid` boolean property in Tiled or call `SetTileSolid`, then call `BuildTilemapCollision`. Rebuild after collision-relevant tile edits. `GetTileNavigation` exposes walkability and movement cost for future navigation.
5. Read object name, type, position, dimensions and string properties before calling `CreateEntitiesFromMapObjects`. Initialize M11 and activate its scene first. Add callbacks or other behavior to the created entities in Algo.
6. Call `DrawTilemap(map)` inside `BeginCamera2D` in `Draw`. Update layer offsets for parallax. Tile draws use active camera, scissor, render target, shader, blend, and lighting state.
7. In the actual runner, check import errors, tile alignment, camera movement, layer transparency, collision boundaries and runtime logs. Unload each map from its M11 scene unload callback or other owner.

See `TILEMAP_REFERENCE.md` for features the current importer rejects, including infinite maps, compressed layer data, XML `.tsx` tilesets and arbitrary Tiled collision objects.
