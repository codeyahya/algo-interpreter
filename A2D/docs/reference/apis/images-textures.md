# images textures API inventory

40 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `LoadImage`

**Signature:** `function LoadImage(path: string): Image`

**Purpose:** `LoadImage` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** path: string

**Return:** `Image`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
LoadImage(path)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateImage`

**Signature:** `function CreateImage(width: int, height: int, color: Color): Image`

**Purpose:** `CreateImage` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** width: int, height: int, color: Color

**Return:** `Image`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateImage(width, height, color)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `UnloadImage`

**Signature:** `procedure UnloadImage(image: Image)`

**Purpose:** `UnloadImage` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image

**Return:** none (procedure).

**Example call form:**

``algo
UnloadImage(image)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ResizeImage`

**Signature:** `procedure ResizeImage(image: Image, width: int, height: int)`

**Purpose:** `ResizeImage` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image, width: int, height: int

**Return:** none (procedure).

**Example call form:**

``algo
ResizeImage(image, width, height)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CropImage`

**Signature:** `procedure CropImage(image: Image, x: int, y: int, width: int, height: int)`

**Purpose:** `CropImage` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image, x: int, y: int, width: int, height: int

**Return:** none (procedure).

**Example call form:**

``algo
CropImage(image, x, y, width, height)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `FlipImage`

**Signature:** `procedure FlipImage(image: Image, horizontal: boolean, vertical: boolean)`

**Purpose:** `FlipImage` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image, horizontal: boolean, vertical: boolean

**Return:** none (procedure).

**Example call form:**

``algo
FlipImage(image, horizontal, vertical)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `RotateImage`

**Signature:** `procedure RotateImage(image: Image, degrees: float)`

**Purpose:** `RotateImage` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image, degrees: float

**Return:** none (procedure).

**Example call form:**

``algo
RotateImage(image, degrees)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetImageWidth`

**Signature:** `function GetImageWidth(image: Image): int`

**Purpose:** `GetImageWidth` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetImageWidth(image)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetImageHeight`

**Signature:** `function GetImageHeight(image: Image): int`

**Purpose:** `GetImageHeight` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetImageHeight(image)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetImageColor`

**Signature:** `function GetImageColor(image: Image, x: int, y: int): Color`

**Purpose:** `GetImageColor` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image, x: int, y: int

**Return:** `Color`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetImageColor(image, x, y)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetImageColor`

**Signature:** `procedure SetImageColor(image: Image, x: int, y: int, color: Color)`

**Purpose:** `SetImageColor` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image, x: int, y: int, color: Color

**Return:** none (procedure).

**Example call form:**

``algo
SetImageColor(image, x, y, color)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ExportImage`

**Signature:** `function ExportImage(image: Image, path: string): boolean`

**Purpose:** `ExportImage` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image, path: string

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
ExportImage(image, path)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `LoadTexture`

**Signature:** `function LoadTexture(path: string): Texture`

**Purpose:** `LoadTexture` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** path: string

**Return:** `Texture`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
LoadTexture(path)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `LoadTextureFromImage`

**Signature:** `function LoadTextureFromImage(image: Image): Texture`

**Purpose:** `LoadTextureFromImage` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** image: Image

**Return:** `Texture`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
LoadTextureFromImage(image)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `UnloadTexture`

**Signature:** `procedure UnloadTexture(texture: Texture)`

**Purpose:** `UnloadTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture

**Return:** none (procedure).

**Example call form:**

``algo
UnloadTexture(texture)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `UpdateTexture`

**Signature:** `procedure UpdateTexture(texture: Texture, image: Image)`

**Purpose:** `UpdateTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, image: Image

**Return:** none (procedure).

**Example call form:**

``algo
UpdateTexture(texture, image)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetTextureWidth`

**Signature:** `function GetTextureWidth(texture: Texture): int`

**Purpose:** `GetTextureWidth` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetTextureWidth(texture)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetTextureHeight`

**Signature:** `function GetTextureHeight(texture: Texture): int`

**Purpose:** `GetTextureHeight` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetTextureHeight(texture)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTextureFilter`

**Signature:** `procedure SetTextureFilter(texture: Texture, filter: int)`

**Purpose:** `SetTextureFilter` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, filter: int

**Return:** none (procedure).

**Example call form:**

``algo
SetTextureFilter(texture, filter)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTextureWrap`

**Signature:** `procedure SetTextureWrap(texture: Texture, wrap: int)`

**Purpose:** `SetTextureWrap` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, wrap: int

**Return:** none (procedure).

**Example call form:**

``algo
SetTextureWrap(texture, wrap)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTextureNormalMap`

**Signature:** `procedure SetTextureNormalMap(texture: Texture, normalMap: Texture)`

**Purpose:** `SetTextureNormalMap` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, normalMap: Texture

**Return:** none (procedure).

**Example call form:**

``algo
SetTextureNormalMap(texture, normalMap)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ClearTextureNormalMap`

**Signature:** `procedure ClearTextureNormalMap(texture: Texture)`

**Purpose:** `ClearTextureNormalMap` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture

**Return:** none (procedure).

**Example call form:**

