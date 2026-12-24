# tilemaps API inventory

26 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `CreateTilemap`

**Signature:** `function CreateTilemap(name: string, columns: int, rows: int, tileWidth: int, tileHeight: int, origin: Vector2, chunkWidth: int, chunkHeight: int): Tilemap`

**Purpose:** `CreateTilemap` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** name: string, columns: int, rows: int, tileWidth: int, tileHeight: int, origin: Vector2, chunkWidth: int, chunkHeight: int

**Return:** `Tilemap`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateTilemap(name, columns, rows, tileWidth, tileHeight, origin, chunkWidth, chunkHeight)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `LoadTilemap`

**Signature:** `function LoadTilemap(path: string): Tilemap`

**Purpose:** `LoadTilemap` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** path: string

**Return:** `Tilemap`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
LoadTilemap(path)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `UnloadTilemap`

**Signature:** `procedure UnloadTilemap(map: Tilemap)`

**Purpose:** `UnloadTilemap` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap

**Return:** none (procedure).

**Example call form:**

``algo
UnloadTilemap(map)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `AddTilemapTileset`

**Signature:** `function AddTilemapTileset(map: Tilemap, name: string, texture: Texture, tileWidth: int, tileHeight: int, margin: int, spacing: int): int`

**Purpose:** `AddTilemapTileset` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, name: string, texture: Texture, tileWidth: int, tileHeight: int, margin: int, spacing: int

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
AddTilemapTileset(map, name, texture, tileWidth, tileHeight, margin, spacing)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateTileLayer`

**Signature:** `function CreateTileLayer(map: Tilemap, name: string): int`

**Purpose:** `CreateTileLayer` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, name: string

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateTileLayer(map, name)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetMapTile`

**Signature:** `procedure SetMapTile(map: Tilemap, layerIndex: int, x: int, y: int, tilesetIndex: int, tileId: int)`

**Purpose:** `SetMapTile` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, x: int, y: int, tilesetIndex: int, tileId: int

**Return:** none (procedure).

**Example call form:**

``algo
SetMapTile(map, layerIndex, x, y, tilesetIndex, tileId)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMapTile`

**Signature:** `function GetMapTile(map: Tilemap, layerIndex: int, x: int, y: int): int`

**Purpose:** `GetMapTile` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, x: int, y: int

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMapTile(map, layerIndex, x, y)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawTilemap`

**Signature:** `function DrawTilemap(map: Tilemap): int`

**Purpose:** `DrawTilemap` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
DrawTilemap(map)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetTilemapDimensions`

**Signature:** `function GetTilemapDimensions(map: Tilemap): Vector2`

**Purpose:** `GetTilemapDimensions` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetTilemapDimensions(map)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `TileToWorld`

**Signature:** `function TileToWorld(map: Tilemap, tileX: int, tileY: int): Vector2`

**Purpose:** `TileToWorld` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, tileX: int, tileY: int

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
TileToWorld(map, tileX, tileY)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `WorldToTile`

**Signature:** `function WorldToTile(map: Tilemap, worldPosition: Vector2): Vector2`

**Purpose:** `WorldToTile` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, worldPosition: Vector2

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
WorldToTile(map, worldPosition)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTileLayerVisible`

**Signature:** `procedure SetTileLayerVisible(map: Tilemap, layerIndex: int, visible: boolean)`

**Purpose:** `SetTileLayerVisible` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, visible: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetTileLayerVisible(map, layerIndex, visible)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTileLayerOpacity`

**Signature:** `procedure SetTileLayerOpacity(map: Tilemap, layerIndex: int, opacity: float)`

**Purpose:** `SetTileLayerOpacity` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, opacity: float

**Return:** none (procedure).

**Example call form:**

``algo
SetTileLayerOpacity(map, layerIndex, opacity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTileLayerOffset`

**Signature:** `procedure SetTileLayerOffset(map: Tilemap, layerIndex: int, offset: Vector2)`

**Purpose:** `SetTileLayerOffset` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, offset: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetTileLayerOffset(map, layerIndex, offset)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `MoveTilemapLayer`

**Signature:** `procedure MoveTilemapLayer(map: Tilemap, fromIndex: int, toIndex: int)`

**Purpose:** `MoveTilemapLayer` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, fromIndex: int, toIndex: int

**Return:** none (procedure).

**Example call form:**

``algo
MoveTilemapLayer(map, fromIndex, toIndex)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTileNavigation`

**Signature:** `procedure SetTileNavigation(map: Tilemap, tilesetIndex: int, tileId: int, walkable: boolean, movementCost: float)`

**Purpose:** `SetTileNavigation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, tilesetIndex: int, tileId: int, walkable: boolean, movementCost: float

**Return:** none (procedure).

**Example call form:**

``algo
SetTileNavigation(map, tilesetIndex, tileId, walkable, movementCost)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTileSolid`

**Signature:** `procedure SetTileSolid(map: Tilemap, tilesetIndex: int, tileId: int, solid: boolean)`

**Purpose:** `SetTileSolid` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, tilesetIndex: int, tileId: int, solid: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetTileSolid(map, tilesetIndex, tileId, solid)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `BuildTilemapCollision`

**Signature:** `function BuildTilemapCollision(map: Tilemap, world: PhysicsWorld): int`

**Purpose:** `BuildTilemapCollision` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, world: PhysicsWorld

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
BuildTilemapCollision(map, world)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMapObjectCount`

**Signature:** `function GetMapObjectCount(map: Tilemap, layerIndex: int): int`

**Purpose:** `GetMapObjectCount` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMapObjectCount(map, layerIndex)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMapObjectName`

**Signature:** `function GetMapObjectName(map: Tilemap, layerIndex: int, objectIndex: int): string`

**Purpose:** `GetMapObjectName` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, objectIndex: int

**Return:** `string`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMapObjectName(map, layerIndex, objectIndex)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMapObjectType`

**Signature:** `function GetMapObjectType(map: Tilemap, layerIndex: int, objectIndex: int): string`

**Purpose:** `GetMapObjectType` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, objectIndex: int

**Return:** `string`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMapObjectType(map, layerIndex, objectIndex)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMapObjectPosition`

**Signature:** `function GetMapObjectPosition(map: Tilemap, layerIndex: int, objectIndex: int): Vector2`

**Purpose:** `GetMapObjectPosition` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, objectIndex: int

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMapObjectPosition(map, layerIndex, objectIndex)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMapObjectSize`

**Signature:** `function GetMapObjectSize(map: Tilemap, layerIndex: int, objectIndex: int): Vector2`

**Purpose:** `GetMapObjectSize` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, objectIndex: int

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMapObjectSize(map, layerIndex, objectIndex)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMapObjectRotation`

**Signature:** `function GetMapObjectRotation(map: Tilemap, layerIndex: int, objectIndex: int): float`

**Purpose:** `GetMapObjectRotation` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, objectIndex: int

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMapObjectRotation(map, layerIndex, objectIndex)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMapObjectStringProperty`

**Signature:** `function GetMapObjectStringProperty(map: Tilemap, layerIndex: int, objectIndex: int, propertyName: string): string`

**Purpose:** `GetMapObjectStringProperty` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int, objectIndex: int, propertyName: string

**Return:** `string`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMapObjectStringProperty(map, layerIndex, objectIndex, propertyName)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateEntitiesFromMapObjects`

**Signature:** `function CreateEntitiesFromMapObjects(map: Tilemap, layerIndex: int): int`

**Purpose:** `CreateEntitiesFromMapObjects` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** map: Tilemap, layerIndex: int

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateEntitiesFromMapObjects(map, layerIndex)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

