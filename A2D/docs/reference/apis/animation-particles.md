# animation particles API inventory

37 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `CreateSpriteAnimation`

**Signature:** `function CreateSpriteAnimation(texture: Texture, startColumn: int, startRow: int, frameWidth: int, frameHeight: int, frameCount: int, framesPerSecond: float, looping: boolean, reverse: boolean): SpriteAnimation`

**Purpose:** `CreateSpriteAnimation` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** texture: Texture, startColumn: int, startRow: int, frameWidth: int, frameHeight: int, frameCount: int, framesPerSecond: float, looping: boolean, reverse: boolean

**Return:** `SpriteAnimation`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateSpriteAnimation(texture, startColumn, startRow, frameWidth, frameHeight, frameCount, framesPerSecond, looping, reverse)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroySpriteAnimation`

**Signature:** `procedure DestroySpriteAnimation(animation: SpriteAnimation)`

**Purpose:** `DestroySpriteAnimation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation

**Return:** none (procedure).

**Example call form:**

``algo
DestroySpriteAnimation(animation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PlayAnimation`

**Signature:** `procedure PlayAnimation(animation: SpriteAnimation)`

**Purpose:** `PlayAnimation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation

**Return:** none (procedure).

**Example call form:**

``algo
PlayAnimation(animation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PauseAnimation`

**Signature:** `procedure PauseAnimation(animation: SpriteAnimation)`

**Purpose:** `PauseAnimation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation

**Return:** none (procedure).

**Example call form:**

``algo
PauseAnimation(animation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ResumeAnimation`

**Signature:** `procedure ResumeAnimation(animation: SpriteAnimation)`

**Purpose:** `ResumeAnimation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation

**Return:** none (procedure).

**Example call form:**

``algo
ResumeAnimation(animation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `StopAnimation`

**Signature:** `procedure StopAnimation(animation: SpriteAnimation)`

**Purpose:** `StopAnimation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation

**Return:** none (procedure).

**Example call form:**

``algo
StopAnimation(animation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `RestartAnimation`

**Signature:** `procedure RestartAnimation(animation: SpriteAnimation)`

**Purpose:** `RestartAnimation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation

**Return:** none (procedure).

**Example call form:**

``algo
RestartAnimation(animation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetAnimationSpeed`

**Signature:** `procedure SetAnimationSpeed(animation: SpriteAnimation, framesPerSecond: float)`

**Purpose:** `SetAnimationSpeed` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation, framesPerSecond: float

**Return:** none (procedure).

**Example call form:**

``algo
SetAnimationSpeed(animation, framesPerSecond)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetAnimationLooping`

**Signature:** `procedure SetAnimationLooping(animation: SpriteAnimation, looping: boolean)`

**Purpose:** `SetAnimationLooping` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation, looping: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetAnimationLooping(animation, looping)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetAnimationFrame`

**Signature:** `procedure SetAnimationFrame(animation: SpriteAnimation, frame: int)`

**Purpose:** `SetAnimationFrame` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation, frame: int

**Return:** none (procedure).

**Example call form:**

``algo
SetAnimationFrame(animation, frame)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetAnimationFrame`

**Signature:** `function GetAnimationFrame(animation: SpriteAnimation): int`

**Purpose:** `GetAnimationFrame` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetAnimationFrame(animation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsAnimationPlaying`

**Signature:** `function IsAnimationPlaying(animation: SpriteAnimation): boolean`

**Purpose:** `IsAnimationPlaying` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsAnimationPlaying(animation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsAnimationFinished`

**Signature:** `function IsAnimationFinished(animation: SpriteAnimation): boolean`

**Purpose:** `IsAnimationFinished` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsAnimationFinished(animation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawAnimation`

**Signature:** `procedure DrawAnimation(animation: SpriteAnimation, position: Vector2, scale: float, rotation: float, origin: Vector2, tint: Color)`

**Purpose:** `DrawAnimation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** animation: SpriteAnimation, position: Vector2, scale: float, rotation: float, origin: Vector2, tint: Color

**Return:** none (procedure).

**Example call form:**

``algo
DrawAnimation(animation, position, scale, rotation, origin, tint)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateParticleSystem`

**Signature:** `function CreateParticleSystem(maxCount: int, seed: int): ParticleSystem`

**Purpose:** `CreateParticleSystem` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** maxCount: int, seed: int

**Return:** `ParticleSystem`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateParticleSystem(maxCount, seed)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroyParticleSystem`

**Signature:** `procedure DestroyParticleSystem(system: ParticleSystem)`

**Purpose:** `DestroyParticleSystem` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem

**Return:** none (procedure).

**Example call form:**

``algo
DestroyParticleSystem(system)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticleEmissionRate`

**Signature:** `procedure SetParticleEmissionRate(system: ParticleSystem, particlesPerSecond: float)`

**Purpose:** `SetParticleEmissionRate` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, particlesPerSecond: float

**Return:** none (procedure).

**Example call form:**

``algo
SetParticleEmissionRate(system, particlesPerSecond)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticleLifetime`

**Signature:** `procedure SetParticleLifetime(system: ParticleSystem, minimumSeconds: float, maximumSeconds: float)`

**Purpose:** `SetParticleLifetime` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, minimumSeconds: float, maximumSeconds: float

**Return:** none (procedure).

**Example call form:**

``algo
SetParticleLifetime(system, minimumSeconds, maximumSeconds)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticlePosition`

**Signature:** `procedure SetParticlePosition(system: ParticleSystem, position: Vector2, variation: Vector2)`

**Purpose:** `SetParticlePosition` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, position: Vector2, variation: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetParticlePosition(system, position, variation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticleVelocity`

**Signature:** `procedure SetParticleVelocity(system: ParticleSystem, velocity: Vector2, variation: Vector2)`

**Purpose:** `SetParticleVelocity` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, velocity: Vector2, variation: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetParticleVelocity(system, velocity, variation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticleAcceleration`

**Signature:** `procedure SetParticleAcceleration(system: ParticleSystem, acceleration: Vector2)`

**Purpose:** `SetParticleAcceleration` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, acceleration: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetParticleAcceleration(system, acceleration)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticleSize`

**Signature:** `procedure SetParticleSize(system: ParticleSystem, startSize: float, endSize: float, variation: float)`

**Purpose:** `SetParticleSize` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, startSize: float, endSize: float, variation: float

**Return:** none (procedure).

**Example call form:**

``algo
SetParticleSize(system, startSize, endSize, variation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticleColor`

**Signature:** `procedure SetParticleColor(system: ParticleSystem, startColor: Color, endColor: Color, variation: float)`

**Purpose:** `SetParticleColor` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, startColor: Color, endColor: Color, variation: float

**Return:** none (procedure).

**Example call form:**

``algo
SetParticleColor(system, startColor, endColor, variation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticleRotation`

**Signature:** `procedure SetParticleRotation(system: ParticleSystem, degrees: float, degreesPerSecond: float, variation: float)`

**Purpose:** `SetParticleRotation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, degrees: float, degreesPerSecond: float, variation: float

**Return:** none (procedure).

**Example call form:**

``algo
SetParticleRotation(system, degrees, degreesPerSecond, variation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticleMaxCount`

**Signature:** `procedure SetParticleMaxCount(system: ParticleSystem, maxCount: int)`

**Purpose:** `SetParticleMaxCount` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, maxCount: int

**Return:** none (procedure).

**Example call form:**

``algo
SetParticleMaxCount(system, maxCount)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticleTexture`

**Signature:** `procedure SetParticleTexture(system: ParticleSystem, texture: Texture)`

**Purpose:** `SetParticleTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, texture: Texture

**Return:** none (procedure).

**Example call form:**

``algo
SetParticleTexture(system, texture)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ClearParticleTexture`

**Signature:** `procedure ClearParticleTexture(system: ParticleSystem)`

**Purpose:** `ClearParticleTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem

**Return:** none (procedure).

**Example call form:**

``algo
ClearParticleTexture(system)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetParticleBlendMode`

**Signature:** `procedure SetParticleBlendMode(system: ParticleSystem, mode: int)`

**Purpose:** `SetParticleBlendMode` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, mode: int

**Return:** none (procedure).

**Example call form:**

``algo
SetParticleBlendMode(system, mode)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `EmitParticles`

**Signature:** `procedure EmitParticles(system: ParticleSystem, count: int)`

**Purpose:** `EmitParticles` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem, count: int

**Return:** none (procedure).

**Example call form:**

``algo
EmitParticles(system, count)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `StartParticleSystem`

**Signature:** `procedure StartParticleSystem(system: ParticleSystem)`

**Purpose:** `StartParticleSystem` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem

**Return:** none (procedure).

**Example call form:**

``algo
StartParticleSystem(system)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `StopParticleSystem`

**Signature:** `procedure StopParticleSystem(system: ParticleSystem)`

**Purpose:** `StopParticleSystem` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem

**Return:** none (procedure).

**Example call form:**

``algo
StopParticleSystem(system)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PauseParticleSystem`

**Signature:** `procedure PauseParticleSystem(system: ParticleSystem)`

**Purpose:** `PauseParticleSystem` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem

**Return:** none (procedure).

**Example call form:**

``algo
PauseParticleSystem(system)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ResumeParticleSystem`

**Signature:** `procedure ResumeParticleSystem(system: ParticleSystem)`

**Purpose:** `ResumeParticleSystem` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem

**Return:** none (procedure).

**Example call form:**

``algo
ResumeParticleSystem(system)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ClearParticleSystem`

**Signature:** `procedure ClearParticleSystem(system: ParticleSystem)`

**Purpose:** `ClearParticleSystem` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem

**Return:** none (procedure).

**Example call form:**

``algo
ClearParticleSystem(system)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsParticleSystemActive`

**Signature:** `function IsParticleSystemActive(system: ParticleSystem): boolean`

**Purpose:** `IsParticleSystemActive` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsParticleSystemActive(system)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetParticleCount`

**Signature:** `function GetParticleCount(system: ParticleSystem): int`

**Purpose:** `GetParticleCount` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetParticleCount(system)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawParticleSystem`

**Signature:** `procedure DrawParticleSystem(system: ParticleSystem)`

**Purpose:** `DrawParticleSystem` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** system: ParticleSystem

**Return:** none (procedure).

**Example call form:**

``algo
DrawParticleSystem(system)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

