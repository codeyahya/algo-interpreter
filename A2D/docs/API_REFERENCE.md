# API reference

The public Algo-facing API is the declaration set in [`../A2D.algoxh`](../A2D.algoxh). It contains 27 declared custom handle/value types, constants and 374 function/procedure declarations. Signatures are grouped in [function index](reference/FUNCTIONS.md), [types](reference/TYPES.md), and [constants](reference/CONSTANTS.md); [modules](reference/MODULES.md) maps declarations to Rust implementation and [generated subsystem inventories](reference/generated/application-lifecycle.md) expose per-function signatures and call forms. Use the declaration file as the exact source for parameter names, types, argument order and return types. Do not infer overloads.

## Subsystem inventories

Each linked inventory lists the declarations assigned to that area, with exact signature, parameter names/types and a focused call form. The inventories are generated from the declaration file. Their generic fields are not full semantic explanations; use the topic guides and Rust source for verified behavior. A per-function semantic coverage audit is recorded below.

- [Application/lifecycle](reference/generated/application-lifecycle.md) · [input](reference/generated/input.md) · [camera/math](reference/generated/camera-math.md) · [colors](reference/generated/colors.md) · [graphics](reference/generated/graphics.md)
- [images/textures](reference/generated/images-textures.md) · [shaders/post-processing](reference/generated/shaders-post-processing.md) · [lighting/occlusion](reference/generated/lighting-occlusion.md) · [fonts/text](reference/generated/fonts-text.md) · [audio](reference/generated/audio.md)
- [physics](reference/generated/physics.md) · [animation/particles](reference/generated/animation-particles.md) · [game runtime](reference/generated/game-runtime.md) · [tilemaps](reference/generated/tilemaps.md)

## Coverage audit

Counts below are derived from the 374 callable declarations in `A2D.algoxh`. Signature inventory coverage means a declaration has an exact-signature listing and call form. **Fully documented** requires implementation-verified behavior, parameter semantics and constraints, return/failure behavior, and usable teaching material; the generated inventories do not satisfy that bar on their own.

| Subsystem | Public API functions | Signature inventory | Fully documented | Coverage |
|---|---:|---:|---:|---:|
| Application/lifecycle | 2 | 2 | 0 | 0% |
| Input | 18 | 18 | 0 | 0% |
| Camera/math | 19 | 19 | 0 | 0% |
| Colors | 7 | 7 | 0 | 0% |
| Graphics | 25 | 25 | 0 | 0% |
| Images/textures | 40 | 40 | 0 | 0% |
| Shaders/post-processing | 21 | 21 | 0 | 0% |
| Lighting/occlusion | 29 | 29 | 0 | 0% |
| Fonts/text | 12 | 12 | 0 | 0% |
| Audio | 28 | 28 | 0 | 0% |
| Physics | 55 | 55 | 0 | 0% |
| Animation/particles | 37 | 37 | 0 | 0% |
| Game runtime | 55 | 55 | 0 | 0% |
| Tilemaps | 26 | 26 | 0 | 0% |
| **Total** | **374** | **374** | **0** | **0%** |

Category totals were counted from the declarations using the same name-prefix grouping as the generated inventories. The 374 signatures are inventoried, but per-function behavior and runnable examples have not been audited, so none meet the requested full-documentation standard yet.

## Coverage and status

Core window, graphics, camera, input, image/texture, font/text, audio, Rapier physics, animation, particles, render textures, shaders, post-processing, lighting, M11 game runtime, and M12 tilemaps have Rust modules and registration paths. This is a broad implemented surface, not proof that each API is equally mature. Limitations include no physics joints, axis-aligned-only physics debug overlay, one active render target scope, no explicit text alignment/direction API, and rejected Tiled formats documented in `TILEMAP_REFERENCE.md`. The public declarations are cross-referenced with source modules in the module index; any declaration whose registration is absent must be considered unavailable until repaired. Roadmap-only items are not public APIs.

## Resource and errors

Read [resource ownership](RESOURCES.md) before keeping handles across callbacks or unloading. Invalid arguments and resources commonly produce runtime diagnostics; subsystem-specific sentinels and constraints are noted in topic docs. Exact limits and behavior should be checked in the corresponding implementation.
