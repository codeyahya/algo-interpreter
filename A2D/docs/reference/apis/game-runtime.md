# game runtime API inventory

55 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `InitializeGameRuntime`

**Signature:** `procedure InitializeGameRuntime()`

**Purpose:** `InitializeGameRuntime` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
InitializeGameRuntime()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ShutdownGameRuntime`

**Signature:** `procedure ShutdownGameRuntime()`

**Purpose:** `ShutdownGameRuntime` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
ShutdownGameRuntime()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsGameRuntimeInitialized`

**Signature:** `function IsGameRuntimeInitialized(): boolean`

**Purpose:** `IsGameRuntimeInitialized` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsGameRuntimeInitialized()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `RegisterGameState`

**Signature:** `function RegisterGameState(name: string, onEnter: string, onUpdate: string, onFixedUpdate: string, onDraw: string, onExit: string): GameState`

**Purpose:** `RegisterGameState` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** name: string, onEnter: string, onUpdate: string, onFixedUpdate: string, onDraw: string, onExit: string

**Return:** `GameState`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
RegisterGameState(name, onEnter, onUpdate, onFixedUpdate, onDraw, onExit)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PushGameState`

**Signature:** `procedure PushGameState(state: GameState, renderUnderlying: boolean, updateUnderlying: boolean)`

**Purpose:** `PushGameState` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** state: GameState, renderUnderlying: boolean, updateUnderlying: boolean

**Return:** none (procedure).

**Example call form:**

``algo
PushGameState(state, renderUnderlying, updateUnderlying)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ReplaceGameState`

**Signature:** `procedure ReplaceGameState(state: GameState, renderUnderlying: boolean, updateUnderlying: boolean)`

**Purpose:** `ReplaceGameState` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** state: GameState, renderUnderlying: boolean, updateUnderlying: boolean

**Return:** none (procedure).

**Example call form:**

``algo
ReplaceGameState(state, renderUnderlying, updateUnderlying)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PopGameState`

**Signature:** `procedure PopGameState()`

**Purpose:** `PopGameState` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
PopGameState()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetCurrentGameState`

**Signature:** `function GetCurrentGameState(): GameState`

**Purpose:** `GetCurrentGameState` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `GameState`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetCurrentGameState()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroyGameState`

**Signature:** `procedure DestroyGameState(state: GameState)`

**Purpose:** `DestroyGameState` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** state: GameState

**Return:** none (procedure).

**Example call form:**

``algo
DestroyGameState(state)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PauseGameState`

**Signature:** `procedure PauseGameState(state: GameState)`

**Purpose:** `PauseGameState` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** state: GameState

**Return:** none (procedure).

**Example call form:**

``algo
PauseGameState(state)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ResumeGameState`

**Signature:** `procedure ResumeGameState(state: GameState)`

**Purpose:** `ResumeGameState` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** state: GameState

**Return:** none (procedure).

**Example call form:**

``algo
ResumeGameState(state)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetGameStateInputEnabled`

**Signature:** `procedure SetGameStateInputEnabled(state: GameState, enabled: boolean)`

