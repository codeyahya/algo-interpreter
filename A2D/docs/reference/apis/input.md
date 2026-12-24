# input API inventory

18 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `IsKeyDown`

**Signature:** `function IsKeyDown(key: int): boolean`

**Purpose:** `IsKeyDown` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** key: int

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsKeyDown(key)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsKeyPressed`

**Signature:** `function IsKeyPressed(key: int): boolean`

**Purpose:** `IsKeyPressed` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** key: int

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsKeyPressed(key)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsKeyReleased`

**Signature:** `function IsKeyReleased(key: int): boolean`

**Purpose:** `IsKeyReleased` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** key: int

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsKeyReleased(key)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetKeyPressed`

**Signature:** `function GetKeyPressed(): int`

**Purpose:** `GetKeyPressed` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetKeyPressed()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetCharPressed`

**Signature:** `function GetCharPressed(): int`

**Purpose:** `GetCharPressed` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetCharPressed()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsMouseButtonDown`

**Signature:** `function IsMouseButtonDown(button: int): boolean`

**Purpose:** `IsMouseButtonDown` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** button: int

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsMouseButtonDown(button)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsMouseButtonPressed`

**Signature:** `function IsMouseButtonPressed(button: int): boolean`

**Purpose:** `IsMouseButtonPressed` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** button: int

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsMouseButtonPressed(button)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsMouseButtonReleased`

**Signature:** `function IsMouseButtonReleased(button: int): boolean`

**Purpose:** `IsMouseButtonReleased` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** button: int

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsMouseButtonReleased(button)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMousePosition`

**Signature:** `function GetMousePosition(): Vector2`

**Purpose:** `GetMousePosition` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMousePosition()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMouseX`

**Signature:** `function GetMouseX(): float`

**Purpose:** `GetMouseX` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMouseX()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMouseY`

**Signature:** `function GetMouseY(): float`

**Purpose:** `GetMouseY` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMouseY()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetMousePosition`

**Signature:** `procedure SetMousePosition(x: float, y: float)`

**Purpose:** `SetMousePosition` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** x: float, y: float

**Return:** none (procedure).

**Example call form:**

``algo
SetMousePosition(x, y)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMouseWheelMove`

**Signature:** `function GetMouseWheelMove(): float`

**Purpose:** `GetMouseWheelMove` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMouseWheelMove()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetMouseCursor`

**Signature:** `procedure SetMouseCursor(cursor: int)`

**Purpose:** `SetMouseCursor` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** cursor: int

**Return:** none (procedure).

**Example call form:**

``algo
SetMouseCursor(cursor)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ShowCursor`

**Signature:** `procedure ShowCursor()`

**Purpose:** `ShowCursor` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
ShowCursor()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `HideCursor`

**Signature:** `procedure HideCursor()`

**Purpose:** `HideCursor` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
HideCursor()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsCursorHidden`

**Signature:** `function IsCursorHidden(): boolean`

**Purpose:** `IsCursorHidden` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsCursorHidden()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsCursorOnScreen`

**Signature:** `function IsCursorOnScreen(): boolean`

**Purpose:** `IsCursorOnScreen` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsCursorOnScreen()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

