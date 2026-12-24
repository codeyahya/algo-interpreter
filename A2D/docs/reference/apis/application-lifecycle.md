# application lifecycle API inventory

2 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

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

