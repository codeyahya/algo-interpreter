//! Pooled, deterministic 2D particles rendered through A2D's ordered scene batches.
use crate::{
    Color,
    geometry::Vertex,
    images::{Table, TextureResource},
};

const PARTICLE_KIND: u8 = 11;
const MAX_PARTICLES: usize = 50_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleBlend {
    Alpha,
    Additive,
    Opaque,
}

#[derive(Debug, Clone, Copy)]
struct Particle {
    position: [f32; 2],
    velocity: [f32; 2],
    acceleration: [f32; 2],
    age: f32,
    lifetime: f32,
    start_size: f32,
    end_size: f32,
    rotation: f32,
    angular_velocity: f32,
    start_color: [f32; 4],
    end_color: [f32; 4],
}

#[derive(Debug, Clone)]
struct ParticleSystem {
    particles: Vec<Particle>,
    max_count: usize,
    emission_rate: f32,
    emission_accumulator: f32,
    lifetime: [f32; 2],
    position: [f32; 2],
    position_variation: [f32; 2],
    velocity: [f32; 2],
    velocity_variation: [f32; 2],
    acceleration: [f32; 2],
    start_size: f32,
    end_size: f32,
    size_variation: f32,
    start_color: Color,
    end_color: Color,
    color_variation: f32,
    rotation: f32,
    angular_velocity: f32,
    rotation_variation: f32,
    texture: Option<TextureResource>,
    blend: ParticleBlend,
    emitting: bool,
    paused: bool,
    rng: u64,
}

#[derive(Debug)]
pub(crate) struct ParticleStore {
    systems: Table<ParticleSystem>,
    draw_buffer: Vec<Vertex>,
}

