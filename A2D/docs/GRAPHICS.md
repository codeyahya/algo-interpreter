# Graphics

Drawing calls are made in `Draw()` and use logical window pixels, origin at the upper left, x right and y down. Supported primitives include pixels, points, lines, rectangles, circles, ellipses, triangles, polygons and polylines, plus gradients, blend modes and scissor clipping. Filled polygons accept `x,y;x,y;...` strings, support simple concave shapes in either winding, and reject self-intersections. Geometry rejects non-finite coordinates and invalid dimensions. Lines use logical pixel widths. Scissor scopes nest by intersection; draw calls snapshot blend and clipping state.

```algo
DrawRectangle(40, 50, 180, 90, CreateColor(40, 120, 210, 255))
BeginScissorMode(0, 0, 300, 200)
DrawCircle(120, 100, 45, CreateColor(240, 100, 60, 255))
EndScissorMode()
```

See exact signatures in [functions](reference/FUNCTIONS.md) and [textures](TEXTURES.md) for image drawing. GPU rendering needs a desktop/GPU environment.
