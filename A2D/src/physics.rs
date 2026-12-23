//! Rapier-backed 2D physics with A2D-owned generational handles and screen-pixel conversion.
use crate::images::Table;
use crate::{
    Color,
    geometry::{self, Vertex},
};
use rapier2d::prelude::PhysicsWorld as RapierWorld;
use rapier2d::prelude::*;
use std::{collections::HashMap, fmt};

const WORLD_KIND: u8 = 7;
const BODY_KIND: u8 = 8;
const COLLIDER_KIND: u8 = 9;
const DEFAULT_STEP: f32 = 1.0 / 60.0;
const DEFAULT_SUBSTEPS: u32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyType {
    Static,
    Dynamic,
    Kinematic,
}
#[derive(Clone, Copy)]
struct BodyRef {
    world: i64,
    raw: RigidBodyHandle,
}
#[derive(Clone, Copy)]
struct ColliderRef {
    world: i64,
    body: i64,
    raw: ColliderHandle,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Collision {
    pub collider_a: i64,
    pub collider_b: i64,
    pub body_a: i64,
    pub body_b: i64,
    pub point: [f32; 2],
    pub normal: [f32; 2],
    pub impulse: f32,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    pub collider: i64,
    pub body: i64,
    pub position: [f32; 2],
    pub normal: [f32; 2],
    pub distance: f32,
}
struct World {
    rapier: RapierWorld,
    ppu: f32,
    enabled: bool,
    step: f32,
    max_substeps: u32,
    accumulator: f32,
    collider_ids: HashMap<ColliderHandle, i64>,
    active: HashMap<(i64, i64), Collision>,
    started: Vec<Collision>,
    ended: Vec<Collision>,
    ray_hit: Option<RayHit>,
}
impl World {
    fn new(ppu: f32) -> Self {
        let mut rapier = RapierWorld::default();
        rapier.gravity = Vector::new(0.0, 9.81);
        rapier.integration_parameters.dt = DEFAULT_STEP;
        Self {
            rapier,
            ppu,
            enabled: true,
            step: DEFAULT_STEP,
            max_substeps: DEFAULT_SUBSTEPS,
            accumulator: 0.0,
            collider_ids: HashMap::new(),
            active: HashMap::new(),
            started: Vec::new(),
            ended: Vec::new(),
            ray_hit: None,
        }
    }
    fn point(&self, p: [f32; 2]) -> Vector {
        Vector::new(p[0] / self.ppu, p[1] / self.ppu)
    }
    fn pixels(&self, p: Vector) -> [f32; 2] {
        [p.x * self.ppu, p.y * self.ppu]
    }
    fn gravity_pixels(&self) -> [f32; 2] {
        [
            self.rapier.gravity.x * self.ppu,
            self.rapier.gravity.y * self.ppu,
        ]
    }
    fn update_collisions(&mut self, bodies: &Table<BodyRef>, colliders: &Table<ColliderRef>) {
        let mut now = HashMap::new();
        for pair in self.rapier.narrow_phase.contact_pairs() {
            if !pair.has_any_active_contact() {
                continue;
            }
            let Some(ca) = self.collider_ids.get(&pair.collider1).copied() else {
                continue;
            };
            let Some(cb) = self.collider_ids.get(&pair.collider2).copied() else {
                continue;
            };
            if let Some(c) = self.collision(
                ca,
                cb,
                pair.total_impulse_magnitude(),
                pair.find_deepest_contact()
                    .map(|(m, _)| [m.data.normal.x, m.data.normal.y]),
                bodies,
                colliders,
            ) {
                now.insert((ca.min(cb), ca.max(cb)), c);
            }
        }
        for (a, b, intersecting) in self.rapier.narrow_phase.intersection_pairs() {
            if !intersecting {
                continue;
            }
            let (Some(ca), Some(cb)) = (
                self.collider_ids.get(&a).copied(),
                self.collider_ids.get(&b).copied(),
            ) else {
                continue;
            };
            let key = (ca.min(cb), ca.max(cb));
            if !now.contains_key(&key) {
                if let Some(c) = self.collision(ca, cb, 0.0, None, bodies, colliders) {
                    now.insert(key, c);
                }
            }
        }
        for (key, collision) in &now {
            if !self.active.contains_key(key) {
                self.started.push(*collision);
            }
        }
        for (key, collision) in &self.active {
            if !now.contains_key(key) {
                self.ended.push(*collision);
            }
        }
        self.active = now;
    }
    fn collision(
        &self,
        ca: i64,
        cb: i64,
        impulse: f32,
        contact: Option<[f32; 2]>,
        bodies: &Table<BodyRef>,
        colliders: &Table<ColliderRef>,
    ) -> Option<Collision> {
        let a = colliders.get(ca)?;
        let b = colliders.get(cb)?;
        if a.world != b.world {
            return None;
        }
        let wa = self.rapier.colliders.get(a.raw)?;
        let wb = self.rapier.colliders.get(b.raw)?;
        let pa = self.pixels(wa.position().translation);
        let pb = self.pixels(wb.position().translation);
        let mut n = contact.unwrap_or([pb[0] - pa[0], pb[1] - pa[1]]);
        let point = [(pa[0] + pb[0]) * 0.5, (pa[1] + pb[1]) * 0.5];
        let len = (n[0] * n[0] + n[1] * n[1]).sqrt();
        if len > 1e-6 {
            n[0] /= len;
            n[1] /= len
        } else {
            n = [0.0, 1.0]
        };
        bodies.get(a.body)?;
        bodies.get(b.body)?;
        Some(Collision {
            collider_a: ca,
            collider_b: cb,
            body_a: a.body,
            body_b: b.body,
            point,
            normal: n,
            impulse,
        })
    }
    fn advance(&mut self, dt: f32, bodies: &Table<BodyRef>, colliders: &Table<ColliderRef>) {
        self.started.clear();
        self.ended.clear();
        if !self.enabled {
            return;
        }
        self.accumulator =
            (self.accumulator + dt.min(0.25)).min(self.step * self.max_substeps as f32);
        let mut count = 0;
        while self.accumulator + f32::EPSILON >= self.step && count < self.max_substeps {
            self.rapier.integration_parameters.dt = self.step;
            self.rapier.step();
            self.accumulator -= self.step;
            count += 1;
            self.update_collisions(bodies, colliders);
        }
    }
}

pub struct PhysicsSystem {
    worlds: Table<World>,
    bodies: Table<BodyRef>,
    colliders: Table<ColliderRef>,
    debug_draw: bool,
}
impl fmt::Debug for PhysicsSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PhysicsSystem")
            .field("worlds", &self.worlds.live_ids().len())
            .field("bodies", &self.bodies.live_ids().len())
            .field("colliders", &self.colliders.live_ids().len())
            .field("debug_draw", &self.debug_draw)
            .finish()
    }
}
impl Default for PhysicsSystem {
    fn default() -> Self {
        Self {
            worlds: Table::new(WORLD_KIND),
            bodies: Table::new(BODY_KIND),
            colliders: Table::new(COLLIDER_KIND),
            debug_draw: false,
        }
    }
}
impl PhysicsSystem {
    fn world(&self, id: i64) -> Result<&World, String> {
        self.worlds
            .get(id)
            .ok_or("invalid or stale PhysicsWorld handle".into())
    }
    fn world_mut(&mut self, id: i64) -> Result<&mut World, String> {
        self.worlds
            .get_mut(id)
            .ok_or("invalid or stale PhysicsWorld handle".into())
    }
    fn body_ref(&self, id: i64) -> Result<BodyRef, String> {
        self.bodies
            .get(id)
            .copied()
            .ok_or("invalid or stale PhysicsBody handle".into())
    }
    fn collider_ref(&self, id: i64) -> Result<ColliderRef, String> {
        self.colliders
            .get(id)
            .copied()
            .ok_or("invalid or stale Collider handle".into())
    }
    fn body_world(&self, id: i64) -> Result<(i64, BodyRef), String> {
        let r = self.body_ref(id)?;
        self.world(r.world)?;
        Ok((r.world, r))
    }
    fn collider_world(&self, id: i64) -> Result<(i64, ColliderRef), String> {
        let r = self.collider_ref(id)?;
        self.world(r.world)?;
        Ok((r.world, r))
    }
    pub fn create_world(&mut self, ppu: f32) -> Result<i64, String> {
        positive(ppu, "pixels per unit")?;
        let id = self.worlds.insert(World::new(ppu));
        tracing::debug!(world = id, pixels_per_unit = ppu, "created physics world");
        Ok(id)
    }
    pub fn destroy_world(&mut self, id: i64) -> Result<(), String> {
        self.world(id)?;
        for c in self.colliders.live_ids() {
            if self.colliders.get(c).is_some_and(|r| r.world == id) {
                let _ = self.colliders.remove(c);
            }
        }
        for b in self.bodies.live_ids() {
            if self.bodies.get(b).is_some_and(|r| r.world == id) {
                let _ = self.bodies.remove(b);
            }
        }
        self.worlds
            .remove(id)
            .ok_or("invalid PhysicsWorld handle")?;
        tracing::debug!(world = id, "destroyed physics world");
        Ok(())
    }
    pub fn set_gravity(&mut self, id: i64, g: [f32; 2]) -> Result<(), String> {
        finite2(g, "gravity")?;
        let w = self.world_mut(id)?;
        w.rapier.gravity = Vector::new(g[0] / w.ppu, g[1] / w.ppu);
        Ok(())
    }
    pub fn gravity(&self, id: i64) -> Result<[f32; 2], String> {
        Ok(self.world(id)?.gravity_pixels())
    }
    pub fn set_timestep(&mut self, id: i64, step: f32) -> Result<(), String> {
        if !step.is_finite() || !(1.0 / 240.0..=0.1).contains(&step) {
            return Err("physics timestep must be from 1/240 through 0.1 seconds".into());
        }
        let w = self.world_mut(id)?;
        w.step = step;
        w.accumulator = w.accumulator.min(step * w.max_substeps as f32);
        Ok(())
    }
    pub fn set_substeps(&mut self, id: i64, n: i64) -> Result<(), String> {
        if !(1..=32).contains(&n) {
            return Err("physics substeps must be from 1 through 32".into());
        }
        let w = self.world_mut(id)?;
        w.max_substeps = n as u32;
        w.accumulator = w.accumulator.min(w.step * w.max_substeps as f32);
        Ok(())
    }
    pub fn set_enabled(&mut self, id: i64, v: bool) -> Result<(), String> {
        self.world_mut(id)?.enabled = v;
        Ok(())
    }
    pub fn is_enabled(&self, id: i64) -> Result<bool, String> {
        Ok(self.world(id)?.enabled)
    }
    pub fn advance_frame(&mut self, dt: f32) {
        let ids = self.worlds.live_ids();
        for id in ids {
            let bodies = &self.bodies;
            let colliders = &self.colliders;
            if let Some(w) = self.worlds.get_mut(id) {
                w.advance(dt, bodies, colliders);
            }
        }
    }
    pub fn create_body(
        &mut self,
        world: i64,
        kind: BodyType,
        pos: [f32; 2],
    ) -> Result<i64, String> {
        finite2(pos, "body position")?;
        let w = self.world(world)?;
        let p = w.point(pos);
        let builder = match kind {
            BodyType::Static => RigidBodyBuilder::fixed(),
            BodyType::Dynamic => RigidBodyBuilder::dynamic(),
            BodyType::Kinematic => RigidBodyBuilder::kinematic_position_based(),
        }
        .translation(p);
        let raw = self.world_mut(world)?.rapier.bodies.insert(builder.build());
        let id = self.bodies.insert(BodyRef { world, raw });
        tracing::debug!(world, body = id, body_type = ?kind, "created physics body");
        Ok(id)
    }
    pub fn destroy_body(&mut self, id: i64) -> Result<(), String> {
        let (wid, body) = self.body_world(id)?;
        let attached: Vec<_> = self
            .colliders
            .live_ids()
            .into_iter()
            .filter(|c| self.colliders.get(*c).is_some_and(|r| r.body == id))
            .collect();
        let w = self.world_mut(wid)?;
        w.rapier.bodies.remove(
            body.raw,
            &mut w.rapier.islands,
            &mut w.rapier.colliders,
            &mut w.rapier.impulse_joints,
            &mut w.rapier.multibody_joints,
            &mut w.rapier.soft_bodies,
            true,
        );
        for c in attached {
            if let Some(r) = self.colliders.remove(c) {
                if let Ok(w) = self.world_mut(wid) {
                    w.collider_ids.remove(&r.raw);
                }
            }
        }
        if let Ok(w) = self.world_mut(wid) {
            w.active.retain(|_, c| c.body_a != id && c.body_b != id);
            w.started.retain(|c| c.body_a != id && c.body_b != id);
            w.ended.retain(|c| c.body_a != id && c.body_b != id);
            if w.ray_hit.is_some_and(|hit| hit.body == id) {
                w.ray_hit = None;
            }
        }
        self.bodies.remove(id);
        tracing::debug!(body = id, "destroyed physics body");
        Ok(())
    }
    pub fn body_position(&self, id: i64) -> Result<[f32; 2], String> {
        let (wid, r) = self.body_world(id)?;
        let w = self.world(wid)?;
        let b = w
            .rapier
            .bodies
            .get(r.raw)
            .ok_or("body was removed from its physics world")?;
        Ok(w.pixels(b.translation().clone()))
    }
    pub fn set_body_position(&mut self, id: i64, pos: [f32; 2]) -> Result<(), String> {
        finite2(pos, "body position")?;
        let (wid, r) = self.body_world(id)?;
        let p = self.world(wid)?.point(pos);
        self.world_mut(wid)?
            .rapier
            .bodies
            .get_mut(r.raw)
            .ok_or("body was removed")?
            .set_translation(p, true);
        Ok(())
    }
    pub fn body_rotation(&self, id: i64) -> Result<f32, String> {
        let (wid, r) = self.body_world(id)?;
        let b = self
            .world(wid)?
            .rapier
            .bodies
            .get(r.raw)
            .ok_or("body was removed")?;
        Ok(b.rotation().angle().to_degrees())
    }
    pub fn set_body_rotation(&mut self, id: i64, rotation: f32) -> Result<(), String> {
        finite(rotation, "body rotation")?;
        let (wid, r) = self.body_world(id)?;
        self.world_mut(wid)?
            .rapier
            .bodies
            .get_mut(r.raw)
            .ok_or("body was removed")?
            .set_rotation(Rotation::new(rotation.to_radians()), true);
        Ok(())
    }
    pub fn body_velocity(&self, id: i64) -> Result<[f32; 2], String> {
        let (wid, r) = self.body_world(id)?;
        let w = self.world(wid)?;
        let v = w
            .rapier
            .bodies
            .get(r.raw)
            .ok_or("body was removed")?
            .linvel();
        Ok([v.x * w.ppu, v.y * w.ppu])
    }
    pub fn set_body_velocity(&mut self, id: i64, v: [f32; 2]) -> Result<(), String> {
        finite2(v, "body velocity")?;
        let (wid, r) = self.body_world(id)?;
        let w = self.world_mut(wid)?;
        let p = w.point(v);
        let body = w.rapier.bodies.get_mut(r.raw).ok_or("body was removed")?;
        if body.is_kinematic() {
            let step = w.step;
            body.set_next_kinematic_translation(body.translation() + p * step);
        } else {
            body.set_linvel(p, true);
        }
        Ok(())
    }
    pub fn set_body_angular_velocity(&mut self, id: i64, v: f32) -> Result<(), String> {
        finite(v, "angular velocity")?;
        let (wid, r) = self.body_world(id)?;
        self.world_mut(wid)?
            .rapier
            .bodies
            .get_mut(r.raw)
            .ok_or("body was removed")?
            .set_angvel(v.to_radians(), true);
        Ok(())
    }
    pub fn apply_force(&mut self, id: i64, f: [f32; 2]) -> Result<(), String> {
        finite2(f, "force")?;
        let (wid, r) = self.body_world(id)?;
        let p = Vector::new(f[0], f[1]);
        self.world_mut(wid)?
            .rapier
            .bodies
            .get_mut(r.raw)
            .ok_or("body was removed")?
            .add_force(p, true);
        Ok(())
    }
    pub fn apply_impulse(&mut self, id: i64, f: [f32; 2]) -> Result<(), String> {
        finite2(f, "impulse")?;
        let (wid, r) = self.body_world(id)?;
        let p = Vector::new(f[0], f[1]);
        self.world_mut(wid)?
            .rapier
            .bodies
            .get_mut(r.raw)
            .ok_or("body was removed")?
            .apply_impulse(p, true);
        Ok(())
    }
    pub fn apply_torque(&mut self, id: i64, t: f32, impulse: bool) -> Result<(), String> {
        finite(t, "torque")?;
        let (wid, r) = self.body_world(id)?;
        let b = self
            .world_mut(wid)?
            .rapier
            .bodies
            .get_mut(r.raw)
            .ok_or("body was removed")?;
        if impulse {
            b.apply_torque_impulse(t, true)
        } else {
            b.add_torque(t, true)
        }
        Ok(())
    }
    pub fn body_angular_velocity(&self, id: i64) -> Result<f32, String> {
        let (wid, r) = self.body_world(id)?;
        Ok(self
            .world(wid)?
            .rapier
            .bodies
            .get(r.raw)
            .ok_or("body was removed")?
            .angvel()
            .to_degrees())
    }
    pub fn set_body_mass(&mut self, id: i64, mass: f32) -> Result<(), String> {
        positive(mass, "body mass")?;
        let (wid, r) = self.body_world(id)?;
        self.world_mut(wid)?
            .rapier
            .bodies
            .get_mut(r.raw)
            .ok_or("body was removed")?
            .set_additional_mass(mass, true);
        Ok(())
    }
    pub fn body_mass(&self, id: i64) -> Result<f32, String> {
        let (wid, r) = self.body_world(id)?;
        Ok(self
            .world(wid)?
            .rapier
            .bodies
            .get(r.raw)
            .ok_or("body was removed")?
            .mass())
    }
    pub fn set_body_gravity_scale(&mut self, id: i64, s: f32) -> Result<(), String> {
        finite(s, "gravity scale")?;
        let (wid, r) = self.body_world(id)?;
        self.world_mut(wid)?
            .rapier
            .bodies
            .get_mut(r.raw)
            .ok_or("body was removed")?
            .set_gravity_scale(s, true);
        Ok(())
    }
    pub fn set_body_fixed_rotation(&mut self, id: i64, v: bool) -> Result<(), String> {
        let (wid, r) = self.body_world(id)?;
        self.world_mut(wid)?
            .rapier
            .bodies
            .get_mut(r.raw)
            .ok_or("body was removed")?
            .set_enabled_rotations(true, true, !v, true);
        Ok(())
    }
    pub fn set_body_enabled(&mut self, id: i64, v: bool) -> Result<(), String> {
        let (wid, r) = self.body_world(id)?;
        self.world_mut(wid)?
            .rapier
            .bodies
            .get_mut(r.raw)
            .ok_or("body was removed")?
            .set_enabled(v);
        Ok(())
    }
    pub fn body_enabled(&self, id: i64) -> Result<bool, String> {
        let (wid, r) = self.body_world(id)?;
        Ok(self
            .world(wid)?
            .rapier
            .bodies
            .get(r.raw)
            .ok_or("body was removed")?
            .is_enabled())
    }