impl Default for ParticleStore {
    fn default() -> Self {
        Self {
            systems: Table::new(PARTICLE_KIND),
            draw_buffer: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ParticleDraw {
    pub texture: Option<TextureResource>,
    pub blend: ParticleBlend,
    pub vertices: Vec<Vertex>,
}

impl ParticleSystem {
    fn random(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x.max(1);
        (self.rng >> 40) as f32 / 16_777_215.0
    }

    fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.random()
    }

    fn variation(&mut self, amount: f32) -> f32 {
        (self.random() * 2.0 - 1.0) * amount
    }

    fn emit(&mut self, count: usize) {
        let count = count.min(self.max_count.saturating_sub(self.particles.len()));
        for _ in 0..count {
            let lifetime = self.range(self.lifetime[0], self.lifetime[1]);
            let p = [
                self.position[0] + self.variation(self.position_variation[0]),
                self.position[1] + self.variation(self.position_variation[1]),
            ];
            let velocity = [
                self.velocity[0] + self.variation(self.velocity_variation[0]),
                self.velocity[1] + self.variation(self.velocity_variation[1]),
            ];
            let start_size =
                (self.start_size + self.variation(self.start_size * self.size_variation)).max(0.0);
            let end_size =
                (self.end_size + self.variation(self.end_size * self.size_variation)).max(0.0);
            let rotation = self.rotation + self.variation(self.rotation_variation);
            let color_delta = [
                self.variation(255.0 * self.color_variation),
                self.variation(255.0 * self.color_variation),
                self.variation(255.0 * self.color_variation),
                self.variation(255.0 * self.color_variation),
            ];
            let start_color = varied_color(self.start_color, color_delta);
            let end_color = varied_color(self.end_color, color_delta);
            self.particles.push(Particle {
                position: p,
                velocity,
                acceleration: self.acceleration,
                age: 0.0,
                lifetime,
                start_size,
                end_size,
                rotation,
                angular_velocity: self.angular_velocity,
                start_color,
                end_color,
            });
        }
    }
}

fn varied_color(color: Color, delta: [f32; 4]) -> [f32; 4] {
    let base = [color.r, color.g, color.b, color.a];
    std::array::from_fn(|i| (base[i] as f32 + delta[i]).clamp(0.0, 255.0) / 255.0)
}

impl ParticleStore {
    pub fn create(&mut self, max_count: i64, seed: i64) -> Result<i64, String> {
        if !(1..=MAX_PARTICLES as i64).contains(&max_count) {
            return Err(format!(
                "particle capacity must be from 1 through {MAX_PARTICLES}"
            ));
        }
        let mut system = ParticleSystem {
            particles: Vec::with_capacity(max_count as usize),
            max_count: max_count as usize,
            emission_rate: 0.0,
            emission_accumulator: 0.0,
            lifetime: [1.0, 1.0],
            position: [0.0, 0.0],
            position_variation: [0.0, 0.0],
            velocity: [0.0, 0.0],
            velocity_variation: [0.0, 0.0],
            acceleration: [0.0, 0.0],
            start_size: 8.0,
            end_size: 0.0,
            size_variation: 0.0,
            start_color: Color::WHITE,
            end_color: Color::TRANSPARENT,
            color_variation: 0.0,
            rotation: 0.0,
            angular_velocity: 0.0,
            rotation_variation: 0.0,
            texture: None,
            blend: ParticleBlend::Alpha,
            emitting: false,
            paused: false,
            rng: (seed as u64).max(1),
        };
        system.particles.clear();
        let id = self.systems.insert(system);
        tracing::debug!(system = id, capacity = max_count, "created particle system");
        Ok(id)
    }

    fn get(&self, id: i64) -> Result<&ParticleSystem, String> {
        self.systems
            .get(id)
            .ok_or_else(|| "invalid or stale ParticleSystem handle".into())
    }

    fn get_mut(&mut self, id: i64) -> Result<&mut ParticleSystem, String> {
        self.systems
            .get_mut(id)
            .ok_or_else(|| "invalid or stale ParticleSystem handle".into())
    }

    pub fn destroy(&mut self, id: i64) -> Result<(), String> {
        self.systems
            .remove(id)
            .map(|_| {
                tracing::debug!(system = id, "destroyed particle system");
            })
            .ok_or_else(|| "invalid or stale ParticleSystem handle".into())
    }

    pub fn set_emission_rate(&mut self, id: i64, rate: f32) -> Result<(), String> {
        finite_nonnegative(rate, "particle emission rate")?;
        self.get_mut(id)?.emission_rate = rate.min(100_000.0);
        Ok(())
    }

    pub fn set_lifetime(&mut self, id: i64, min: f32, max: f32) -> Result<(), String> {
        positive(min, "minimum particle lifetime")?;
        positive(max, "maximum particle lifetime")?;
        if min > max || max > 3600.0 {
            return Err("particle lifetime range must be ordered and at most one hour".into());
        }
        self.get_mut(id)?.lifetime = [min, max];
        Ok(())
    }

    pub fn set_position(
        &mut self,
        id: i64,
        p: [f32; 2],
        variation: [f32; 2],
    ) -> Result<(), String> {
        finite2(p, "particle position")?;
        nonnegative2(variation, "particle position variation")?;
        let s = self.get_mut(id)?;
        s.position = p;
        s.position_variation = variation;
        Ok(())
    }

    pub fn set_velocity(
        &mut self,
        id: i64,
        v: [f32; 2],
        variation: [f32; 2],
    ) -> Result<(), String> {
        finite2(v, "particle velocity")?;
        nonnegative2(variation, "particle velocity variation")?;
        let s = self.get_mut(id)?;
        s.velocity = v;
        s.velocity_variation = variation;
        Ok(())
    }

    pub fn set_acceleration(&mut self, id: i64, a: [f32; 2]) -> Result<(), String> {
        finite2(a, "particle acceleration")?;
        self.get_mut(id)?.acceleration = a;
        Ok(())
    }

    pub fn set_size(
        &mut self,
        id: i64,
        start: f32,
        end: f32,
        variation: f32,
    ) -> Result<(), String> {
        positive(start, "particle start size")?;
        finite_nonnegative(end, "particle end size")?;
        if !variation.is_finite() || !(0.0..=1.0).contains(&variation) {
            return Err("particle size variation must be from 0 through 1".into());
        }
        let s = self.get_mut(id)?;
        s.start_size = start;
        s.end_size = end;
        s.size_variation = variation;
        Ok(())
    }

    pub fn set_color(
        &mut self,
        id: i64,
        start: Color,
        end: Color,
        variation: f32,
    ) -> Result<(), String> {
        if !variation.is_finite() || !(0.0..=1.0).contains(&variation) {
            return Err("particle color variation must be from 0 through 1".into());
        }
        let s = self.get_mut(id)?;
        s.start_color = start;
        s.end_color = end;
        s.color_variation = variation;
        Ok(())
    }

    pub fn set_rotation(
        &mut self,
        id: i64,
        rotation: f32,
        angular: f32,
        variation: f32,
    ) -> Result<(), String> {
        finite(rotation, "particle rotation")?;
        finite(angular, "particle angular velocity")?;
        finite_nonnegative(variation, "particle rotation variation")?;
        let s = self.get_mut(id)?;
        s.rotation = rotation;
        s.angular_velocity = angular;
        s.rotation_variation = variation;
        Ok(())
    }

    pub fn set_max_count(&mut self, id: i64, max_count: i64) -> Result<(), String> {
        if !(1..=MAX_PARTICLES as i64).contains(&max_count) {
            return Err(format!(
                "particle capacity must be from 1 through {MAX_PARTICLES}"
            ));
        }
        let s = self.get_mut(id)?;
        s.max_count = max_count as usize;
        s.particles.truncate(s.max_count);
        if s.particles.capacity() < s.max_count {
            s.particles.reserve(s.max_count - s.particles.len());
        }
        Ok(())
    }

    pub fn set_texture(&mut self, id: i64, texture: TextureResource) -> Result<(), String> {
        self.get_mut(id)?.texture = Some(texture);
        Ok(())
    }

    pub fn clear_texture(&mut self, id: i64) -> Result<(), String> {
        self.get_mut(id)?.texture = None;
        Ok(())
    }

    pub fn set_blend(&mut self, id: i64, blend: i64) -> Result<(), String> {
        self.get_mut(id)?.blend = match blend {
            0 => ParticleBlend::Alpha,
            1 => ParticleBlend::Additive,
            2 => ParticleBlend::Opaque,
            _ => return Err("particle blend mode must be 0, 1, or 2".into()),
        };
        Ok(())
    }

    pub fn emit(&mut self, id: i64, count: i64) -> Result<(), String> {
        if count < 0 || count > 1_000_000 {
            return Err("particle burst count must be from 0 through 1000000".into());
        }
        self.get_mut(id)?.emit(count as usize);
        Ok(())
    }

    pub fn start(&mut self, id: i64) -> Result<(), String> {
        let s = self.get_mut(id)?;
        s.emitting = true;
        s.paused = false;
        Ok(())
    }

    pub fn stop(&mut self, id: i64) -> Result<(), String> {
        let s = self.get_mut(id)?;
        s.emitting = false;
        s.paused = false;
        s.emission_accumulator = 0.0;
        Ok(())
    }

    pub fn pause(&mut self, id: i64) -> Result<(), String> {
        self.get_mut(id)?.paused = true;
        Ok(())
    }

    pub fn resume(&mut self, id: i64) -> Result<(), String> {
        self.get_mut(id)?.paused = false;
        Ok(())
    }

    pub fn clear(&mut self, id: i64) -> Result<(), String> {
        let s = self.get_mut(id)?;
        s.particles.clear();
        s.emission_accumulator = 0.0;
        Ok(())
    }

    pub fn active(&self, id: i64) -> Result<bool, String> {
        let s = self
            .systems
            .get(id)
            .ok_or_else(|| "invalid or stale ParticleSystem handle".to_string())?;
        Ok(s.emitting && !s.paused)
    }

    pub fn count(&self, id: i64) -> Result<usize, String> {
        Ok(self.get(id)?.particles.len())
    }

    pub fn advance_frame(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(1.0);
        self.systems.for_each_mut(|_, s| {
            if s.paused {
                return;
            }
            if s.emitting && s.emission_rate > 0.0 {
                s.emission_accumulator += s.emission_rate * dt;
                let emit = s.emission_accumulator.floor() as usize;
                if emit > 0 {
                    s.emission_accumulator -= emit as f32;
                    s.emit(emit);
                }
            }
            for p in &mut s.particles {
                p.position[0] += p.velocity[0] * dt + 0.5 * p.acceleration[0] * dt * dt;
                p.position[1] += p.velocity[1] * dt + 0.5 * p.acceleration[1] * dt * dt;
                p.velocity[0] += p.acceleration[0] * dt;
                p.velocity[1] += p.acceleration[1] * dt;
                p.rotation += p.angular_velocity * dt;
                p.age += dt;
            }
            s.particles.retain(|p| p.age < p.lifetime);
        });
    }

    pub fn draw(&mut self, id: i64) -> Result<ParticleDraw, String> {
        let s = self
            .systems
            .get(id)
            .ok_or_else(|| "invalid or stale ParticleSystem handle".to_string())?;
        let needed = s.particles.len().saturating_mul(6);
        let texture = s.texture.clone();
        let blend = s.blend;
        if self.draw_buffer.capacity() < needed {
            self.draw_buffer
                .reserve(needed.saturating_sub(self.draw_buffer.len()));
        }
        self.draw_buffer.clear();
        for p in &s.particles {
            let t = (p.age / p.lifetime).clamp(0.0, 1.0);
            let size = p.start_size + (p.end_size - p.start_size) * t;
            let color =
                std::array::from_fn(|i| p.start_color[i] + (p.end_color[i] - p.start_color[i]) * t);
            particle_quad(
                &mut self.draw_buffer,
                p.position,
                size,
                p.rotation,
                color,
                texture.as_ref(),
            );
        }
        Ok(ParticleDraw {
            texture,
            blend,
            vertices: std::mem::take(&mut self.draw_buffer),
        })
    }

    pub fn return_draw_buffer(&mut self, mut vertices: Vec<Vertex>) {
        vertices.clear();
        self.draw_buffer = vertices;
    }
}

fn particle_quad(
    out: &mut Vec<Vertex>,
    center: [f32; 2],
    size: f32,
    rotation: f32,
    color: [f32; 4],
    texture: Option<&TextureResource>,
) {
    if size <= 0.0 {
        return;
    }
    let half = size * 0.5;
    let (sin, cos) = rotation.to_radians().sin_cos();
    let local = [[-half, -half], [half, -half], [half, half], [-half, half]];
    let mut positions = [[0.0; 2]; 4];
    for (i, point) in local.into_iter().enumerate() {
        positions[i] = [
            center[0] + point[0] * cos - point[1] * sin,
            center[1] + point[0] * sin + point[1] * cos,
        ];
    }
    let (u0, v0, u1, v1) = texture.map_or((0.0, 0.0, 0.0, 0.0), |t| {
        (
            0.5 / t.data.width as f32,
            0.5 / t.data.height as f32,
            1.0 - 0.5 / t.data.width as f32,
            1.0 - 0.5 / t.data.height as f32,
        )
    });
    let uv = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    for i in [0usize, 1, 2, 0, 2, 3] {
        out.push(Vertex {
            position: positions[i],
            uv: if texture.is_some() { uv[i] } else { [0.0, 0.0] },
            color,
        });
    }
}

fn finite(v: f32, name: &str) -> Result<(), String> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(format!("{name} must be finite"))
    }
}
fn positive(v: f32, name: &str) -> Result<(), String> {
    finite(v, name)?;
    if v > 0.0 {
        Ok(())
    } else {
        Err(format!("{name} must be positive"))
    }
}
fn finite_nonnegative(v: f32, name: &str) -> Result<(), String> {
    finite(v, name)?;
    if v >= 0.0 {
        Ok(())
    } else {
        Err(format!("{name} cannot be negative"))
    }
}
fn finite2(v: [f32; 2], name: &str) -> Result<(), String> {
    finite(v[0], name)?;
    finite(v[1], name)
}
fn nonnegative2(v: [f32; 2], name: &str) -> Result<(), String> {
    finite_nonnegative(v[0], name)?;
    finite_nonnegative(v[1], name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_bursts_are_deterministic_and_capacity_is_enforced() {
        let mut a = ParticleStore::default();
        let mut b = ParticleStore::default();
        let one = a.create(3, 77).unwrap();
        let two = b.create(3, 77).unwrap();
        for s in [&mut a, &mut b] {
            s.set_position(one.min(two), [2.0, 3.0], [5.0, 5.0])
                .unwrap();
            s.set_velocity(one.min(two), [10.0, -2.0], [2.0, 2.0])
                .unwrap();
            s.emit(one.min(two), 10).unwrap();
        }
        assert_eq!(a.count(one).unwrap(), 3);
        assert_eq!(b.count(two).unwrap(), 3);
        assert_eq!(a.draw(one).unwrap().vertices, b.draw(two).unwrap().vertices);
    }

    #[test]
    fn integration_lifetime_controls_and_configuration_validation() {
        let mut s = ParticleStore::default();
        let id = s.create(8, 9).unwrap();
        assert!(s.create(0, 1).is_err());
        assert!(s.set_lifetime(id, 2.0, 1.0).is_err());
        assert!(s.set_size(id, f32::NAN, 1.0, 0.0).is_err());
        s.set_lifetime(id, 1.0, 1.0).unwrap();
        s.set_position(id, [0.0, 0.0], [0.0, 0.0]).unwrap();
        s.set_velocity(id, [10.0, 0.0], [0.0, 0.0]).unwrap();
        s.set_acceleration(id, [0.0, 4.0]).unwrap();
        s.emit(id, 1).unwrap();
        let before = s.draw(id).unwrap().vertices[0].position;
        s.advance_frame(0.5);
        let after = s.draw(id).unwrap().vertices[0].position;
        assert!(after[0] > before[0] + 4.9);
        assert_eq!(s.count(id).unwrap(), 1);
        s.pause(id).unwrap();
        s.advance_frame(1.0);
        assert_eq!(s.count(id).unwrap(), 1);
        s.resume(id).unwrap();
        s.advance_frame(0.6);
        assert_eq!(s.count(id).unwrap(), 0);
        s.set_emission_rate(id, 2.0).unwrap();
        s.start(id).unwrap();
        assert!(s.active(id).unwrap());
        s.advance_frame(0.5);
        assert_eq!(s.count(id).unwrap(), 1);
        s.stop(id).unwrap();
        assert!(!s.active(id).unwrap());
        s.clear(id).unwrap();
        assert_eq!(s.count(id).unwrap(), 0);
        s.destroy(id).unwrap();
        assert!(s.count(id).is_err());
    }
}
