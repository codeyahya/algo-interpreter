# Module and implementation map

| Public API area | Rust implementation / registration |
|---|---|
| Host, drawing, colors, images, camera, input | `application.rs`, `registration.rs`, `geometry.rs`, `color.rs`, `images.rs`, `camera.rs`, `input.rs` |
| Audio | `audio.rs` (registered from core registration) |
| Physics | `physics.rs`, `physics_registration.rs` |
| Animation | `animation.rs`, `animation_registration.rs` |
| Particles | `particles.rs`, `particles_registration.rs` |
| Shaders | `shaders.rs`, `shader_registration.rs` |
| Post-processing | `post_processing.rs`, `post_processing_registration.rs` |
| Lighting and occluders | `lighting.rs`, `lighting_registration.rs`, `occluders.rs` |
| Game runtime | `game.rs`, `game_registration.rs` |
| Tilemaps | `tilemap.rs`, `tilemap_registration.rs` |

The public declaration set is [`A2D.algoxh`](../../A2D.algoxh). Registration is composed in `src/lib.rs` and subsystem registration functions. Verify each name there before claiming a declaration works; a declaration by itself is not implementation.
