# shaders post processing API inventory

21 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `LoadShader`

**Signature:** `function LoadShader(path: string): Shader`

**Purpose:** `LoadShader` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** path: string

**Return:** `Shader`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
LoadShader(path)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `UnloadShader`

**Signature:** `procedure UnloadShader(shader: Shader)`

**Purpose:** `UnloadShader` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** shader: Shader

**Return:** none (procedure).

**Example call form:**

``algo
UnloadShader(shader)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsShaderValid`

**Signature:** `function IsShaderValid(shader: Shader): boolean`

**Purpose:** `IsShaderValid` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** shader: Shader

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsShaderValid(shader)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetShader`

**Signature:** `procedure SetShader(shader: Shader)`

**Purpose:** `SetShader` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** shader: Shader

**Return:** none (procedure).

**Example call form:**

``algo
SetShader(shader)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `BeginShaderMode`

**Signature:** `procedure BeginShaderMode(shader: Shader)`

**Purpose:** `BeginShaderMode` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** shader: Shader

**Return:** none (procedure).

**Example call form:**

``algo
BeginShaderMode(shader)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `EndShaderMode`

**Signature:** `procedure EndShaderMode()`

**Purpose:** `EndShaderMode` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
EndShaderMode()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetShaderFloat`

**Signature:** `procedure SetShaderFloat(shader: Shader, slot: int, value: float)`

**Purpose:** `SetShaderFloat` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** shader: Shader, slot: int, value: float

**Return:** none (procedure).

**Example call form:**

``algo
SetShaderFloat(shader, slot, value)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetShaderVector`

**Signature:** `procedure SetShaderVector(shader: Shader, slot: int, value: Vector2)`

**Purpose:** `SetShaderVector` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** shader: Shader, slot: int, value: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetShaderVector(shader, slot, value)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetShaderColor`

**Signature:** `procedure SetShaderColor(shader: Shader, slot: int, value: Color)`

**Purpose:** `SetShaderColor` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** shader: Shader, slot: int, value: Color

**Return:** none (procedure).

**Example call form:**

``algo
SetShaderColor(shader, slot, value)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetShaderTexture`

**Signature:** `procedure SetShaderTexture(shader: Shader, texture: Texture)`

**Purpose:** `SetShaderTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** shader: Shader, texture: Texture

**Return:** none (procedure).

**Example call form:**

``algo
SetShaderTexture(shader, texture)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `InitializePostProcessing`

**Signature:** `procedure InitializePostProcessing()`

**Purpose:** `InitializePostProcessing` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
InitializePostProcessing()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ClosePostProcessing`

**Signature:** `procedure ClosePostProcessing()`

**Purpose:** `ClosePostProcessing` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
ClosePostProcessing()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetPostProcessingEnabled`

**Signature:** `procedure SetPostProcessingEnabled(enabled: boolean)`

**Purpose:** `SetPostProcessingEnabled` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetPostProcessingEnabled(enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsPostProcessingEnabled`

**Signature:** `function IsPostProcessingEnabled(): boolean`

**Purpose:** `IsPostProcessingEnabled` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsPostProcessingEnabled()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `AddPostProcessingEffect`

**Signature:** `function AddPostProcessingEffect(name: string): PostProcessingEffect`

**Purpose:** `AddPostProcessingEffect` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** name: string

**Return:** `PostProcessingEffect`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
AddPostProcessingEffect(name)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `RemovePostProcessingEffect`

**Signature:** `procedure RemovePostProcessingEffect(effect: PostProcessingEffect)`

**Purpose:** `RemovePostProcessingEffect` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** effect: PostProcessingEffect

**Return:** none (procedure).

**Example call form:**

``algo
RemovePostProcessingEffect(effect)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsPostProcessingEffectValid`

**Signature:** `function IsPostProcessingEffectValid(effect: PostProcessingEffect): boolean`

**Purpose:** `IsPostProcessingEffectValid` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** effect: PostProcessingEffect

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsPostProcessingEffectValid(effect)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ClearPostProcessingEffects`

**Signature:** `procedure ClearPostProcessingEffects()`

**Purpose:** `ClearPostProcessingEffects` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
ClearPostProcessingEffects()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetPostProcessingParameter`

**Signature:** `procedure SetPostProcessingParameter(effect: PostProcessingEffect, slot: int, value: float)`

**Purpose:** `SetPostProcessingParameter` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** effect: PostProcessingEffect, slot: int, value: float

**Return:** none (procedure).

**Example call form:**

``algo
SetPostProcessingParameter(effect, slot, value)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `BeginPostProcessing`

**Signature:** `procedure BeginPostProcessing()`

**Purpose:** `BeginPostProcessing` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
BeginPostProcessing()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ApplyPostProcessing`

**Signature:** `procedure ApplyPostProcessing()`

**Purpose:** `ApplyPostProcessing` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
ApplyPostProcessing()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

