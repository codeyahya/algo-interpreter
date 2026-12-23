//! Native 2D primitives for Algo. Framework registration is explicit; importing a
//! declaration file never loads this crate or executes native code.
pub mod application;
pub mod audio;
pub mod camera;
pub mod color;
pub mod fonts;
pub mod geometry;
pub mod images;
pub mod input;
pub mod math;
pub mod physics;
pub mod physics_registration;
pub mod registration;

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