**Purpose:** `SetGameStateInputEnabled` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** state: GameState, enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetGameStateInputEnabled(state, enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsGameStateActive`

**Signature:** `function IsGameStateActive(state: GameState): boolean`

**Purpose:** `IsGameStateActive` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** state: GameState

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsGameStateActive(state)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsGameStateInputActive`

**Signature:** `function IsGameStateInputActive(state: GameState): boolean`

**Purpose:** `IsGameStateInputActive` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** state: GameState

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsGameStateInputActive(state)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `RegisterGameScene`

**Signature:** `function RegisterGameScene(name: string, onLoad: string, onUnload: string, onUpdate: string, onFixedUpdate: string, onDraw: string): GameScene`

**Purpose:** `RegisterGameScene` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** name: string, onLoad: string, onUnload: string, onUpdate: string, onFixedUpdate: string, onDraw: string

**Return:** `GameScene`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
RegisterGameScene(name, onLoad, onUnload, onUpdate, onFixedUpdate, onDraw)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `LoadGameScene`

**Signature:** `procedure LoadGameScene(scene: GameScene)`

**Purpose:** `LoadGameScene` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** scene: GameScene

**Return:** none (procedure).

**Example call form:**

``algo
LoadGameScene(scene)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `UnloadGameScene`

**Signature:** `procedure UnloadGameScene(scene: GameScene)`

**Purpose:** `UnloadGameScene` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** scene: GameScene

**Return:** none (procedure).

**Example call form:**

``algo
UnloadGameScene(scene)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroyGameScene`

**Signature:** `procedure DestroyGameScene(scene: GameScene)`

**Purpose:** `DestroyGameScene` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** scene: GameScene

**Return:** none (procedure).

**Example call form:**

``algo
DestroyGameScene(scene)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SwitchGameScene`

**Signature:** `procedure SwitchGameScene(scene: GameScene)`

**Purpose:** `SwitchGameScene` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** scene: GameScene

**Return:** none (procedure).

**Example call form:**

``algo
SwitchGameScene(scene)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsGameSceneActive`

**Signature:** `function IsGameSceneActive(scene: GameScene): boolean`

**Purpose:** `IsGameSceneActive` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** scene: GameScene

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsGameSceneActive(scene)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `RegisterGameLevel`

**Signature:** `function RegisterGameLevel(name: string, scene: GameScene): GameLevel`

**Purpose:** `RegisterGameLevel` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** name: string, scene: GameScene

**Return:** `GameLevel`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
RegisterGameLevel(name, scene)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `LoadGameLevel`

**Signature:** `procedure LoadGameLevel(level: GameLevel)`

**Purpose:** `LoadGameLevel` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** level: GameLevel

**Return:** none (procedure).

**Example call form:**

``algo
LoadGameLevel(level)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CompleteGameLevel`

**Signature:** `procedure CompleteGameLevel(level: GameLevel)`

**Purpose:** `CompleteGameLevel` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** level: GameLevel

**Return:** none (procedure).

**Example call form:**

``algo
CompleteGameLevel(level)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsGameLevelComplete`

**Signature:** `function IsGameLevelComplete(level: GameLevel): boolean`

**Purpose:** `IsGameLevelComplete` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** level: GameLevel

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsGameLevelComplete(level)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `NextGameLevel`

**Signature:** `function NextGameLevel(): boolean`

**Purpose:** `NextGameLevel` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
NextGameLevel()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PreviousGameLevel`

**Signature:** `function PreviousGameLevel(): boolean`

**Purpose:** `PreviousGameLevel` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
PreviousGameLevel()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetCurrentGameLevel`

**Signature:** `function GetCurrentGameLevel(): GameLevel`

**Purpose:** `GetCurrentGameLevel` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `GameLevel`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetCurrentGameLevel()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateEntity`

**Signature:** `function CreateEntity(name: string, onUpdate: string, onDraw: string): Entity`

**Purpose:** `CreateEntity` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** name: string, onUpdate: string, onDraw: string

**Return:** `Entity`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateEntity(name, onUpdate, onDraw)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroyEntity`

**Signature:** `procedure DestroyEntity(entity: Entity)`

**Purpose:** `DestroyEntity` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity

**Return:** none (procedure).

**Example call form:**

``algo
DestroyEntity(entity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsEntityValid`

**Signature:** `function IsEntityValid(entity: Entity): boolean`

**Purpose:** `IsEntityValid` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsEntityValid(entity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetEntityName`

**Signature:** `function GetEntityName(entity: Entity): string`

**Purpose:** `GetEntityName` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity

**Return:** `string`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetEntityName(entity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetEntityTag`

**Signature:** `procedure SetEntityTag(entity: Entity, tag: string)`

**Purpose:** `SetEntityTag` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity, tag: string

**Return:** none (procedure).

**Example call form:**

``algo
SetEntityTag(entity, tag)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetEntityTag`

**Signature:** `function GetEntityTag(entity: Entity): string`

**Purpose:** `GetEntityTag` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity

**Return:** `string`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetEntityTag(entity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetEntityCount`

**Signature:** `function GetEntityCount(): int`

**Purpose:** `GetEntityCount` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetEntityCount()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetEntityAt`

**Signature:** `function GetEntityAt(index: int): Entity`

**Purpose:** `GetEntityAt` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** index: int

**Return:** `Entity`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetEntityAt(index)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetEntityParent`

**Signature:** `procedure SetEntityParent(entity: Entity, parent: Entity)`

**Purpose:** `SetEntityParent` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity, parent: Entity

**Return:** none (procedure).

**Example call form:**

``algo
SetEntityParent(entity, parent)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ClearEntityParent`

**Signature:** `procedure ClearEntityParent(entity: Entity)`

**Purpose:** `ClearEntityParent` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity

**Return:** none (procedure).

**Example call form:**

``algo
ClearEntityParent(entity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetEntityPosition`

**Signature:** `procedure SetEntityPosition(entity: Entity, position: Vector2)`

**Purpose:** `SetEntityPosition` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity, position: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetEntityPosition(entity, position)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetEntityRotation`

**Signature:** `procedure SetEntityRotation(entity: Entity, rotation: float)`

**Purpose:** `SetEntityRotation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity, rotation: float

**Return:** none (procedure).

**Example call form:**

``algo
SetEntityRotation(entity, rotation)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetEntityScale`

**Signature:** `procedure SetEntityScale(entity: Entity, scale: Vector2)`

**Purpose:** `SetEntityScale` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity, scale: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetEntityScale(entity, scale)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetEntityWorldPosition`

**Signature:** `function GetEntityWorldPosition(entity: Entity): Vector2`

**Purpose:** `GetEntityWorldPosition` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetEntityWorldPosition(entity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetEntityWorldRotation`

**Signature:** `function GetEntityWorldRotation(entity: Entity): float`

**Purpose:** `GetEntityWorldRotation` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetEntityWorldRotation(entity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetEntityWorldScale`

**Signature:** `function GetEntityWorldScale(entity: Entity): Vector2`

**Purpose:** `GetEntityWorldScale` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetEntityWorldScale(entity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `TrackSceneTexture`

**Signature:** `procedure TrackSceneTexture(scene: GameScene, texture: Texture, ownsLifetime: boolean)`

**Purpose:** `TrackSceneTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** scene: GameScene, texture: Texture, ownsLifetime: boolean

**Return:** none (procedure).

**Example call form:**

``algo
TrackSceneTexture(scene, texture, ownsLifetime)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `TrackEntityTexture`

**Signature:** `procedure TrackEntityTexture(entity: Entity, texture: Texture, ownsLifetime: boolean)`

**Purpose:** `TrackEntityTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** entity: Entity, texture: Texture, ownsLifetime: boolean

**Return:** none (procedure).

**Example call form:**

``algo
TrackEntityTexture(entity, texture, ownsLifetime)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `TrackGameStateTexture`

**Signature:** `procedure TrackGameStateTexture(state: GameState, texture: Texture, ownsLifetime: boolean)`

**Purpose:** `TrackGameStateTexture` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** state: GameState, texture: Texture, ownsLifetime: boolean

**Return:** none (procedure).

**Example call form:**

``algo
TrackGameStateTexture(state, texture, ownsLifetime)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PauseGame`

**Signature:** `procedure PauseGame()`

**Purpose:** `PauseGame` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
PauseGame()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ResumeGame`

**Signature:** `procedure ResumeGame()`

**Purpose:** `ResumeGame` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
ResumeGame()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsGamePaused`

**Signature:** `function IsGamePaused(): boolean`

**Purpose:** `IsGamePaused` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsGamePaused()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetGameTimeScale`

**Signature:** `procedure SetGameTimeScale(scale: float)`

**Purpose:** `SetGameTimeScale` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** scale: float

**Return:** none (procedure).

**Example call form:**

``algo
SetGameTimeScale(scale)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetGameTimeScale`

**Signature:** `function GetGameTimeScale(): float`

**Purpose:** `GetGameTimeScale` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetGameTimeScale()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetGameDeltaTime`

**Signature:** `function GetGameDeltaTime(): float`

**Purpose:** `GetGameDeltaTime` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetGameDeltaTime()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetGameTime`

**Signature:** `function GetGameTime(): float`

**Purpose:** `GetGameTime` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetGameTime()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetGameFixedTimeStep`

**Signature:** `procedure SetGameFixedTimeStep(step: float, maxUpdatesPerFrame: int)`

**Purpose:** `SetGameFixedTimeStep` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** step: float, maxUpdatesPerFrame: int

**Return:** none (procedure).

**Example call form:**

``algo
SetGameFixedTimeStep(step, maxUpdatesPerFrame)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetGameInterpolationAlpha`

**Signature:** `function GetGameInterpolationAlpha(): float`

**Purpose:** `GetGameInterpolationAlpha` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetGameInterpolationAlpha()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

