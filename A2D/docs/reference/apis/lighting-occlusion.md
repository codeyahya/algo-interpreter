# lighting occlusion API inventory

28 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `InitializeLighting`

**Signature:** `procedure InitializeLighting()`

**Purpose:** `InitializeLighting` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
InitializeLighting()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CloseLighting`

**Signature:** `procedure CloseLighting()`

**Purpose:** `CloseLighting` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
CloseLighting()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetLightingEnabled`

**Signature:** `procedure SetLightingEnabled(enabled: boolean)`

**Purpose:** `SetLightingEnabled` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetLightingEnabled(enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsLightingEnabled`

**Signature:** `function IsLightingEnabled(): boolean`

**Purpose:** `IsLightingEnabled` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsLightingEnabled()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetAmbientLight`

**Signature:** `procedure SetAmbientLight(color: Color)`

**Purpose:** `SetAmbientLight` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** color: Color

**Return:** none (procedure).

**Example call form:**

``algo
SetAmbientLight(color)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetAmbientLight`

**Signature:** `function GetAmbientLight(): Color`

**Purpose:** `GetAmbientLight` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `Color`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetAmbientLight()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreatePointLight`

**Signature:** `function CreatePointLight(position: Vector2, color: Color, intensity: float, radius: float): PointLight`

**Purpose:** `CreatePointLight` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** position: Vector2, color: Color, intensity: float, radius: float

**Return:** `PointLight`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreatePointLight(position, color, intensity, radius)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroyPointLight`

**Signature:** `procedure DestroyPointLight(light: PointLight)`

**Purpose:** `DestroyPointLight` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** light: PointLight

**Return:** none (procedure).

**Example call form:**

``algo
DestroyPointLight(light)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetLightPosition`

**Signature:** `procedure SetLightPosition(light: PointLight, position: Vector2)`

**Purpose:** `SetLightPosition` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** light: PointLight, position: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetLightPosition(light, position)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetLightColor`

**Signature:** `procedure SetLightColor(light: PointLight, color: Color)`

**Purpose:** `SetLightColor` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** light: PointLight, color: Color

**Return:** none (procedure).

**Example call form:**

``algo
SetLightColor(light, color)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetLightIntensity`

**Signature:** `procedure SetLightIntensity(light: PointLight, intensity: float)`

**Purpose:** `SetLightIntensity` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** light: PointLight, intensity: float

**Return:** none (procedure).

**Example call form:**

``algo
SetLightIntensity(light, intensity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetLightRadius`

**Signature:** `procedure SetLightRadius(light: PointLight, radius: float)`

**Purpose:** `SetLightRadius` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** light: PointLight, radius: float

**Return:** none (procedure).

**Example call form:**

``algo
SetLightRadius(light, radius)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetLightEnabled`

**Signature:** `procedure SetLightEnabled(light: PointLight, enabled: boolean)`

**Purpose:** `SetLightEnabled` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** light: PointLight, enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetLightEnabled(light, enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsLightEnabled`

**Signature:** `function IsLightEnabled(light: PointLight): boolean`

**Purpose:** `IsLightEnabled` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** light: PointLight

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsLightEnabled(light)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetLightAttenuation`

**Signature:** `procedure SetLightAttenuation(light: PointLight, attenuation: float)`

**Purpose:** `SetLightAttenuation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** light: PointLight, attenuation: float

**Return:** none (procedure).

**Example call form:**

``algo
SetLightAttenuation(light, attenuation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetLightLayer`

**Signature:** `procedure SetLightLayer(light: PointLight, layer: int)`

**Purpose:** `SetLightLayer` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** light: PointLight, layer: int

**Return:** none (procedure).

**Example call form:**

``algo
SetLightLayer(light, layer)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetLightingMode`

**Signature:** `procedure SetLightingMode(mode: int)`

**Purpose:** `SetLightingMode` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** mode: int

**Return:** none (procedure).

**Example call form:**

``algo
SetLightingMode(mode)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetLightingLayer`

**Signature:** `procedure SetLightingLayer(layer: int)`

**Purpose:** `SetLightingLayer` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** layer: int

**Return:** none (procedure).

**Example call form:**

``algo
SetLightingLayer(layer)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateCircleOccluder`

**Signature:** `function CreateCircleOccluder(x: float, y: float, radius: float): Occluder`

**Purpose:** `CreateCircleOccluder` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** x: float, y: float, radius: float

**Return:** `Occluder`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateCircleOccluder(x, y, radius)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreatePolygonOccluder`

**Signature:** `function CreatePolygonOccluder(points: string): Occluder`

**Purpose:** `CreatePolygonOccluder` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** points: string

**Return:** `Occluder`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreatePolygonOccluder(points)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroyOccluder`

**Signature:** `procedure DestroyOccluder(occluder: Occluder)`

**Purpose:** `DestroyOccluder` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** occluder: Occluder

**Return:** none (procedure).

**Example call form:**

``algo
DestroyOccluder(occluder)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetOccluderPosition`

**Signature:** `procedure SetOccluderPosition(occluder: Occluder, position: Vector2)`

**Purpose:** `SetOccluderPosition` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** occluder: Occluder, position: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetOccluderPosition(occluder, position)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetOccluderRotation`

**Signature:** `procedure SetOccluderRotation(occluder: Occluder, rotation: float)`

**Purpose:** `SetOccluderRotation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** occluder: Occluder, rotation: float

**Return:** none (procedure).

**Example call form:**

``algo
SetOccluderRotation(occluder, rotation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetOccluderEnabled`

**Signature:** `procedure SetOccluderEnabled(occluder: Occluder, enabled: boolean)`

**Purpose:** `SetOccluderEnabled` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** occluder: Occluder, enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetOccluderEnabled(occluder, enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsOccluderEnabled`

**Signature:** `function IsOccluderEnabled(occluder: Occluder): boolean`

**Purpose:** `IsOccluderEnabled` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** occluder: Occluder

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsOccluderEnabled(occluder)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetOccluderLayer`

**Signature:** `procedure SetOccluderLayer(occluder: Occluder, layer: int)`

**Purpose:** `SetOccluderLayer` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** occluder: Occluder, layer: int

**Return:** none (procedure).

**Example call form:**

``algo
SetOccluderLayer(occluder, layer)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateTextureOccluder`

**Signature:** `function CreateTextureOccluder(texture: Texture, position: Vector2, alphaThreshold: int): Occluder`

**Purpose:** `CreateTextureOccluder` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, position: Vector2, alphaThreshold: int

**Return:** `Occluder`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateTextureOccluder(texture, position, alphaThreshold)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `RegenerateTextureOccluder`

**Signature:** `procedure RegenerateTextureOccluder(occluder: Occluder)`

**Purpose:** `RegenerateTextureOccluder` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** occluder: Occluder

**Return:** none (procedure).

**Example call form:**

``algo
RegenerateTextureOccluder(occluder)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

