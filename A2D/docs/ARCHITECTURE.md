# Architecture

Algo source imports `A2D.algoxh`, which declares custom handle types, constants, functions, and procedures. The runner registers corresponding typed Rust natives in the interpreter's `NativeRegistry`; declarations alone do not load native code. `src/lib.rs` exposes subsystem modules and registration entry points. `application.rs` owns the event/render host and shared scene; focused modules implement geometry, images, camera, audio, physics, lighting, post-processing, shaders, animation, particles, game runtime, and tilemaps.

```mermaid
flowchart LR
  Algo[Algo program] --> Decl[A2D.algoxh declarations]
  Runner[A2D runner] --> Registry[typed NativeRegistry]
  Registry --> Rust[Rust subsystem registrations]
  Rust --> Host[application/event loop]
  Host --> Input[window and input]
  Host --> Render[wgpu ordered render batches]
  Rust --> Resources[typed resource stores]
  Resources --> Render
```

Geometry is queued into ordered batches; state changes such as texture, render target, blend, scissor, shader, and lighting affect batch boundaries or snapshots. Camera transforms apply to emitted geometry; scissor remains screen-space. Input is updated from the same winit loop before `Update`. Physics has an explicit world and fixed-step accumulator; game runtime is optional. Resource handles are typed, generational integers wrapped as Algo values and validated on use. Image data is CPU-side; textures and render targets involve GPU state. Audio uses a worker-owned device manager.

Errors are generally returned as interpreter runtime diagnostics at the native boundary. Registration mismatches are surfaced when registering or validating callbacks. See [API reference](API_REFERENCE.md) and subsystem pages. Dependencies are listed in [`Cargo.toml`](../Cargo.toml); the implementation is the authority where this overview omits detail.
