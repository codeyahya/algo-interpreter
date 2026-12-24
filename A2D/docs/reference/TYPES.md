# Types

Exact declarations: [`A2D.algoxh`](../../A2D.algoxh). All are Algo custom types, not Rust pointers.

| Type | Purpose |
|---|---|
| `Vector2`, `Rectangle`, `Color` | Geometry/value data |
| `Window`, `Camera2D` | Host configuration and camera value |
| `Image`, `Texture`, `RenderTexture`, `Shader`, `PostProcessingEffect` | Graphics resources |
| `PointLight`, `Occluder`, `Font` | Lighting and text resources |
| `Sound`, `Music`, `SoundPlayback`, `MusicPlayback` | Audio assets and voices |
| `PhysicsWorld`, `PhysicsBody`, `Collider` | Physics resources |
| `SpriteAnimation`, `ParticleSystem` | Effects |
| `GameState`, `GameScene`, `GameLevel`, `Entity` | Optional game runtime |
| `Tilemap` | Tilemap resource |

Use the declared type for each API argument. Resource handles have subsystem-specific explicit lifetimes; see [resources](../RESOURCES.md).
