//! Native 2D primitives for Algo. Framework registration is explicit; importing a
//! declaration file never loads this crate or executes native code.
pub mod animation;
pub mod animation_registration;
pub mod application;
pub mod audio;
pub mod camera;
pub mod color;
pub mod fonts;
pub mod game;
pub mod game_registration;
pub mod geometry;
pub mod images;
pub mod input;
pub mod lighting;
pub mod lighting_registration;
pub mod math;
pub mod occluders;
pub mod particles;
pub mod particles_registration;
pub mod physics;
pub mod physics_registration;
pub mod post_processing;
pub mod post_processing_registration;
pub mod registration;
pub mod shader_registration;
pub mod shaders;
pub mod tilemap;
pub mod tilemap_registration;

pub use algo::interpreter::NativeRegistry;
pub use camera::Camera2D;
pub use color::Color;
pub use registration::register;
pub use registration::register_with_scene;

#[derive(Debug, thiserror::Error)]
pub enum A2DError {
    #[error("invalid color component {0}; expected a finite value from 0 through 255")]
    InvalidColor(f64),
    #[error("invalid geometry: {0}")]
    InvalidGeometry(&'static str),
    #[error("native registration failed: {0}")]
    Registration(String),
}
