# A2D Tilemap Reference

## Coordinate rules

Tile coordinates are zero-based integer cell indexes. Map `origin` and layer offsets are logical world pixels. A tile at `(x, y)` starts at `origin + (x * tileWidth, y * tileHeight)`. World coordinates use a top-left origin with positive Y downward. Camera2D transforms are applied by the existing renderer when `DrawTilemap` emits geometry; screen coordinates are not stored in a map.

`TileToWorld` returns a cell's top-left world point. `WorldToTile` floors each coordinate, including negative values. A map can have a nonzero origin.

## Create a map in Algo

```algo
map = CreateTilemap("room", 64, 32, 16, 16, CreateVector(120, 80), 16, 16)
texture = LoadTexture("assets/terrain.png")
tileset = AddTilemapTileset(map, "terrain", texture, 16, 16, 0, 0)
ground = CreateTileLayer(map, "Ground")
SetMapTile(map, ground, 0, 0, tileset, 1)
```

Tileset indexes and local tile IDs are zero-based in these APIs. A negative tile ID passed to `SetMapTile` clears a cell. Manual tileset textures are caller-owned. Maps made this way are caller-owned and must be released with `UnloadTilemap`; unload the texture separately after the map is no longer used.

## Draw order, camera and layers

Layers render in their stored order. Imported Tiled layers preserve file order. A tile draw joins the same ordered `Scene` batches as ordinary A2D drawing. It snapshots the current camera, scissor, shader, render target, lighting state, blend mode, and texture sampler through the existing renderer. Call `DrawTilemap` inside `BeginCamera2D` for world-space camera movement. Scissors keep their existing screen-space semantics.

`SetTileLayerVisible`, `SetTileLayerOpacity`, and `SetTileLayerOffset` configure tile layers. Opacity is from 0 through 1. Offsets are world pixels and can be updated for parallax. Objects remain data; `DrawTilemap` does not draw object layers.

Only cells inside the inverse-camera screen bounds are submitted. Adjacent cells using the same texture and render state coalesce in the existing renderer batches. The current implementation does not retain a static GPU mesh cache: visible tile vertices are regenerated each draw. Chunk dimensions track dirty regions and provide spatial grouping metadata, but they are not yet a streaming or persistent chunk store.

## Tilesets, metadata and animation

Uniform-grid tilesets validate tile dimensions, texture dimensions, margin and spacing. Source rectangles are derived from the validated grid. Tiled tile properties are retained in Rust metadata. `SetTileSolid` and `SetTileNavigation` allow Algo code to add/update the tile-level flags used by collision and navigation reads. Tile animation frames imported from JSON advance on A2D game time and render through the ordinary tile draw path. Animation timing pauses when the game runtime is paused or time scale is zero.

The current Algo surface exposes tile walkability and movement cost through `GetTileNavigation`, plus object name, class/type, position, size, and string properties. Non-string custom object property values are retained by import but do not yet have typed Algo getters.

## Collision

Set a tileset tile's `solid` property to true in Tiled JSON, or call `SetTileSolid`. `BuildTilemapCollision(map, world)` creates only static bodies owned by that map. Horizontally adjacent solid cells are merged, then equal-width runs on adjacent rows are combined. Calling it again replaces the map's previous generated bodies; `UnloadTilemap` releases them. Editing cells or solidity does not automatically rebuild Rapier geometry; call `BuildTilemapCollision` after edits. Bodies created directly by user code are not touched.

Current collision construction uses solid tile occupancy and axis-aligned rectangles. Tiled tile object-group shapes, one-way platforms, triggers, and per-tile collision masks are not yet constructed by the importer.

## Tiled JSON support

`LoadTilemap` supports finite orthogonal JSON maps (`.tmj`/`.json`) with unencoded integer tile-layer arrays, embedded JSON tileset data and external JSON tilesets (`.tsj`). Images resolve from the map or external tileset directory. Tile and object properties, tile animation frames, GID horizontal/vertical/diagonal flags, object rectangles, layer ordering, visibility, opacity, and offsets are imported.

The importer returns an error for malformed JSON, missing files/images, invalid GIDs, unsupported orientation, infinite maps, compressed/base64 layer data, unsupported layer kinds, image-collection tilesets, or unsupported property types. External XML `.tsx` files, Tiled group layers, tile collision object groups, tile objects in object layers, polygons/ellipses/text objects, and typed Algo getters for non-string object properties are deferred. The importer does not silently treat compressed layer payloads as empty maps.

## Map objects and M11

Object layers stay separate from runtime entities. `GetMapObject...` reads metadata. `CreateEntitiesFromMapObjects` makes one M11 entity per object using its name (or generated fallback), class/type as its tag, and object position. M11 must be initialized first. The function uses the active M11 scene and does not infer callbacks or create physics bodies.

Maps are application resources in `Resources`, not implicit M11 scene children. A scene's `onUnload` callback should call `UnloadTilemap` for maps loaded by that scene. A map loaded from Tiled owns the textures it loads and releases them on unload; manually attached textures remain caller-owned.

## Example assets

`examples/assets/terrain.png` is a 64x64 pixel-art atlas created for these examples and dedicated to CC0 1.0. `terrain.tsj`, `world.tmj`, and `large-world.tmj` are A2D-authored Tiled JSON data, also CC0 1.0. See `examples/assets/TILEMAP-ASSETS.txt`.
