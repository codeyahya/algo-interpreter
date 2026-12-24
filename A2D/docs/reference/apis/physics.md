# physics API inventory

55 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `CreatePhysicsWorld`

**Signature:** `function CreatePhysicsWorld(pixelsPerUnit: float): PhysicsWorld`

**Purpose:** `CreatePhysicsWorld` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** pixelsPerUnit: float

**Return:** `PhysicsWorld`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreatePhysicsWorld(pixelsPerUnit)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroyPhysicsWorld`

**Signature:** `procedure DestroyPhysicsWorld(world: PhysicsWorld)`

**Purpose:** `DestroyPhysicsWorld` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld

**Return:** none (procedure).

**Example call form:**

``algo
DestroyPhysicsWorld(world)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetPhysicsGravity`

**Signature:** `procedure SetPhysicsGravity(world: PhysicsWorld, gravity: Vector2)`

**Purpose:** `SetPhysicsGravity` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, gravity: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetPhysicsGravity(world, gravity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetPhysicsGravity`

**Signature:** `function GetPhysicsGravity(world: PhysicsWorld): Vector2`

**Purpose:** `GetPhysicsGravity` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetPhysicsGravity(world)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetPhysicsTimeStep`

**Signature:** `procedure SetPhysicsTimeStep(world: PhysicsWorld, seconds: float)`

**Purpose:** `SetPhysicsTimeStep` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, seconds: float

**Return:** none (procedure).

**Example call form:**

``algo
SetPhysicsTimeStep(world, seconds)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetPhysicsSubsteps`

**Signature:** `procedure SetPhysicsSubsteps(world: PhysicsWorld, count: int)`

**Purpose:** `SetPhysicsSubsteps` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, count: int

**Return:** none (procedure).

**Example call form:**

``algo
SetPhysicsSubsteps(world, count)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetPhysicsEnabled`

**Signature:** `procedure SetPhysicsEnabled(world: PhysicsWorld, enabled: boolean)`

**Purpose:** `SetPhysicsEnabled` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetPhysicsEnabled(world, enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsPhysicsEnabled`

**Signature:** `function IsPhysicsEnabled(world: PhysicsWorld): boolean`

**Purpose:** `IsPhysicsEnabled` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsPhysicsEnabled(world)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateBody`

**Signature:** `function CreateBody(world: PhysicsWorld, bodyType: int, position: Vector2): PhysicsBody`

**Purpose:** `CreateBody` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, bodyType: int, position: Vector2

**Return:** `PhysicsBody`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateBody(world, bodyType, position)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroyBody`

**Signature:** `procedure DestroyBody(body: PhysicsBody)`

**Purpose:** `DestroyBody` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody

**Return:** none (procedure).

**Example call form:**

``algo
DestroyBody(body)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetBodyPosition`

**Signature:** `procedure SetBodyPosition(body: PhysicsBody, position: Vector2)`

**Purpose:** `SetBodyPosition` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, position: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetBodyPosition(body, position)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetBodyPosition`

**Signature:** `function GetBodyPosition(body: PhysicsBody): Vector2`

**Purpose:** `GetBodyPosition` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetBodyPosition(body)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetBodyRotation`

**Signature:** `procedure SetBodyRotation(body: PhysicsBody, degrees: float)`

**Purpose:** `SetBodyRotation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, degrees: float

**Return:** none (procedure).

**Example call form:**

``algo
SetBodyRotation(body, degrees)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetBodyRotation`

**Signature:** `function GetBodyRotation(body: PhysicsBody): float`

**Purpose:** `GetBodyRotation` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetBodyRotation(body)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetBodyVelocity`

**Signature:** `procedure SetBodyVelocity(body: PhysicsBody, velocity: Vector2)`

**Purpose:** `SetBodyVelocity` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, velocity: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetBodyVelocity(body, velocity)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetBodyVelocity`

**Signature:** `function GetBodyVelocity(body: PhysicsBody): Vector2`

**Purpose:** `GetBodyVelocity` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetBodyVelocity(body)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetBodyAngularVelocity`

**Signature:** `procedure SetBodyAngularVelocity(body: PhysicsBody, degreesPerSecond: float)`

**Purpose:** `SetBodyAngularVelocity` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, degreesPerSecond: float

**Return:** none (procedure).

**Example call form:**

``algo
SetBodyAngularVelocity(body, degreesPerSecond)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetBodyAngularVelocity`

**Signature:** `function GetBodyAngularVelocity(body: PhysicsBody): float`

**Purpose:** `GetBodyAngularVelocity` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetBodyAngularVelocity(body)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ApplyForce`

**Signature:** `procedure ApplyForce(body: PhysicsBody, force: Vector2)`

**Purpose:** `ApplyForce` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, force: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
ApplyForce(body, force)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ApplyImpulse`

**Signature:** `procedure ApplyImpulse(body: PhysicsBody, impulse: Vector2)`

**Purpose:** `ApplyImpulse` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, impulse: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
ApplyImpulse(body, impulse)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ApplyTorque`

**Signature:** `procedure ApplyTorque(body: PhysicsBody, torque: float)`

**Purpose:** `ApplyTorque` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, torque: float

**Return:** none (procedure).

**Example call form:**

``algo
ApplyTorque(body, torque)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ApplyAngularImpulse`

**Signature:** `procedure ApplyAngularImpulse(body: PhysicsBody, impulse: float)`

**Purpose:** `ApplyAngularImpulse` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, impulse: float

**Return:** none (procedure).

**Example call form:**

``algo
ApplyAngularImpulse(body, impulse)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetBodyMass`

**Signature:** `procedure SetBodyMass(body: PhysicsBody, kilograms: float)`

**Purpose:** `SetBodyMass` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, kilograms: float

**Return:** none (procedure).

**Example call form:**

``algo
SetBodyMass(body, kilograms)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetBodyMass`

**Signature:** `function GetBodyMass(body: PhysicsBody): float`

**Purpose:** `GetBodyMass` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetBodyMass(body)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetBodyGravityScale`

**Signature:** `procedure SetBodyGravityScale(body: PhysicsBody, scale: float)`

**Purpose:** `SetBodyGravityScale` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, scale: float

**Return:** none (procedure).

**Example call form:**

``algo
SetBodyGravityScale(body, scale)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetBodyFixedRotation`

**Signature:** `procedure SetBodyFixedRotation(body: PhysicsBody, fixed: boolean)`

**Purpose:** `SetBodyFixedRotation` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, fixed: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetBodyFixedRotation(body, fixed)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetBodyEnabled`

**Signature:** `procedure SetBodyEnabled(body: PhysicsBody, enabled: boolean)`

**Purpose:** `SetBodyEnabled` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetBodyEnabled(body, enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsBodyEnabled`

**Signature:** `function IsBodyEnabled(body: PhysicsBody): boolean`

**Purpose:** `IsBodyEnabled` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsBodyEnabled(body)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateCircleCollider`

**Signature:** `function CreateCircleCollider(body: PhysicsBody, radius: float): Collider`

**Purpose:** `CreateCircleCollider` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, radius: float

**Return:** `Collider`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateCircleCollider(body, radius)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateBoxCollider`

**Signature:** `function CreateBoxCollider(body: PhysicsBody, width: float, height: float): Collider`

**Purpose:** `CreateBoxCollider` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, width: float, height: float

**Return:** `Collider`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateBoxCollider(body, width, height)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreateCapsuleCollider`

**Signature:** `function CreateCapsuleCollider(body: PhysicsBody, halfHeight: float, radius: float): Collider`

**Purpose:** `CreateCapsuleCollider` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, halfHeight: float, radius: float

**Return:** `Collider`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreateCapsuleCollider(body, halfHeight, radius)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CreatePolygonCollider`

**Signature:** `function CreatePolygonCollider(body: PhysicsBody, points: string): Collider`

**Purpose:** `CreatePolygonCollider` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** body: PhysicsBody, points: string

**Return:** `Collider`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
CreatePolygonCollider(body, points)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DestroyCollider`

**Signature:** `procedure DestroyCollider(collider: Collider)`

**Purpose:** `DestroyCollider` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** collider: Collider

**Return:** none (procedure).

**Example call form:**

``algo
DestroyCollider(collider)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetColliderSensor`

**Signature:** `procedure SetColliderSensor(collider: Collider, sensor: boolean)`

**Purpose:** `SetColliderSensor` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** collider: Collider, sensor: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetColliderSensor(collider, sensor)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsColliderSensor`

**Signature:** `function IsColliderSensor(collider: Collider): boolean`

**Purpose:** `IsColliderSensor` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** collider: Collider

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsColliderSensor(collider)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetColliderFriction`

**Signature:** `procedure SetColliderFriction(collider: Collider, friction: float)`

**Purpose:** `SetColliderFriction` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** collider: Collider, friction: float

**Return:** none (procedure).

**Example call form:**

``algo
SetColliderFriction(collider, friction)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetColliderRestitution`

**Signature:** `procedure SetColliderRestitution(collider: Collider, restitution: float)`

**Purpose:** `SetColliderRestitution` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** collider: Collider, restitution: float

**Return:** none (procedure).

**Example call form:**

``algo
SetColliderRestitution(collider, restitution)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetColliderDensity`

**Signature:** `procedure SetColliderDensity(collider: Collider, density: float)`

**Purpose:** `SetColliderDensity` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** collider: Collider, density: float

**Return:** none (procedure).

**Example call form:**

``algo
SetColliderDensity(collider, density)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetColliderOffset`

**Signature:** `procedure SetColliderOffset(collider: Collider, offset: Vector2)`

**Purpose:** `SetColliderOffset` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** collider: Collider, offset: Vector2

**Return:** none (procedure).

**Example call form:**

``algo
SetColliderOffset(collider, offset)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetColliderEnabled`

**Signature:** `procedure SetColliderEnabled(collider: Collider, enabled: boolean)`

**Purpose:** `SetColliderEnabled` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** collider: Collider, enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetColliderEnabled(collider, enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsColliding`

**Signature:** `function IsColliding(world: PhysicsWorld, bodyA: PhysicsBody, bodyB: PhysicsBody): boolean`

**Purpose:** `IsColliding` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, bodyA: PhysicsBody, bodyB: PhysicsBody

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsColliding(world, bodyA, bodyB)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetCollisionCount`

**Signature:** `function GetCollisionCount(world: PhysicsWorld, started: boolean): int`

**Purpose:** `GetCollisionCount` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, started: boolean

**Return:** `int`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetCollisionCount(world, started)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetCollisionBodyA`

**Signature:** `function GetCollisionBodyA(world: PhysicsWorld, started: boolean, index: int): PhysicsBody`

**Purpose:** `GetCollisionBodyA` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, started: boolean, index: int

**Return:** `PhysicsBody`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetCollisionBodyA(world, started, index)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetCollisionBodyB`

**Signature:** `function GetCollisionBodyB(world: PhysicsWorld, started: boolean, index: int): PhysicsBody`

**Purpose:** `GetCollisionBodyB` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, started: boolean, index: int

**Return:** `PhysicsBody`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetCollisionBodyB(world, started, index)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetCollisionPoint`

**Signature:** `function GetCollisionPoint(world: PhysicsWorld, started: boolean, index: int): Vector2`

**Purpose:** `GetCollisionPoint` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, started: boolean, index: int

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetCollisionPoint(world, started, index)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetCollisionNormal`

**Signature:** `function GetCollisionNormal(world: PhysicsWorld, started: boolean, index: int): Vector2`

**Purpose:** `GetCollisionNormal` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, started: boolean, index: int

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetCollisionNormal(world, started, index)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetCollisionImpulse`

**Signature:** `function GetCollisionImpulse(world: PhysicsWorld, started: boolean, index: int): float`

**Purpose:** `GetCollisionImpulse` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, started: boolean, index: int

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetCollisionImpulse(world, started, index)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `Raycast`

**Signature:** `function Raycast(world: PhysicsWorld, origin: Vector2, direction: Vector2, maxDistance: float): boolean`

**Purpose:** `Raycast` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld, origin: Vector2, direction: Vector2, maxDistance: float

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
Raycast(world, origin, direction, maxDistance)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRaycastBody`

**Signature:** `function GetRaycastBody(world: PhysicsWorld): PhysicsBody`

**Purpose:** `GetRaycastBody` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld

**Return:** `PhysicsBody`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRaycastBody(world)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRaycastCollider`

**Signature:** `function GetRaycastCollider(world: PhysicsWorld): Collider`

**Purpose:** `GetRaycastCollider` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld

**Return:** `Collider`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRaycastCollider(world)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRaycastPosition`

**Signature:** `function GetRaycastPosition(world: PhysicsWorld): Vector2`

**Purpose:** `GetRaycastPosition` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRaycastPosition(world)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRaycastNormal`

**Signature:** `function GetRaycastNormal(world: PhysicsWorld): Vector2`

**Purpose:** `GetRaycastNormal` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld

**Return:** `Vector2`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRaycastNormal(world)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetRaycastDistance`

**Signature:** `function GetRaycastDistance(world: PhysicsWorld): float`

**Purpose:** `GetRaycastDistance` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** world: PhysicsWorld

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetRaycastDistance(world)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetPhysicsDebugDraw`

**Signature:** `procedure SetPhysicsDebugDraw(enabled: boolean)`

**Purpose:** `SetPhysicsDebugDraw` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** enabled: boolean

**Return:** none (procedure).

**Example call form:**

``algo
SetPhysicsDebugDraw(enabled)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `DrawPhysicsDebug`

**Signature:** `procedure DrawPhysicsDebug()`

**Purpose:** `DrawPhysicsDebug` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
DrawPhysicsDebug()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