    fn create_collider(&mut self, body: i64, builder: ColliderBuilder) -> Result<i64, String> {
        let (wid, b) = self.body_world(body)?;
        let raw = {
            let w = self.world_mut(wid)?;
            w.rapier
                .colliders
                .insert_with_parent(builder, b.raw, &mut w.rapier.bodies)
        };
        let id = self.colliders.insert(ColliderRef {
            world: wid,
            body,
            raw,
        });
        self.world_mut(wid)?.collider_ids.insert(raw, id);
        tracing::debug!(world = wid, body, collider = id, "created physics collider");
        Ok(id)
    }
    pub fn create_circle(&mut self, b: i64, r: f32) -> Result<i64, String> {
        positive(r, "circle radius")?;
        let w = self.world_for_body(b)?;
        self.create_collider(b, ColliderBuilder::ball(r / w.ppu))
    }
    pub fn create_box(&mut self, b: i64, size: [f32; 2]) -> Result<i64, String> {
        positive(size[0], "box width")?;
        positive(size[1], "box height")?;
        let w = self.world_for_body(b)?;
        self.create_collider(
            b,
            ColliderBuilder::cuboid(size[0] / (2.0 * w.ppu), size[1] / (2.0 * w.ppu)),
        )
    }
    pub fn create_capsule(&mut self, b: i64, half: f32, r: f32) -> Result<i64, String> {
        positive(half, "capsule half-height")?;
        positive(r, "capsule radius")?;
        let w = self.world_for_body(b)?;
        self.create_collider(b, ColliderBuilder::capsule_y(half / w.ppu, r / w.ppu))
    }
    pub fn create_polygon(&mut self, b: i64, vertices: &[[f32; 2]]) -> Result<i64, String> {
        if vertices.len() < 3 || vertices.len() > 64 {
            return Err("polygon requires 3 through 64 vertices".into());
        }
        if vertices.iter().flatten().any(|v| !v.is_finite()) {
            return Err("polygon vertices must be finite".into());
        }
        let w = self.world_for_body(b)?;
        let points: Vec<_> = vertices
            .iter()
            .map(|p| Vector::new(p[0] / w.ppu, p[1] / w.ppu))
            .collect();
        let shape = ColliderBuilder::convex_hull(&points)
            .ok_or("polygon must enclose a nonzero convex hull")?;
        self.create_collider(b, shape)
    }
    fn world_for_body(&self, b: i64) -> Result<&World, String> {
        let (wid, _) = self.body_world(b)?;
        self.world(wid)
    }
    pub fn destroy_collider(&mut self, id: i64) -> Result<(), String> {
        let (wid, r) = self.collider_world(id)?;
        let w = self.world_mut(wid)?;
        w.rapier.colliders.remove(
            r.raw,
            &mut w.rapier.islands,
            &mut w.rapier.bodies,
            &mut w.rapier.soft_bodies,
            true,
        );
        w.collider_ids.remove(&r.raw);
        w.active
            .retain(|_, c| c.collider_a != id && c.collider_b != id);
        w.started
            .retain(|c| c.collider_a != id && c.collider_b != id);
        w.ended.retain(|c| c.collider_a != id && c.collider_b != id);
        if w.ray_hit.is_some_and(|hit| hit.collider == id) {
            w.ray_hit = None;
        }
        self.colliders.remove(id).ok_or("invalid collider")?;
        Ok(())
    }
    pub fn set_collider_sensor(&mut self, id: i64, v: bool) -> Result<(), String> {
        let (wid, r) = self.collider_world(id)?;
        self.world_mut(wid)?
            .rapier
            .colliders
            .get_mut(r.raw)
            .ok_or("collider was removed")?
            .set_sensor(v);
        Ok(())
    }
    pub fn collider_sensor(&self, id: i64) -> Result<bool, String> {
        let (wid, r) = self.collider_world(id)?;
        Ok(self
            .world(wid)?
            .rapier
            .colliders
            .get(r.raw)
            .ok_or("collider was removed")?
            .is_sensor())
    }
    pub fn set_collider_friction(&mut self, id: i64, v: f32) -> Result<(), String> {
        nonnegative(v, "friction")?;
        let (wid, r) = self.collider_world(id)?;
        self.world_mut(wid)?
            .rapier
            .colliders
            .get_mut(r.raw)
            .ok_or("collider was removed")?
            .set_friction(v);
        Ok(())
    }
    pub fn set_collider_restitution(&mut self, id: i64, v: f32) -> Result<(), String> {
        unit(v, "restitution")?;
        let (wid, r) = self.collider_world(id)?;
        self.world_mut(wid)?
            .rapier
            .colliders
            .get_mut(r.raw)
            .ok_or("collider was removed")?
            .set_restitution(v);
        Ok(())
    }
    pub fn set_collider_density(&mut self, id: i64, v: f32) -> Result<(), String> {
        nonnegative(v, "density")?;
        let (wid, r) = self.collider_world(id)?;
        self.world_mut(wid)?
            .rapier
            .colliders
            .get_mut(r.raw)
            .ok_or("collider was removed")?
            .set_density(v);
        Ok(())
    }
    pub fn set_collider_offset(&mut self, id: i64, p: [f32; 2]) -> Result<(), String> {
        finite2(p, "collider offset")?;
        let (wid, r) = self.collider_world(id)?;
        let v = self.world(wid)?.point(p);
        self.world_mut(wid)?
            .rapier
            .colliders
            .get_mut(r.raw)
            .ok_or("collider was removed")?
            .set_translation_wrt_parent(v);
        Ok(())
    }
    pub fn set_collider_enabled(&mut self, id: i64, v: bool) -> Result<(), String> {
        let (wid, r) = self.collider_world(id)?;
        self.world_mut(wid)?
            .rapier
            .colliders
            .get_mut(r.raw)
            .ok_or("collider was removed")?
            .set_enabled(v);
        Ok(())
    }
    pub fn is_colliding(&self, world: i64, a: i64, b: i64) -> Result<bool, String> {
        let wa = self.body_world(a)?.0;
        let wb = self.body_world(b)?.0;
        if wa != world || wb != world {
            return Err("body belongs to a different physics world".into());
        }
        Ok(self
            .world(world)?
            .active
            .values()
            .any(|c| (c.body_a == a && c.body_b == b) || (c.body_a == b && c.body_b == a)))
    }
    pub fn collision_count(&self, world: i64, started: bool) -> Result<usize, String> {
        let w = self.world(world)?;
        Ok(if started {
            w.started.len()
        } else {
            w.ended.len()
        })
    }
    pub fn collision(&self, world: i64, started: bool, index: i64) -> Result<Collision, String> {
        if index < 0 {
            return Err("collision event index cannot be negative".into());
        }
        let w = self.world(world)?;
        let list = if started { &w.started } else { &w.ended };
        list.get(index as usize)
            .copied()
            .ok_or("collision event index is out of range".into())
    }
    pub fn raycast(
        &mut self,
        world: i64,
        origin: [f32; 2],
        direction: [f32; 2],
        distance: f32,
    ) -> Result<bool, String> {
        finite2(origin, "ray origin")?;
        finite2(direction, "ray direction")?;
        positive(distance, "ray distance")?;
        let len = (direction[0] * direction[0] + direction[1] * direction[1]).sqrt();
        if len <= 1e-6 {
            return Err("ray direction cannot be zero".into());
        }
        let dir = Vector::new(direction[0] / len, direction[1] / len);
        let hit_data = {
            let w = self.world(world)?;
            let ray = Ray::new(Vector::new(origin[0] / w.ppu, origin[1] / w.ppu), dir);
            w.rapier
                .cast_ray_and_get_normal(&ray, distance / w.ppu, true, QueryFilter::default())
                .and_then(|(raw, inter)| {
                    let id = w.collider_ids.get(&raw).copied()?;
                    Some((
                        id,
                        [
                            (ray.origin.x + dir.x * inter.time_of_impact) * w.ppu,
                            (ray.origin.y + dir.y * inter.time_of_impact) * w.ppu,
                        ],
                        [inter.normal.x, inter.normal.y],
                        inter.time_of_impact * w.ppu,
                    ))
                })
        };
        let hit = hit_data.and_then(|(id, position, normal, distance)| {
            self.colliders.get(id).map(|c| RayHit {
                collider: id,
                body: c.body,
                position,
                normal,
                distance,
            })
        });
        let found = hit.is_some();
        self.world_mut(world)?.ray_hit = hit;
        Ok(found)
    }
    pub fn ray_hit(&self, world: i64) -> Result<RayHit, String> {
        self.world(world)?
            .ray_hit
            .ok_or("no successful raycast hit is available".into())
    }
    pub fn set_debug_draw(&mut self, v: bool) {
        self.debug_draw = v;
    }
    pub fn debug_draw(&self) -> bool {
        self.debug_draw
    }
    pub fn debug_geometry(&self) -> Vec<Vertex> {
        if !self.debug_draw {
            return Vec::new();
        }
        let mut all = Vec::new();
        let color = Color::rgba(50, 230, 130, 210);
        for wid in self.worlds.live_ids() {
            let Some(w) = self.worlds.get(wid) else {
                continue;
            };
            for id in self.colliders.live_ids() {
                let Some(c) = self.colliders.get(id).filter(|c| c.world == wid) else {
                    continue;
                };
                let Some(co) = w.rapier.colliders.get(c.raw) else {
                    continue;
                };
                let a = co.compute_aabb();
                let min = [a.mins.x * w.ppu, a.mins.y * w.ppu];
                let max = [a.maxs.x * w.ppu, a.maxs.y * w.ppu];
                for (p, q) in [
                    (min, [max[0], min[1]]),
                    ([max[0], min[1]], max),
                    (max, [min[0], max[1]]),
                    ([min[0], max[1]], min),
                ] {
                    if let Ok(mut line) = geometry::line(p, q, 1.5, color) {
                        all.append(&mut line);
                    }
                }
            }
        }
        all
    }
}
fn finite(v: f32, label: &str) -> Result<(), String> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(format!("{label} must be finite"))
    }
}
fn finite2(v: [f32; 2], label: &str) -> Result<(), String> {
    finite(v[0], label)?;
    finite(v[1], label)
}
fn positive(v: f32, label: &str) -> Result<(), String> {
    finite(v, label)?;
    if v > 0.0 {
        Ok(())
    } else {
        Err(format!("{label} must be positive"))
    }
}
fn nonnegative(v: f32, label: &str) -> Result<(), String> {
    finite(v, label)?;
    if v >= 0.0 {
        Ok(())
    } else {
        Err(format!("{label} cannot be negative"))
    }
}
fn unit(v: f32, label: &str) -> Result<(), String> {
    finite(v, label)?;
    if (0.0..=1.0).contains(&v) {
        Ok(())
    } else {
        Err(format!("{label} must be between 0 and 1"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_are_typed_generational_and_children_expire_with_world() {
        let mut p = PhysicsSystem::default();
        let world = p.create_world(50.0).unwrap();
        let body = p
            .create_body(world, BodyType::Dynamic, [100.0, 150.0])
            .unwrap();
        let collider = p.create_circle(body, 10.0).unwrap();
        assert!(p.world(body).is_err());
        assert!(p.body_world(collider).is_err());
        p.destroy_body(body).unwrap();
        assert!(p.body_position(body).is_err());
        assert!(p.collider_sensor(collider).is_err());
        let replacement = p.create_body(world, BodyType::Static, [0.0, 0.0]).unwrap();
        assert_ne!(body, replacement);
        p.destroy_world(world).unwrap();
        assert!(p.body_position(replacement).is_err());
        assert!(p.create_body(world, BodyType::Dynamic, [0.0, 0.0]).is_err());
    }

    #[test]
    fn coordinates_fixed_step_and_invalid_physics_values_are_checked() {
        let mut p = PhysicsSystem::default();
        let world = p.create_world(100.0).unwrap();
        assert!(p.create_world(0.0).is_err());
        assert!(p.set_timestep(world, 0.0).is_err());
        assert!(p.set_substeps(world, 0).is_err());
        p.set_gravity(world, [0.0, 0.0]).unwrap();
        let body = p
            .create_body(world, BodyType::Dynamic, [25.0, 40.0])
            .unwrap();
        p.create_circle(body, 5.0).unwrap();
        p.set_body_velocity(body, [100.0, -50.0]).unwrap();
        p.advance_frame(1.0 / 120.0);
        assert_eq!(p.body_position(body).unwrap(), [25.0, 40.0]);
        p.advance_frame(1.0 / 120.0);
        let pos = p.body_position(body).unwrap();
        assert!((pos[0] - 26.6667).abs() < 0.02, "{pos:?}");
        assert!((pos[1] - 39.1667).abs() < 0.02, "{pos:?}");
        assert!(p.create_circle(body, -1.0).is_err());
        assert!(p.set_body_mass(body, 0.0).is_err());
        assert!(p.set_body_velocity(body, [f32::NAN, 0.0]).is_err());
    }

    #[test]
    fn contacts_sensors_events_and_raycast_work_headlessly() {
        let mut p = PhysicsSystem::default();
        let world = p.create_world(10.0).unwrap();
        p.set_gravity(world, [0.0, 0.0]).unwrap();
        let a = p
            .create_body(world, BodyType::Static, [50.0, 50.0])
            .unwrap();
        let ca = p.create_box(a, [30.0, 30.0]).unwrap();
        let b = p
            .create_body(world, BodyType::Dynamic, [60.0, 50.0])
            .unwrap();
        let cb = p.create_circle(b, 12.0).unwrap();
        p.advance_frame(1.0 / 60.0);
        assert!(p.is_colliding(world, a, b).unwrap());
        assert_eq!(p.collision_count(world, true).unwrap(), 1);
        let contact = p.collision(world, true, 0).unwrap();
        assert!(
            (contact.body_a == a && contact.body_b == b)
                || (contact.body_a == b && contact.body_b == a)
        );
        assert!(contact.point.iter().all(|v| v.is_finite()));
        p.advance_frame(1.0 / 60.0);
        assert_eq!(p.collision_count(world, true).unwrap(), 0);
        p.set_collider_sensor(ca, true).unwrap();
        assert!(p.collider_sensor(ca).unwrap());
        assert!(p.raycast(world, [0.0, 50.0], [1.0, 0.0], 100.0).unwrap());
        assert_eq!(p.ray_hit(world).unwrap().collider, ca);
        assert!(!p.raycast(world, [0.0, 200.0], [1.0, 0.0], 100.0).unwrap());
        assert!(p.ray_hit(world).is_err());
        assert!(p.raycast(world, [0.0, 0.0], [0.0, 0.0], 10.0).is_err());
        p.destroy_collider(cb).unwrap();
        assert!(p.collider_sensor(cb).is_err());
    }

    #[test]
    fn body_types_forces_materials_polygons_and_world_boundaries_work() {
        let mut p = PhysicsSystem::default();
        let world = p.create_world(40.0).unwrap();
        let other_world = p.create_world(40.0).unwrap();
        p.set_gravity(world, [0.0, 0.0]).unwrap();
        let static_body = p.create_body(world, BodyType::Static, [0.0, 0.0]).unwrap();
        let dynamic_body = p
            .create_body(world, BodyType::Dynamic, [100.0, 100.0])
            .unwrap();
        let kinematic = p
            .create_body(world, BodyType::Kinematic, [200.0, 100.0])
            .unwrap();
        let foreign = p
            .create_body(other_world, BodyType::Dynamic, [0.0, 0.0])
            .unwrap();
        assert!(p.is_colliding(world, dynamic_body, foreign).is_err());
        let circle = p.create_circle(static_body, 8.0).unwrap();
        let capsule = p.create_capsule(dynamic_body, 8.0, 4.0).unwrap();
        let polygon = p
            .create_polygon(kinematic, &[[-10.0, 0.0], [10.0, 0.0], [0.0, 15.0]])
            .unwrap();
        assert!(
            p.create_polygon(dynamic_body, &[[0.0, 0.0], [1.0, 1.0]])
                .is_err()
        );
        assert!(
            p.create_polygon(dynamic_body, &[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]])
                .is_err()
        );
        p.set_collider_friction(circle, 0.8).unwrap();
        p.set_collider_restitution(circle, 0.5).unwrap();
        p.set_collider_density(circle, 2.0).unwrap();
        assert!(p.set_collider_friction(circle, -0.1).is_err());
        assert!(p.set_collider_restitution(circle, 1.1).is_err());
        assert!(p.set_collider_density(circle, f32::INFINITY).is_err());
        p.set_body_mass(dynamic_body, 2.0).unwrap();
        p.apply_force(dynamic_body, [80.0, 0.0]).unwrap();
        p.apply_impulse(dynamic_body, [1.0, 0.0]).unwrap();
        p.apply_torque(dynamic_body, 2.0, false).unwrap();
        p.apply_torque(dynamic_body, 0.5, true).unwrap();
        p.advance_frame(1.0 / 60.0);
        assert!(p.body_mass(dynamic_body).unwrap() >= 2.0);
        assert!(p.body_velocity(dynamic_body).unwrap()[0] > 0.0);
        p.set_body_velocity(kinematic, [120.0, 0.0]).unwrap();
        p.advance_frame(1.0 / 60.0);
        assert!(p.body_position(kinematic).unwrap()[0] > 200.0);
        p.destroy_collider(capsule).unwrap();
        p.destroy_collider(polygon).unwrap();
    }

    #[test]
    fn collision_end_events_and_fixed_step_are_frame_rate_independent() {
        fn simulate(frame_dt: f32, frames: usize) -> f32 {
            let mut p = PhysicsSystem::default();
            let world = p.create_world(100.0).unwrap();
            p.set_gravity(world, [0.0, 0.0]).unwrap();
            let body = p.create_body(world, BodyType::Dynamic, [0.0, 0.0]).unwrap();
            p.create_circle(body, 1.0).unwrap();
            p.set_body_velocity(body, [120.0, 0.0]).unwrap();
            for _ in 0..frames {
                p.advance_frame(frame_dt);
            }
            p.body_position(body).unwrap()[0]
        }

        let at_30 = simulate(1.0 / 30.0, 30);
        let at_60 = simulate(1.0 / 60.0, 60);
        assert!((at_30 - at_60).abs() < 0.03, "{at_30} vs {at_60}");

        let mut p = PhysicsSystem::default();
        let world = p.create_world(10.0).unwrap();
        p.set_gravity(world, [0.0, 0.0]).unwrap();
        let a = p
            .create_body(world, BodyType::Static, [30.0, 30.0])
            .unwrap();
        p.create_circle(a, 10.0).unwrap();
        let b = p
            .create_body(world, BodyType::Dynamic, [30.0, 30.0])
            .unwrap();
        p.create_circle(b, 10.0).unwrap();
        p.advance_frame(1.0 / 60.0);
        assert_eq!(p.collision_count(world, true).unwrap(), 1);
        p.set_body_position(b, [200.0, 200.0]).unwrap();
        p.advance_frame(1.0 / 60.0);
        assert_eq!(p.collision_count(world, false).unwrap(), 1);
        p.set_debug_draw(true);
        assert!(!p.debug_geometry().is_empty());
        p.set_debug_draw(false);
        assert!(p.debug_geometry().is_empty());
    }
}
