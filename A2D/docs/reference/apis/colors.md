# colors API inventory

7 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `CreateColor`

**Signature:** `function CreateColor(r: int, g: int, b: int, a: int): Color`

**Purpose:** `CreateColor` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** r: int, g: int, b: int, a: int

**Return:** `Color`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateColor(r, g, b, a)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `Fade`

**Signature:** `function Fade(color: Color, alpha: float): Color`

**Purpose:** `Fade` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** color: Color, alpha: float

**Return:** `Color`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
Fade(color, alpha)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ColorAlpha`

**Signature:** `function ColorAlpha(color: Color, alpha: float): Color`

**Purpose:** `ColorAlpha` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** color: Color, alpha: float

**Return:** `Color`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
ColorAlpha(color, alpha)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ColorLerp`

**Signature:** `function ColorLerp(start: Color, end: Color, amount: float): Color`

**Purpose:** `ColorLerp` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** start: Color, end: Color, amount: float

**Return:** `Color`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
ColorLerp(start, end, amount)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ColorTint`

**Signature:** `function ColorTint(color: Color, tint: Color): Color`

**Purpose:** `ColorTint` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** color: Color, tint: Color

**Return:** `Color`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
ColorTint(color, tint)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ColorBrightness`

**Signature:** `function ColorBrightness(color: Color, amount: float): Color`

**Purpose:** `ColorBrightness` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** color: Color, amount: float

**Return:** `Color`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
ColorBrightness(color, amount)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ColorInvert`

**Signature:** `function ColorInvert(color: Color): Color`

**Purpose:** `ColorInvert` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** color: Color

**Return:** `Color`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
ColorInvert(color)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

