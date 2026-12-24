# Physics and collision

Physics uses Rapier2D and is explicitly created with `CreatePhysicsWorld(pixelsPerUnit)`. Positions, collider dimensions, velocity, gravity and ray distances use logical pixels and seconds; positive Y points down and angles are clockwise degrees. Force, impulse, torque, mass and density use SI units. Worlds advance after `Update` and before `Draw` using a 1/60 second fixed step, at most eight steps/frame by default; step and substep settings are configurable.

Bodies may have circle, box, capsule or convex-hull polygon colliders. Sensors report overlaps without physical response. Collision start/end lists are frame snapshots. Raycast reports nearest hit through accessors. Debug drawing outlines collider axis-aligned bounds, not exact shapes. No joints are exposed. Destroying world/body/collider invalidates its generational handle. Examples: `PhysicsBasics.algo`, `PlatformerPhysics.algo`, `CollisionEvents.algo`, `PhysicsQueries.algo`.
