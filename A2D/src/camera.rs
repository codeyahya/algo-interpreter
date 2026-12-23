//! Camera2D values and the shared world/screen transform math.
/// A value camera: positive rotation rotates the camera clockwise, so the world
/// appears counter-clockwise. Coordinates use top-left origin and +Y downward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2D {
    pub target: [f32; 2],
    pub offset: [f32; 2],
    pub rotation: f32,
    pub zoom: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraError {
    NonFinite,
    InvalidZoom,
}

impl Camera2D {
    pub fn new(
        target: [f32; 2],
        offset: [f32; 2],
        rotation: f32,
        zoom: f32,
    ) -> Result<Self, CameraError> {
        if !target
            .into_iter()
            .chain(offset)
            .chain([rotation, zoom])
            .all(f32::is_finite)
        {
            return Err(CameraError::NonFinite);
        }
        if zoom <= 0. {
            return Err(CameraError::InvalidZoom);
        }
        Ok(Self {
            target,
            offset,
            rotation: normalize_degrees(rotation),
            zoom,
        })
    }
    /// Map a world point to logical screen coordinates.
    pub fn world_to_screen(self, world: [f32; 2]) -> Option<[f32; 2]> {
        if !world.into_iter().all(f32::is_finite) {
            return None;
        }
        let (dx, dy) = (world[0] - self.target[0], world[1] - self.target[1]);
        let angle = self.rotation.to_radians();
        let c = angle.cos();
        let s = angle.sin();
        let result = [
            self.offset[0] + self.zoom * (dx * c + dy * s),
            self.offset[1] + self.zoom * (-dx * s + dy * c),
        ];
        result.into_iter().all(f32::is_finite).then_some(result)
    }
    /// Map a logical screen point back to world coordinates (the exact inverse).
    pub fn screen_to_world(self, screen: [f32; 2]) -> Option<[f32; 2]> {
        if !screen.into_iter().all(f32::is_finite) {
            return None;
        }
        let (x, y) = (
            (screen[0] - self.offset[0]) / self.zoom,
            (screen[1] - self.offset[1]) / self.zoom,
        );
        let angle = self.rotation.to_radians();
        let c = angle.cos();
        let s = angle.sin();
        let result = [
            self.target[0] + x * c - y * s,
            self.target[1] + x * s + y * c,
        ];
        result.into_iter().all(f32::is_finite).then_some(result)
    }
    pub fn with_target(mut self, target: [f32; 2]) -> Result<Self, CameraError> {
        self.target = target;
        Self::new(self.target, self.offset, self.rotation, self.zoom)
    }
    pub fn with_offset(mut self, offset: [f32; 2]) -> Result<Self, CameraError> {
        self.offset = offset;
        Self::new(self.target, self.offset, self.rotation, self.zoom)
    }
    pub fn with_rotation(mut self, rotation: f32) -> Result<Self, CameraError> {
        self.rotation = rotation;
        Self::new(self.target, self.offset, self.rotation, self.zoom)
    }
    pub fn with_zoom(mut self, zoom: f32) -> Result<Self, CameraError> {
        self.zoom = zoom;
        Self::new(self.target, self.offset, self.rotation, self.zoom)
    }
}
pub fn normalize_degrees(degrees: f32) -> f32 {
    let value = degrees.rem_euclid(360.);
    if value > 180. { value - 360. } else { value }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}")
    }
    #[test]
    fn identity_and_translation() {
        let c = Camera2D::new([0., 0.], [0., 0.], 0., 1.).unwrap();
        assert_eq!(c.world_to_screen([3., 4.]), Some([3., 4.]));
        let c = Camera2D::new([5., 7.], [100., 80.], 0., 1.).unwrap();
        assert_eq!(c.world_to_screen([5., 7.]), Some([100., 80.]));
        assert_eq!(c.world_to_screen([6., 9.]), Some([101., 82.]));
    }
    #[test]
    fn zoom_and_clockwise_camera_rotation() {
        let z = Camera2D::new([0., 0.], [0., 0.], 0., 2.).unwrap();
        assert_eq!(z.world_to_screen([3., 4.]), Some([6., 8.]));
        let r = Camera2D::new([0., 0.], [0., 0.], 90., 1.).unwrap();
        let p = r.world_to_screen([2., 0.]).unwrap();
        close(p[0], 0.);
        close(p[1], -2.);
    }
    #[test]
    fn combined_transform_round_trips_in_both_directions() {
        let c = Camera2D::new([18., -4.], [320., 240.], 37., 1.75).unwrap();
        for p in [[0., 0.], [50., -20.], [-350., 90.]] {
            let screen = c.world_to_screen(p).unwrap();
            let back = c.screen_to_world(screen).unwrap();
            close(p[0], back[0]);
            close(p[1], back[1]);
            let world = c.screen_to_world(p).unwrap();
            let back = c.world_to_screen(world).unwrap();
            close(p[0], back[0]);
            close(p[1], back[1]);
        }
    }
    #[test]
    fn camera_validation_and_rotation_normalization_are_stable() {
        assert_eq!(
            Camera2D::new([0., 0.], [0., 0.], 0., 0.),
            Err(CameraError::InvalidZoom)
        );
        assert_eq!(
            Camera2D::new([f32::NAN, 0.], [0., 0.], 0., 1.),
            Err(CameraError::NonFinite)
        );
        assert_eq!(
            Camera2D::new([0., 0.], [0., 0.], f32::INFINITY, 1.),
            Err(CameraError::NonFinite)
        );
        assert_eq!(
            Camera2D::new([0., 0.], [0., 0.], 450., 1.)
                .unwrap()
                .rotation,
            90.
        );
        assert!(
            Camera2D::new([0., 0.], [0., 0.], 0., 1.)
                .unwrap()
                .world_to_screen([f32::INFINITY, 0.])
                .is_none()
        );
    }
}
