# application lifecycle API inventory

7 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). The viewport queries report logical dimensions, physical drawable dimensions, and the current DPI scale.

## `CreateWindow`

**Signature:** `function CreateWindow(title: string, width: int, height: int): Window`

**Purpose:** `CreateWindow` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** title: string, width: int, height: int

**Return:** `Window`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateWindow(title, width, height)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## Viewport queries

`GetScreenWidth(): int` and `GetScreenHeight(): int` return the current logical client dimensions. They update after window resize and DPI changes. Use them with `Camera2D` to fit a fixed logical scene.

`GetDrawableWidth(): int` and `GetDrawableHeight(): int` return the physical drawable surface dimensions used by the GPU. `GetDpiScale(): float` returns the current logical-to-physical scale. The physical dimensions equal the logical dimensions multiplied by this scale, subject to integer rounding.

```algo
screenWidth = GetScreenWidth()
screenHeight = GetScreenHeight()
drawableWidth = GetDrawableWidth()
drawableHeight = GetDrawableHeight()
dpiScale = GetDpiScale()
```

## `Run`

**Signature:** `procedure Run()`

**Purpose:** `Run` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
Run()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