``algo
ClearTextureNormalMap(texture)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTextureLightingEnabled`

**Signature:** `procedure SetTextureLightingEnabled(texture: Texture, enabled: boolean)`

**Purpose:** `SetTextureLightingEnabled` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetTextureLightingEnabled(texture, enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTextureEmission`

**Signature:** `procedure SetTextureEmission(texture: Texture, color: Color)`

**Purpose:** `SetTextureEmission` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, color: Color

**Return:** none (procedure).

**Example call form:**

``algo
SetTextureEmission(texture, color)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTextureAmbientFactor`

**Signature:** `procedure SetTextureAmbientFactor(texture: Texture, factor: float)`

**Purpose:** `SetTextureAmbientFactor` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, factor: float

**Return:** none (procedure).

**Example call form:**

``algo
SetTextureAmbientFactor(texture, factor)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTextureShadowCasting`

**Signature:** `procedure SetTextureShadowCasting(texture: Texture, enabled: boolean)`

**Purpose:** `SetTextureShadowCasting` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetTextureShadowCasting(texture, enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawTexture`

**Signature:** `procedure DrawTexture(texture: Texture, x: float, y: float, tint: Color)`

**Purpose:** `DrawTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, x: float, y: float, tint: Color

**Return:** none (procedure).

**Example call form:**

``algo
DrawTexture(texture, x, y, tint)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawTextureEx`

**Signature:** `procedure DrawTextureEx(texture: Texture, position: Vector2, rotation: float, scale: float, tint: Color)`

**Purpose:** `DrawTextureEx` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, position: Vector2, rotation: float, scale: float, tint: Color

**Return:** none (procedure).

**Example call form:**

``algo
DrawTextureEx(texture, position, rotation, scale, tint)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawTextureRec`

**Signature:** `procedure DrawTextureRec(texture: Texture, source: Rectangle, position: Vector2, tint: Color)`

**Purpose:** `DrawTextureRec` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, source: Rectangle, position: Vector2, tint: Color

**Return:** none (procedure).

**Example call form:**

``algo
DrawTextureRec(texture, source, position, tint)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawTexturePro`

**Signature:** `procedure DrawTexturePro(texture: Texture, source: Rectangle, destination: Rectangle, origin: Vector2, rotation: float, tint: Color)`

**Purpose:** `DrawTexturePro` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, source: Rectangle, destination: Rectangle, origin: Vector2, rotation: float, tint: Color

**Return:** none (procedure).

**Example call form:**

``algo
DrawTexturePro(texture, source, destination, origin, rotation, tint)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateRenderTexture`

**Signature:** `function CreateRenderTexture(width: int, height: int): RenderTexture`

**Purpose:** `CreateRenderTexture` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** width: int, height: int

**Return:** `RenderTexture`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateRenderTexture(width, height)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroyRenderTexture`

**Signature:** `procedure DestroyRenderTexture(target: RenderTexture)`

**Purpose:** `DestroyRenderTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** target: RenderTexture

**Return:** none (procedure).

**Example call form:**

``algo
DestroyRenderTexture(target)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `BeginTextureMode`

**Signature:** `procedure BeginTextureMode(target: RenderTexture)`

**Purpose:** `BeginTextureMode` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** target: RenderTexture

**Return:** none (procedure).

**Example call form:**

``algo
BeginTextureMode(target)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `EndTextureMode`

**Signature:** `procedure EndTextureMode()`

**Purpose:** `EndTextureMode` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
EndTextureMode()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawRenderTexture`

**Signature:** `procedure DrawRenderTexture(target: RenderTexture, position: Vector2, scale: float, tint: Color)`

**Purpose:** `DrawRenderTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** target: RenderTexture, position: Vector2, scale: float, tint: Color

**Return:** none (procedure).

**Example call form:**

``algo
DrawRenderTexture(target, position, scale, tint)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRenderTextureWidth`

**Signature:** `function GetRenderTextureWidth(target: RenderTexture): int`

**Purpose:** `GetRenderTextureWidth` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** target: RenderTexture

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRenderTextureWidth(target)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRenderTextureHeight`

**Signature:** `function GetRenderTextureHeight(target: RenderTexture): int`

**Purpose:** `GetRenderTextureHeight` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** target: RenderTexture

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRenderTextureHeight(target)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsRenderTextureValid`

**Signature:** `function IsRenderTextureValid(target: RenderTexture): boolean`

**Purpose:** `IsRenderTextureValid` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** target: RenderTexture

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsRenderTextureValid(target)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTextureOccluderEnabled`

**Signature:** `procedure SetTextureOccluderEnabled(occluder: Occluder, enabled: boolean)`

**Purpose:** `SetTextureOccluderEnabled` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** occluder: Occluder, enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetTextureOccluderEnabled(occluder, enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetTextureOccluderThreshold`

**Signature:** `procedure SetTextureOccluderThreshold(occluder: Occluder, alphaThreshold: int)`

**Purpose:** `SetTextureOccluderThreshold` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** occluder: Occluder, alphaThreshold: int

**Return:** none (procedure).

**Example call form:**

``algo
SetTextureOccluderThreshold(occluder, alphaThreshold)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

