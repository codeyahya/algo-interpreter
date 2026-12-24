# camera math API inventory

19 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `CreateVector`

**Signature:** `function CreateVector(x: float, y: float): Vector2`

**Purpose:** `CreateVector` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** x: float, y: float

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateVector(x, y)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `VectorLength`

**Signature:** `function VectorLength(vector: Vector2): double`

**Purpose:** `VectorLength` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** vector: Vector2

**Return:** `double`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
VectorLength(vector)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateCamera2D`

**Signature:** `function CreateCamera2D(target: Vector2, offset: Vector2, rotation: float, zoom: float): Camera2D`

**Purpose:** `CreateCamera2D` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** target: Vector2, offset: Vector2, rotation: float, zoom: float

**Return:** `Camera2D`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateCamera2D(target, offset, rotation, zoom)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetCameraTarget`

**Signature:** `function SetCameraTarget(camera: Camera2D, target: Vector2): Camera2D`

**Purpose:** `SetCameraTarget` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** camera: Camera2D, target: Vector2

**Return:** `Camera2D`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
SetCameraTarget(camera, target)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetCameraOffset`

**Signature:** `function SetCameraOffset(camera: Camera2D, offset: Vector2): Camera2D`

**Purpose:** `SetCameraOffset` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** camera: Camera2D, offset: Vector2

**Return:** `Camera2D`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
SetCameraOffset(camera, offset)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetCameraRotation`

**Signature:** `function SetCameraRotation(camera: Camera2D, rotation: float): Camera2D`

**Purpose:** `SetCameraRotation` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** camera: Camera2D, rotation: float

**Return:** `Camera2D`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
SetCameraRotation(camera, rotation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetCameraZoom`

**Signature:** `function SetCameraZoom(camera: Camera2D, zoom: float): Camera2D`

**Purpose:** `SetCameraZoom` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** camera: Camera2D, zoom: float

**Return:** `Camera2D`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
SetCameraZoom(camera, zoom)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `BeginCamera2D`

**Signature:** `procedure BeginCamera2D(camera: Camera2D)`

**Purpose:** `BeginCamera2D` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** camera: Camera2D

**Return:** none (procedure).

**Example call form:**

``algo
BeginCamera2D(camera)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `EndCamera2D`

**Signature:** `procedure EndCamera2D()`

**Purpose:** `EndCamera2D` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
EndCamera2D()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetScreenToWorld`

**Signature:** `function GetScreenToWorld(camera: Camera2D, position: Vector2): Vector2`

**Purpose:** `GetScreenToWorld` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** camera: Camera2D, position: Vector2

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetScreenToWorld(camera, position)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetWorldToScreen`

**Signature:** `function GetWorldToScreen(camera: Camera2D, position: Vector2): Vector2`

**Purpose:** `GetWorldToScreen` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** camera: Camera2D, position: Vector2

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetWorldToScreen(camera, position)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetVectorX`

**Signature:** `function GetVectorX(vector: Vector2): float`

**Purpose:** `GetVectorX` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** vector: Vector2

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetVectorX(vector)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetVectorY`

**Signature:** `function GetVectorY(vector: Vector2): float`

**Purpose:** `GetVectorY` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** vector: Vector2

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetVectorY(vector)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateRectangle`

**Signature:** `function CreateRectangle(x: float, y: float, width: float, height: float): Rectangle`

**Purpose:** `CreateRectangle` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** x: float, y: float, width: float, height: float

**Return:** `Rectangle`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateRectangle(x, y, width, height)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRectangleX`

**Signature:** `function GetRectangleX(rectangle: Rectangle): float`

**Purpose:** `GetRectangleX` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** rectangle: Rectangle

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRectangleX(rectangle)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRectangleY`

**Signature:** `function GetRectangleY(rectangle: Rectangle): float`

**Purpose:** `GetRectangleY` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** rectangle: Rectangle

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRectangleY(rectangle)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRectangleWidth`

**Signature:** `function GetRectangleWidth(rectangle: Rectangle): float`

**Purpose:** `GetRectangleWidth` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** rectangle: Rectangle

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRectangleWidth(rectangle)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRectangleHeight`

**Signature:** `function GetRectangleHeight(rectangle: Rectangle): float`

**Purpose:** `GetRectangleHeight` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** rectangle: Rectangle

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRectangleHeight(rectangle)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateRectangleOccluder`

**Signature:** `function CreateRectangleOccluder(x: float, y: float, width: float, height: float): Occluder`

**Purpose:** `CreateRectangleOccluder` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** x: float, y: float, width: float, height: float

**Return:** `Occluder`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateRectangleOccluder(x, y, width, height)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

