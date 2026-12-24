//! Optional point-light state and snapshots consumed by the ordered renderer.
use crate::{
    Color,
    camera::Camera2D,
    images::{Filter, Table, TextureData, Wrap},
};
use std::f32::consts::TAU;
use std::sync::Arc;

pub const MAX_LIGHTS: usize = 8;
pub const MAX_SHADOW_SEGMENTS: usize = 32;
pub const MAX_OCCLUDERS: usize = 128;
const LIGHTING_KIND: u8 = 15;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointLight {
    pub position: [f32; 2],
    pub color: [f32; 4],
    pub intensity: f32,
    pub radius: f32,
    pub attenuation: f32,
    pub layer: u8,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Occluder {
    pub points: Vec<[f32; 2]>,
    pub texture_segments: Option<Vec<([f32; 2], [f32; 2])>>,
    pub position: [f32; 2],
    pub rotation: f32,
    pub enabled: bool,
    pub layer: u8,
    pub source_texture: Option<i64>,
    pub source_identity: Option<u64>,
    pub alpha_threshold: u8,
}

#[derive(Debug, Clone, PartialEq)]
enum Item {
    Light(PointLight),
    Occluder(Occluder),
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightSample {
    pub position_px: [f32; 2],
    pub radius_px: f32,
    pub intensity: f32,
    pub attenuation: f32,
    pub color: [f32; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightingSnapshot {
    pub ambient: [f32; 4],
    pub viewport: [f32; 2],
    pub lights: Vec<LightSample>,
    pub shadow_segments: Vec<([f32; 2], [f32; 2])>,
    pub layer: u8,
    pub camera_rotation: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NormalMapSnapshot {
    pub data: Arc<TextureData>,
    pub filter: Filter,
    pub wrap: Wrap,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextureLightingSnapshot {
    pub normal_map: Option<NormalMapSnapshot>,
    pub emission: [f32; 4],
    pub ambient_factor: f32,
    pub lighting_enabled: bool,
    pub normal_rotation: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingError {
    NotInitialized,
    InvalidHandle,
    InvalidValue,
    LimitReached,
    InvalidPolygon,
    InvalidTexture,
}

#[derive(Debug)]
pub struct LightingStore {
    initialized: bool,
    enabled: bool,
    ambient: [f32; 4],
    items: Table<Item>,
}

impl Default for LightingStore {
    fn default() -> Self {
        Self {
            initialized: false,
            enabled: false,
            ambient: Color::rgba(56, 56, 56, 255).linear(),
            items: Table::new(LIGHTING_KIND),
        }
    }
}

impl LightingStore {
    pub fn initialize(&mut self) {
        self.initialized = true;
        self.enabled = true;
    }
    pub fn close(&mut self) {
        for id in self.items.live_ids() {
            self.items.remove(id);
        }
        self.initialized = false;
        self.enabled = false;
    }
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
    pub fn is_enabled(&self) -> bool {
        self.initialized && self.enabled
    }
    pub fn set_enabled(&mut self, enabled: bool) -> Result<(), LightingError> {
        self.require_init()?;
        self.enabled = enabled;
        Ok(())
    }
    pub fn set_ambient(&mut self, color: [f32; 4]) -> Result<(), LightingError> {
        self.require_init()?;
        if !color
            .iter()
            .all(|v| v.is_finite() && (0. ..=1.).contains(v))
        {
            return Err(LightingError::InvalidValue);
        }
        self.ambient = color;
        Ok(())
    }
    pub fn ambient(&self) -> [f32; 4] {
        self.ambient
    }
    fn require_init(&self) -> Result<(), LightingError> {
        if self.initialized {
            Ok(())
        } else {
            Err(LightingError::NotInitialized)
        }
    }
    pub fn create_light(
        &mut self,
        position: [f32; 2],
        color: [f32; 4],
        intensity: f32,
        radius: f32,
    ) -> Result<i64, LightingError> {
        self.require_init()?;
        if !position
            .iter()
            .chain(color.iter())
            .chain([intensity, radius].iter())
            .all(|x| x.is_finite())
            || color.iter().any(|x| !(0. ..=1.).contains(x))
            || !(0. ..=16.).contains(&intensity)
            || !(0.01..=100_000.).contains(&radius)
        {
            return Err(LightingError::InvalidValue);
        }
        let count = self
            .items
            .live_ids()
            .into_iter()
            .filter(|id| matches!(self.items.get(*id), Some(Item::Light(_))))
            .count();
        if count >= MAX_LIGHTS {
            return Err(LightingError::LimitReached);
        }
        Ok(self.items.insert(Item::Light(PointLight {
            position,
            color,
            intensity,
            radius,
            attenuation: 1.,
            layer: 0,
            enabled: true,
        })))
    }
    pub fn create_occluder(
        &mut self,
        points: Vec<[f32; 2]>,
        position: [f32; 2],
    ) -> Result<i64, LightingError> {
        self.require_init()?;
        validate_polygon(&points)?;
        let count = self
            .items
            .live_ids()
            .into_iter()
            .filter(|id| matches!(self.items.get(*id), Some(Item::Occluder(_))))
            .count();
        if count >= MAX_OCCLUDERS {
            return Err(LightingError::LimitReached);
        }
        if !position.iter().all(|v| v.is_finite()) {
            return Err(LightingError::InvalidValue);
        }
        Ok(self.items.insert(Item::Occluder(Occluder {
            points,
            texture_segments: None,
            position,
            rotation: 0.,
            enabled: true,
            layer: 0,
            source_texture: None,
            source_identity: None,
            alpha_threshold: 1,
        })))
    }
    pub fn create_rect_occluder(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> Result<i64, LightingError> {
        if ![x, y, width, height].iter().all(|v| v.is_finite()) || width <= 0. || height <= 0. {
            return Err(LightingError::InvalidValue);
        }
        let points = vec![[0., 0.], [width, 0.], [width, height], [0., height]];
        let id = self.create_occluder(points, [x, y])?;
        Ok(id)
    }
    pub fn create_circle_occluder(
        &mut self,
        x: f32,
        y: f32,
        radius: f32,
    ) -> Result<i64, LightingError> {
        if ![x, y, radius].iter().all(|v| v.is_finite()) || radius <= 0. {
            return Err(LightingError::InvalidValue);
        }
        let points = (0..32)
            .map(|i| {
                let a = TAU * i as f32 / 32.;
                [radius * a.cos(), radius * a.sin()]
            })
            .collect();
        self.create_occluder(points, [x, y])
    }
    pub fn destroy(&mut self, id: i64, light: bool) -> Result<(), LightingError> {
        let matches = match self.items.get(id) {
            Some(Item::Light(_)) => light,
            Some(Item::Occluder(_)) => !light,
            None => false,
        };
        if !matches {
            return Err(LightingError::InvalidHandle);
        }
        self.items.remove(id).ok_or(LightingError::InvalidHandle)?;
        Ok(())
    }
    fn light_mut(&mut self, id: i64) -> Result<&mut PointLight, LightingError> {
        match self.items.get_mut(id) {
            Some(Item::Light(v)) => Ok(v),
            _ => Err(LightingError::InvalidHandle),
        }
    }
    fn occluder_mut(&mut self, id: i64) -> Result<&mut Occluder, LightingError> {
        match self.items.get_mut(id) {
            Some(Item::Occluder(v)) => Ok(v),
            _ => Err(LightingError::InvalidHandle),
        }
    }
    pub fn set_light_position(&mut self, id: i64, p: [f32; 2]) -> Result<(), LightingError> {
        if !p.iter().all(|v| v.is_finite()) {
            return Err(LightingError::InvalidValue);
        }
        self.light_mut(id)?.position = p;
        Ok(())
    }
    pub fn set_light_color(&mut self, id: i64, c: [f32; 4]) -> Result<(), LightingError> {
        if !c.iter().all(|v| v.is_finite() && (0. ..=1.).contains(v)) {
            return Err(LightingError::InvalidValue);
        }
        self.light_mut(id)?.color = c;
        Ok(())
    }
    pub fn set_light_intensity(&mut self, id: i64, v: f32) -> Result<(), LightingError> {
        if !v.is_finite() || !(0. ..=16.).contains(&v) {
            return Err(LightingError::InvalidValue);
        }
        self.light_mut(id)?.intensity = v;
        Ok(())
    }
    pub fn set_light_radius(&mut self, id: i64, v: f32) -> Result<(), LightingError> {
        if !v.is_finite() || !(0.01..=100_000.).contains(&v) {
            return Err(LightingError::InvalidValue);
        }
        self.light_mut(id)?.radius = v;
        Ok(())
    }
    pub fn set_light_attenuation(&mut self, id: i64, v: f32) -> Result<(), LightingError> {
        if !v.is_finite() || !(0. ..=100.).contains(&v) {
            return Err(LightingError::InvalidValue);
        }
        self.light_mut(id)?.attenuation = v;
        Ok(())
    }
    pub fn set_light_enabled(&mut self, id: i64, v: bool) -> Result<(), LightingError> {
        self.light_mut(id)?.enabled = v;
        Ok(())
    }
    pub fn set_light_layer(&mut self, id: i64, v: u8) -> Result<(), LightingError> {
        if v >= 16 {
            return Err(LightingError::InvalidValue);
        }
        self.light_mut(id)?.layer = v;
        Ok(())
    }
    pub fn light_enabled(&self, id: i64) -> Result<bool, LightingError> {
        match self.items.get(id) {
            Some(Item::Light(v)) => Ok(v.enabled),
            _ => Err(LightingError::InvalidHandle),
        }
    }
    pub fn set_occluder_position(&mut self, id: i64, p: [f32; 2]) -> Result<(), LightingError> {
        if !p.iter().all(|v| v.is_finite()) {
            return Err(LightingError::InvalidValue);
        }
        self.occluder_mut(id)?.position = p;
        Ok(())
    }
    pub fn set_occluder_rotation(&mut self, id: i64, r: f32) -> Result<(), LightingError> {
        if !r.is_finite() {
            return Err(LightingError::InvalidValue);
        }
        self.occluder_mut(id)?.rotation = r;
        Ok(())
    }
    pub fn set_occluder_enabled(&mut self, id: i64, v: bool) -> Result<(), LightingError> {
        let o = self.occluder_mut(id)?;
        if v && o.source_texture.is_some() && o.source_identity.is_none() {
            return Err(LightingError::InvalidTexture);
        }
        o.enabled = v;
        Ok(())
    }
    pub fn set_occluder_layer(&mut self, id: i64, v: u8) -> Result<(), LightingError> {
        if v >= 16 {
            return Err(LightingError::InvalidValue);
        }
        self.occluder_mut(id)?.layer = v;
        Ok(())
    }
    pub fn set_occluder_threshold(&mut self, id: i64, v: u8) -> Result<(), LightingError> {
        let o = self.occluder_mut(id)?;
        if o.source_texture.is_none() {
            return Err(LightingError::InvalidHandle);
        }
        o.alpha_threshold = v;
        Ok(())
    }
    pub fn texture_source(&self, id: i64) -> Result<(i64, u8), LightingError> {
        match self.items.get(id) {
            Some(Item::Occluder(o)) => {
                if o.source_identity.is_none() {
                    Err(LightingError::InvalidTexture)
                } else {
                    o.source_texture
                        .map(|t| (t, o.alpha_threshold))
                        .ok_or(LightingError::InvalidHandle)
                }
            }
            _ => Err(LightingError::InvalidHandle),
        }
    }
    pub fn texture_source_ids(&self, texture_id: i64) -> Vec<(i64, u8)> {
        self.items
            .live_ids()
            .into_iter()
            .filter_map(|id| match self.items.get(id) {
                Some(Item::Occluder(o)) if o.source_texture == Some(texture_id) => {
                    Some((id, o.alpha_threshold))
                }
                _ => None,
            })
            .collect()
    }
    pub fn occluder_enabled(&self, id: i64) -> Result<bool, LightingError> {
        match self.items.get(id) {
            Some(Item::Occluder(v)) => Ok(v.enabled),
            _ => Err(LightingError::InvalidHandle),
        }
    }
    pub fn attach_texture_occluder(
        &mut self,
        id: i64,
        texture_id: i64,
        identity: u64,
        segments: Vec<([f32; 2], [f32; 2])>,
        threshold: u8,
    ) -> Result<(), LightingError> {
        if segments.is_empty() {
            return Err(LightingError::InvalidTexture);
        }
        let o = self.occluder_mut(id)?;
        o.points.clear();
        o.texture_segments = Some(segments);
        o.source_texture = Some(texture_id);
        o.source_identity = Some(identity);
        o.alpha_threshold = threshold;
        Ok(())
    }
    pub fn refresh_texture_occluders(
        &mut self,
        texture_id: i64,
        identity: u64,
        segments: &[([f32; 2], [f32; 2])],
    ) {
        let ids = self.items.live_ids();
        for id in ids {
            if let Some(Item::Occluder(o)) = self.items.get_mut(id) {
                if o.source_texture == Some(texture_id) {
                    o.source_identity = Some(identity);
                    o.texture_segments = Some(segments.to_vec());
                    o.enabled = !segments.is_empty();
                }
            }
        }
    }
    pub fn refresh_texture_occluder(
        &mut self,
        id: i64,
        texture_id: i64,
        identity: u64,
        segments: &[([f32; 2], [f32; 2])],
    ) -> Result<(), LightingError> {
        let o = self.occluder_mut(id)?;
        if o.source_texture != Some(texture_id) {
            return Err(LightingError::InvalidTexture);
        }
        o.source_identity = Some(identity);
        o.texture_segments = Some(segments.to_vec());
        o.enabled = !segments.is_empty();
        Ok(())
    }
    pub fn invalidate_texture_occluders(&mut self, texture_id: i64) {
        let ids = self.items.live_ids();
        for id in ids {
            if let Some(Item::Occluder(o)) = self.items.get_mut(id) {
                if o.source_texture == Some(texture_id) {
                    o.enabled = false;
                    o.source_identity = None;
                }
            }
        }
    }
    pub fn snapshot(
        &self,
        camera: Option<Camera2D>,
        viewport: [f32; 2],
        layer: u8,
    ) -> Option<LightingSnapshot> {
        if !self.is_enabled() {
            return None;
        }
        let mut lights = Vec::new();
        for id in self.items.live_ids() {
            if let Some(Item::Light(l)) = self.items.get(id) {
                if l.enabled && l.layer == layer {
                    let p = camera
                        .and_then(|c| c.world_to_screen(l.position))
                        .unwrap_or(l.position);
                    let zoom = camera.map_or(1., |c| c.zoom);
                    lights.push(LightSample {
                        position_px: p,
                        radius_px: l.radius * zoom,
                        intensity: l.intensity,
                        attenuation: l.attenuation,
                        color: l.color,
                    });
                }
            }
        }
        let mut shadow_segments = Vec::new();
        for id in self.items.live_ids() {
            if let Some(Item::Occluder(o)) = self.items.get(id) {
                if !o.enabled || o.layer != layer {
                    continue;
                }
                let angle = o.rotation.to_radians();
                let (s, c) = angle.sin_cos();
                let transform = |p: [f32; 2]| {
                    let world = [
                        o.position[0] + p[0] * c - p[1] * s,
                        o.position[1] + p[0] * s + p[1] * c,
                    ];
                    camera
                        .and_then(|cam| cam.world_to_screen(world))
                        .unwrap_or(world)
                };
                if let Some(segments) = &o.texture_segments {
                    for (a, b) in segments {
                        if shadow_segments.len() >= MAX_SHADOW_SEGMENTS {
                            break;
                        }
                        shadow_segments.push((transform(*a), transform(*b)));
                    }
                } else {
                    let transformed: Vec<_> = o.points.iter().map(|p| transform(*p)).collect();
                    for i in 0..transformed.len() {
                        if shadow_segments.len() >= MAX_SHADOW_SEGMENTS {
                            break;
                        }
                        shadow_segments
                            .push((transformed[i], transformed[(i + 1) % transformed.len()]));
                    }
                }
            }
        }
        Some(LightingSnapshot {
            ambient: self.ambient,
            viewport,
            lights,
            shadow_segments,
            layer,
            camera_rotation: camera.map_or(0.0, |c| c.rotation.to_radians()),
        })
    }
    pub fn is_valid_light(&self, id: i64) -> bool {
        matches!(self.items.get(id), Some(Item::Light(_)))
    }
    pub fn is_valid_occluder(&self, id: i64) -> bool {
        matches!(self.items.get(id), Some(Item::Occluder(_)))
    }
}

pub fn validate_polygon(points: &[[f32; 2]]) -> Result<(), LightingError> {
    if points.len() < 3 || points.len() > 256 || points.iter().flatten().any(|v| !v.is_finite()) {
        return Err(LightingError::InvalidPolygon);
    }
    let mut area = 0.;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        area += a[0] * b[1] - b[0] * a[1];
    }
    if area.abs() < 1e-4 {
        return Err(LightingError::InvalidPolygon);
    }
    // Reject self intersections so shadow edges have a defined contour.
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        for j in i + 1..points.len() {
            if j == i || j == (i + 1) % points.len() || i == (j + 1) % points.len() {
                continue;
            }
            let c = points[j];
            let d = points[(j + 1) % points.len()];
            if segments_cross(a, b, c, d) {
                return Err(LightingError::InvalidPolygon);
            }
        }
    }
    Ok(())
}
fn segments_cross(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let cross = |u: [f32; 2], v: [f32; 2], w: [f32; 2]| {
        (v[0] - u[0]) * (w[1] - u[1]) - (v[1] - u[1]) * (w[0] - u[0])
    };
    let ab_c = cross(a, b, c);
    let ab_d = cross(a, b, d);
    let cd_a = cross(c, d, a);
    let cd_b = cross(c, d, b);
    ab_c * ab_d < -1e-5 && cd_a * cd_b < -1e-5
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handles_validation_limits_and_layered_snapshots() {
        let mut l = LightingStore::default();
        assert_eq!(
            l.create_light([0., 0.], [1.; 4], 1., 10.),
            Err(LightingError::NotInitialized)
        );
        l.initialize();
        let light = l
            .create_light([10., 20.], [1., 0., 0., 1.], 2., 50.)
            .unwrap();
        for _ in 1..MAX_LIGHTS {
            l.create_light([0., 0.], [1.; 4], 1., 20.).unwrap();
        }
        assert_eq!(
            l.create_light([0., 0.], [1.; 4], 1., 20.),
            Err(LightingError::LimitReached)
        );
        l.set_light_layer(light, 2).unwrap();
        let cam = Camera2D::new([0., 0.], [100., 80.], 0., 2.).unwrap();
        let snap = l.snapshot(Some(cam), [800., 600.], 2).unwrap();
        assert_eq!(snap.lights[0].position_px, [120., 120.]);
        assert_eq!(snap.lights[0].radius_px, 100.);
        assert!(l.snapshot(None, [800., 600.], 1).unwrap().lights.is_empty());
        assert_eq!(
            l.set_light_intensity(light, f32::NAN),
            Err(LightingError::InvalidValue)
        );
        l.close();
        l.initialize();
        let replacement = l.create_light([1., 1.], [1.; 4], 1., 10.).unwrap();
        assert_ne!(replacement, light);
        assert!(!l.is_valid_light(light));
    }
    #[test]
    fn geometric_occluders_reject_bad_polygons_and_stale_handles() {
        let mut l = LightingStore::default();
        l.initialize();
        let id = l.create_rect_occluder(5., 6., 20., 10.).unwrap();
        l.set_occluder_rotation(id, 45.).unwrap();
        assert_eq!(
            l.create_occluder(vec![[0., 0.], [2., 2.], [0., 2.], [2., 0.]], [0., 0.]),
            Err(LightingError::InvalidPolygon)
        );
        l.destroy(id, false).unwrap();
        assert!(!l.is_valid_occluder(id));
    }
    #[test]
    fn texture_occluder_generation_tracks_replacement_and_source_unload() {
        let mut l = LightingStore::default();
        l.initialize();
        let id = l
            .create_occluder(vec![[0., 0.], [2., 0.], [0., 2.]], [4., 5.])
            .unwrap();
        let edges = vec![
            ([0., 0.], [2., 0.]),
            ([2., 0.], [2., 2.]),
            ([2., 2.], [0., 2.]),
            ([0., 2.], [0., 0.]),
        ];
        l.attach_texture_occluder(id, 22, 100, edges.clone(), 10)
            .unwrap();
        l.refresh_texture_occluder(id, 22, 101, &edges).unwrap();
        assert_eq!(l.texture_source(id).unwrap(), (22, 10));
        l.invalidate_texture_occluders(22);
        assert_eq!(l.texture_source(id), Err(LightingError::InvalidTexture));
        assert_eq!(
            l.set_occluder_enabled(id, true),
            Err(LightingError::InvalidTexture)
        );
    }
}
