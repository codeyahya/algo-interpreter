# fonts text API inventory

8 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `LoadFont`

**Signature:** `function LoadFont(path: string): Font`

**Purpose:** `LoadFont` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** path: string

**Return:** `Font`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
LoadFont(path)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `UnloadFont`

**Signature:** `procedure UnloadFont(font: Font)`

**Purpose:** `UnloadFont` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** font: Font

**Return:** none (procedure).

**Example call form:**

``algo
UnloadFont(font)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetDefaultFont`

**Signature:** `procedure SetDefaultFont(font: Font)`

**Purpose:** `SetDefaultFont` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** font: Font

**Return:** none (procedure).

**Example call form:**

``algo
SetDefaultFont(font)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawText`

**Signature:** `procedure DrawText(text: string, position: Vector2, fontSize: float, color: Color)`

**Purpose:** `DrawText` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** text: string, position: Vector2, fontSize: float, color: Color

**Return:** none (procedure).

**Example call form:**

``algo
DrawText(text, position, fontSize, color)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawTextEx`

**Signature:** `procedure DrawTextEx(font: Font, text: string, position: Vector2, fontSize: float, characterSpacing: float, lineSpacing: float, color: Color)`

**Purpose:** `DrawTextEx` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** font: Font, text: string, position: Vector2, fontSize: float, characterSpacing: float, lineSpacing: float, color: Color

**Return:** none (procedure).

**Example call form:**

``algo
DrawTextEx(font, text, position, fontSize, characterSpacing, lineSpacing, color)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawTextWrapped`

**Signature:** `procedure DrawTextWrapped(font: Font, text: string, position: Vector2, fontSize: float, maxWidth: float, characterSpacing: float, lineSpacing: float, color: Color)`

**Purpose:** `DrawTextWrapped` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** font: Font, text: string, position: Vector2, fontSize: float, maxWidth: float, characterSpacing: float, lineSpacing: float, color: Color

**Return:** none (procedure).

**Example call form:**

``algo
DrawTextWrapped(font, text, position, fontSize, maxWidth, characterSpacing, lineSpacing, color)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `MeasureText`

**Signature:** `function MeasureText(text: string, fontSize: float): Vector2`

**Purpose:** `MeasureText` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** text: string, fontSize: float

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
MeasureText(text, fontSize)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `MeasureTextEx`

**Signature:** `function MeasureTextEx(font: Font, text: string, fontSize: float, characterSpacing: float, lineSpacing: float): Vector2`

**Purpose:** `MeasureTextEx` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** font: Font, text: string, fontSize: float, characterSpacing: float, lineSpacing: float

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
MeasureTextEx(font, text, fontSize, characterSpacing, lineSpacing)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

