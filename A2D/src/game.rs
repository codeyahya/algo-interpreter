//! Optional game-runtime coordination layered over the ordinary A2D Run loop.
use crate::images::Table;
use std::collections::{HashMap, HashSet};

const STATE_KIND: u8 = 8;
const SCENE_KIND: u8 = 9;
const LEVEL_KIND: u8 = 10;
const ENTITY_KIND: u8 = 11;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform2D {
    pub position: [f32; 2],
    pub rotation: f32,
    pub scale: [f32; 2],
}
impl Default for Transform2D {
    fn default() -> Self {
        Self {
            position: [0.; 2],
            rotation: 0.,
            scale: [1.; 2],
        }
    }
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub name: String,
    pub enter: Option<String>,
    pub update: Option<String>,
    pub fixed_update: Option<String>,
    pub draw: Option<String>,
    pub exit: Option<String>,
    pub paused: bool,
    pub input_enabled: bool,
}
#[derive(Debug, Clone)]
pub struct GameScene {
    pub name: String,
    pub load: Option<String>,
    pub unload: Option<String>,
    pub update: Option<String>,
    pub fixed_update: Option<String>,
    pub draw: Option<String>,
    pub loaded: bool,
}
#[derive(Debug, Clone)]
pub struct GameLevel {
    pub name: String,
    pub scene: i64,
}
#[derive(Debug, Clone)]
pub struct Entity {
    pub name: String,
    pub tag: String,
    pub scene: Option<i64>,
    pub update: Option<String>,
    pub draw: Option<String>,
    pub transform: Transform2D,
    pub parent: Option<i64>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StateLayer {
    id: i64,
    render_underlying: bool,
    update_underlying: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ResourceOwner {
    State(i64),
    Scene(i64),
    Entity(i64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameFrame {
    pub real_delta: f64,
    pub game_delta: f64,
    pub game_time: f64,
    pub fixed_delta: f64,
    pub fixed_updates: u32,
    pub interpolation: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameError {
    NotInitialized,
    AlreadyInitialized,
    InvalidHandle,
    DuplicateName,
    InvalidValue,
    InvalidHierarchy,
    InvalidTransition,
    NoCurrentLevel,
}

#[derive(Debug)]
pub struct GameRuntime {
    initialized: bool,
    running: bool,
    shutting_down: bool,
    transitioning_scene: bool,
    paused: bool,
    time_scale: f64,
    game_time: f64,
    delta_time: f64,
    fixed_delta: f64,
    accumulator: f64,
    max_fixed_updates: u32,
    interpolation: f64,
    last_frame: GameFrame,
    states: Table<GameState>,
    scenes: Table<GameScene>,
    levels: Table<GameLevel>,
    entities: Table<Entity>,
    stack: Vec<StateLayer>,
    active_scene: Option<i64>,
    level_order: Vec<i64>,
    current_level: Option<usize>,
    completed_levels: HashSet<i64>,
    texture_owners: HashMap<i64, HashSet<ResourceOwner>>,
    owned_textures: HashSet<i64>,
}
impl Default for GameRuntime {
    fn default() -> Self {
        Self {
            initialized: false,
            running: false,
            shutting_down: false,
            transitioning_scene: false,
            paused: false,
            time_scale: 1.,
            game_time: 0.,
            delta_time: 0.,
            fixed_delta: 1. / 60.,
            accumulator: 0.,
            max_fixed_updates: 8,
            interpolation: 0.,
            last_frame: GameFrame {
                real_delta: 0.,
                game_delta: 0.,
                game_time: 0.,
                fixed_delta: 1. / 60.,
                fixed_updates: 0,
                interpolation: 0.,
            },
            states: Table::new(STATE_KIND),
            scenes: Table::new(SCENE_KIND),
            levels: Table::new(LEVEL_KIND),
            entities: Table::new(ENTITY_KIND),
            stack: Vec::new(),
            active_scene: None,
            level_order: Vec::new(),
            current_level: None,
            completed_levels: HashSet::new(),
            texture_owners: HashMap::new(),
            owned_textures: HashSet::new(),
        }
    }
}
impl GameRuntime {
    pub fn initialize(&mut self) -> Result<(), GameError> {
        if self.initialized {
            return Err(GameError::AlreadyInitialized);
        }
        self.initialized = true;
        self.running = true;
        self.shutting_down = false;
        self.transitioning_scene = false;
        self.paused = false;
        self.time_scale = 1.;
        self.game_time = 0.;
        self.delta_time = 0.;
        self.accumulator = 0.;
        self.last_frame = GameFrame {
            real_delta: 0.,
            game_delta: 0.,
            game_time: 0.,
            fixed_delta: self.fixed_delta,
            fixed_updates: 0,
            interpolation: 0.,
        };
        self.interpolation = 0.;
        tracing::info!("A2D game runtime initialized");
        Ok(())
    }
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
    pub fn is_running(&self) -> bool {
        self.initialized && self.running
    }
    pub fn begin_shutdown(&mut self) -> bool {
        if !self.initialized || self.shutting_down {
            return false;
        }
        self.shutting_down = true;
        true
    }
    fn require(&self) -> Result<(), GameError> {
        if self.initialized {
            Ok(())
        } else {
            Err(GameError::NotInitialized)
        }
    }
    pub fn shutdown(&mut self) -> Vec<i64> {
        let owned_textures = self.release_all_owned_textures();
        self.stack.clear();
        self.active_scene = None;
        self.current_level = None;
        self.level_order.clear();
        self.completed_levels.clear();
        self.texture_owners.clear();
        self.owned_textures.clear();
        for id in self.entities.live_ids() {
            self.entities.remove(id);
        }
        for id in self.states.live_ids() {
            self.states.remove(id);
        }
        for id in self.scenes.live_ids() {
            self.scenes.remove(id);
        }
        for id in self.levels.live_ids() {
            self.levels.remove(id);
        }
        self.initialized = false;
        self.running = false;
        self.shutting_down = false;
        self.transitioning_scene = false;
        self.paused = false;
        self.time_scale = 1.;
        self.game_time = 0.;
        self.delta_time = 0.;
        self.accumulator = 0.;
        tracing::info!("A2D game runtime shut down");
        owned_textures
    }
    pub fn register_state(
        &mut self,
        name: String,
        enter: Option<String>,
        update: Option<String>,
        fixed_update: Option<String>,
        draw: Option<String>,
        exit: Option<String>,
    ) -> Result<i64, GameError> {
        self.require()?;
        if name.trim().is_empty() {
            return Err(GameError::InvalidValue);
        }
        if self.states.live_ids().iter().any(|id| {
            self.states
                .get(*id)
                .is_some_and(|s| s.name.eq_ignore_ascii_case(&name))
        }) {
            return Err(GameError::DuplicateName);
        }
        Ok(self.states.insert(GameState {
            name,
            enter,
            update,
            fixed_update,
            draw,
            exit,
            paused: false,
            input_enabled: true,
        }))
    }
    pub fn state(&self, id: i64) -> Result<&GameState, GameError> {
        self.states.get(id).ok_or(GameError::InvalidHandle)
    }
    pub fn destroy_state(&mut self, id: i64) -> Result<Vec<i64>, GameError> {
        self.require()?;
        self.state(id)?;
        if self.state_is_active(id) {
            return Err(GameError::InvalidTransition);
        }
        let textures = self.release_owner(ResourceOwner::State(id));
        self.states.remove(id).ok_or(GameError::InvalidHandle)?;
        Ok(textures)
    }
    pub fn set_state_paused(&mut self, id: i64, value: bool) -> Result<(), GameError> {
        self.states
            .get_mut(id)
            .ok_or(GameError::InvalidHandle)?
            .paused = value;
        Ok(())
    }
    pub fn set_state_input(&mut self, id: i64, value: bool) -> Result<(), GameError> {
        self.states
            .get_mut(id)
            .ok_or(GameError::InvalidHandle)?
            .input_enabled = value;
        Ok(())
    }
    pub fn state_input_active(&self, id: i64) -> bool {
        self.stack
            .iter()
            .rev()
            .find(|layer| {
                self.states
                    .get(layer.id)
                    .is_some_and(|state| state.input_enabled)
            })
            .is_some_and(|layer| layer.id == id)
    }
    pub fn top_state(&self) -> Option<i64> {
        self.stack.last().map(|s| s.id)
    }
    pub fn top_state_policy(&self) -> Option<(bool, bool)> {
        self.stack
            .last()
            .map(|s| (s.render_underlying, s.update_underlying))
    }
    pub fn state_is_active(&self, id: i64) -> bool {
        self.stack.iter().any(|s| s.id == id)
    }
    pub fn push_state(
        &mut self,
        id: i64,
        render_underlying: bool,
        update_underlying: bool,
    ) -> Result<(), GameError> {
        self.require()?;
        self.state(id)?;
        if self.stack.iter().any(|s| s.id == id) {
            return Err(GameError::InvalidTransition);
        }
        self.stack.push(StateLayer {
            id,
            render_underlying,
            update_underlying,
        });
        Ok(())
    }
    pub fn replace_state(
        &mut self,
        id: i64,
        render_underlying: bool,
        update_underlying: bool,
    ) -> Result<Option<i64>, GameError> {
        self.require()?;
        self.state(id)?;
        if self.stack.iter().any(|s| s.id == id) {
            return Err(GameError::InvalidTransition);
        }
        let old = self.stack.pop().map(|s| s.id);
        self.stack.push(StateLayer {
            id,
            render_underlying,
            update_underlying,
        });
        Ok(old)
    }
    pub fn pop_state(&mut self) -> Result<Option<i64>, GameError> {
        self.require()?;
        Ok(self.stack.pop().map(|s| s.id))
    }
    pub fn update_state_ids(&self) -> Vec<i64> {
        self.visible_layers(false)
    }
    pub fn render_state_ids(&self) -> Vec<i64> {
        self.visible_layers(true)
    }
    fn visible_layers(&self, render: bool) -> Vec<i64> {
        let mut ids = Vec::new();
        for layer in self.stack.iter().rev() {
            ids.push(layer.id);
            if !(if render {
                layer.render_underlying
            } else {
                layer.update_underlying
            }) {
                break;
            }
        }
        ids.reverse();
        ids
    }
    pub fn register_scene(
        &mut self,
        name: String,
        load: Option<String>,
        unload: Option<String>,
        update: Option<String>,
        fixed_update: Option<String>,
        draw: Option<String>,
    ) -> Result<i64, GameError> {
        self.require()?;
        if name.trim().is_empty() {
            return Err(GameError::InvalidValue);
        }
        if self.scenes.live_ids().iter().any(|id| {
            self.scenes
                .get(*id)
                .is_some_and(|s| s.name.eq_ignore_ascii_case(&name))
        }) {
            return Err(GameError::DuplicateName);
        }
        Ok(self.scenes.insert(GameScene {
            name,
            load,
            unload,
            update,
            fixed_update,
            draw,
            loaded: false,
        }))
    }
    pub fn scene(&self, id: i64) -> Result<&GameScene, GameError> {
        self.scenes.get(id).ok_or(GameError::InvalidHandle)
    }
    pub fn destroy_scene(&mut self, id: i64) -> Result<Vec<i64>, GameError> {
        self.require()?;
        self.scene(id)?;
        if self.active_scene == Some(id) {
            return Err(GameError::InvalidTransition);
        }
        let textures = self.release_scene_resources(id)?;
        self.scenes.remove(id).ok_or(GameError::InvalidHandle)?;
        let removed = self
            .level_order
            .iter()
            .enumerate()
            .filter_map(|(i, level)| {
                self.levels
                    .get(*level)
                    .is_some_and(|l| l.scene == id)
                    .then_some(i)
            })
            .collect::<Vec<_>>();
        for index in removed.iter().rev() {
            let level = self.level_order.remove(*index);
            self.levels.remove(level);
        }
        self.current_level = self.current_level.map(|current| {
            let before = removed.iter().filter(|index| **index < current).count();
            if removed.contains(&current) {
                if self.level_order.is_empty() {
                    0
                } else {
                    current
                        .saturating_sub(before)
                        .min(self.level_order.len() - 1)
                }
            } else {
                current.saturating_sub(before)
            }
        });
        if self.level_order.is_empty() {
            self.current_level = None;
        }
        Ok(textures)
    }
    pub fn active_scene(&self) -> Option<i64> {
        self.active_scene
    }
    pub fn set_active_scene(&mut self, id: Option<i64>) -> Result<Option<i64>, GameError> {
        self.require()?;
        if let Some(id) = id {
            self.scene(id)?;
        }
        let old = self.active_scene;
        self.active_scene = id;
        Ok(old)
    }
    pub fn begin_scene_transition(&mut self) -> Result<(), GameError> {
        self.require()?;
        if self.transitioning_scene {
            return Err(GameError::InvalidTransition);
        }
        self.transitioning_scene = true;
        Ok(())
    }
    pub fn end_scene_transition(&mut self) {
        self.transitioning_scene = false;
    }
    pub fn set_scene_loaded(&mut self, id: i64, value: bool) -> Result<(), GameError> {
        self.scenes
            .get_mut(id)
            .ok_or(GameError::InvalidHandle)?
            .loaded = value;
        Ok(())
    }
    pub fn register_level(&mut self, name: String, scene: i64) -> Result<i64, GameError> {
        self.require()?;
        self.scene(scene)?;
        if name.trim().is_empty() {
            return Err(GameError::InvalidValue);
        }
        if self.level_order.iter().any(|id| {
            self.levels
                .get(*id)
                .is_some_and(|l| l.name.eq_ignore_ascii_case(&name))
        }) {
            return Err(GameError::DuplicateName);
        }
        let id = self.levels.insert(GameLevel { name, scene });
        self.level_order.push(id);
        Ok(id)
    }
    pub fn level(&self, id: i64) -> Result<&GameLevel, GameError> {
        self.levels.get(id).ok_or(GameError::InvalidHandle)
    }
    pub fn set_current_level(&mut self, id: i64) -> Result<Option<i64>, GameError> {
        self.require()?;
        let index = self
            .level_order
            .iter()
            .position(|x| *x == id)
            .ok_or(GameError::InvalidHandle)?;
        let old = self.current_level.map(|i| self.level_order[i]);
        self.current_level = Some(index);
        Ok(old)
    }
    pub fn current_level(&self) -> Option<i64> {
        self.current_level
            .and_then(|i| self.level_order.get(i).copied())
    }
    pub fn move_level(&mut self, delta: isize) -> Result<Option<i64>, GameError> {
        let current = self.current_level.ok_or(GameError::NoCurrentLevel)? as isize;
        let next = current + delta;
        if next < 0 || next as usize >= self.level_order.len() {
            return Ok(None);
        }
        self.current_level = Some(next as usize);
        Ok(Some(self.level_order[next as usize]))
    }
    pub fn complete_level(&mut self, id: i64) -> Result<(), GameError> {
        self.level(id)?;
        self.completed_levels.insert(id);
        Ok(())
    }
    pub fn level_complete(&self, id: i64) -> Result<bool, GameError> {
        self.level(id)?;
        Ok(self.completed_levels.contains(&id))
    }
    pub fn create_entity(
        &mut self,
        name: String,
        update: Option<String>,
        draw: Option<String>,
    ) -> Result<i64, GameError> {
        self.require()?;
        if name.trim().is_empty() {
            return Err(GameError::InvalidValue);
        }
        Ok(self.entities.insert(Entity {
            name,
            tag: String::new(),
            scene: self.active_scene,
            update,
            draw,
            transform: Transform2D::default(),
            parent: None,
        }))
    }
    pub fn entity(&self, id: i64) -> Result<&Entity, GameError> {
        self.entities.get(id).ok_or(GameError::InvalidHandle)
    }
    pub fn entity_mut(&mut self, id: i64) -> Result<&mut Entity, GameError> {
        self.entities.get_mut(id).ok_or(GameError::InvalidHandle)
    }
    pub fn entity_ids(&self) -> Vec<i64> {
        self.entities.live_ids()
    }
    pub fn set_parent(&mut self, id: i64, parent: Option<i64>) -> Result<(), GameError> {
        self.require()?;
        self.entity(id)?;
        if parent == Some(id) {
            return Err(GameError::InvalidHierarchy);
        }
        if let Some(p) = parent {
            self.entity(p)?;
            if self.entity(id)?.scene != self.entity(p)?.scene {
                return Err(GameError::InvalidHierarchy);
            }
        }
        let mut cursor = parent;
        let mut visited = HashSet::new();
        while let Some(p) = cursor {
            if p == id || !visited.insert(p) {
                return Err(GameError::InvalidHierarchy);
            }
            cursor = self.entity(p)?.parent;
        }
        self.entity_mut(id)?.parent = parent;
        Ok(())
    }
    pub fn world_transform(&self, id: i64) -> Result<Transform2D, GameError> {
        let e = self.entity(id)?;
        let local = e.transform;
        let Some(parent) = e.parent else {
            return Ok(local);
        };
        let p = self.world_transform(parent)?;
        let a = p.rotation.to_radians();
        let (sin, cos) = a.sin_cos();
        let x = local.position[0] * p.scale[0];
        let y = local.position[1] * p.scale[1];
        Ok(Transform2D {
            position: [
                p.position[0] + x * cos - y * sin,
                p.position[1] + x * sin + y * cos,
            ],
            rotation: p.rotation + local.rotation,
            scale: [p.scale[0] * local.scale[0], p.scale[1] * local.scale[1]],
        })
    }
    pub fn destroy_entity(&mut self, id: i64) -> Result<Vec<i64>, GameError> {
        self.require()?;
        let world = self.world_transform(id)?;
        let children = self
            .entities
            .live_ids()
            .into_iter()
            .filter(|child| {
                self.entities
                    .get(*child)
                    .is_some_and(|e| e.parent == Some(id))
            })
            .collect::<Vec<_>>();
        for child in children {
            let transform = self.world_transform_detached(child, world);
            let e = self
                .entities
                .get_mut(child)
                .ok_or(GameError::InvalidHandle)?;
            e.parent = None;
            e.transform = transform;
        }
        self.entities.remove(id).ok_or(GameError::InvalidHandle)?;
        Ok(self.release_owner(ResourceOwner::Entity(id)))
    }
    pub(crate) fn track_texture(
        &mut self,
        owner: ResourceOwner,
        texture: i64,
        owns: bool,
    ) -> Result<(), GameError> {
        self.require()?;
        match owner {
            ResourceOwner::State(id) => {
                self.state(id)?;
            }
            ResourceOwner::Scene(id) => {
                self.scene(id)?;
            }
            ResourceOwner::Entity(id) => {
                self.entity(id)?;
            }
        }
        self.texture_owners
            .entry(texture)
            .or_default()
            .insert(owner);
        if owns {
            self.owned_textures.insert(texture);
        }
        Ok(())
    }
    fn release_owner(&mut self, owner: ResourceOwner) -> Vec<i64> {
        let ids = self
            .texture_owners
            .iter_mut()
            .filter_map(|(id, owners)| {
                owners.remove(&owner);
                owners.is_empty().then_some(*id)
            })
            .collect::<Vec<_>>();
        let mut release = Vec::new();
        for id in ids {
            self.texture_owners.remove(&id);
            if self.owned_textures.remove(&id) {
                release.push(id);
            }
        }
        release
    }
    pub(crate) fn release_scene_resources(&mut self, scene: i64) -> Result<Vec<i64>, GameError> {
        self.scene(scene)?;
        let entities = self
            .entities
            .live_ids()
            .into_iter()
            .filter(|id| {
                self.entities
                    .get(*id)
                    .is_some_and(|e| e.scene == Some(scene))
            })
            .collect::<Vec<_>>();
        let mut released = HashSet::new();
        for entity in entities {
            self.entities.remove(entity);
            released.extend(self.release_owner(ResourceOwner::Entity(entity)));
        }
        released.extend(self.release_owner(ResourceOwner::Scene(scene)));
        Ok(released.into_iter().collect())
    }
    pub(crate) fn release_state_resources(&mut self, state: i64) -> Result<Vec<i64>, GameError> {
        self.state(state)?;
        Ok(self.release_owner(ResourceOwner::State(state)))
    }
    pub(crate) fn release_all_owned_textures(&mut self) -> Vec<i64> {
        let ids = self.owned_textures.iter().copied().collect();
        self.owned_textures.clear();
        self.texture_owners.clear();
        ids
    }
    fn world_transform_detached(&self, child: i64, parent_world: Transform2D) -> Transform2D {
        let local = self
            .entities
            .get(child)
            .map(|e| e.transform)
            .unwrap_or_default();
        let a = parent_world.rotation.to_radians();
        let (s, c) = a.sin_cos();
        let x = local.position[0] * parent_world.scale[0];
        let y = local.position[1] * parent_world.scale[1];
        Transform2D {
            position: [
                parent_world.position[0] + x * c - y * s,
                parent_world.position[1] + x * s + y * c,
            ],
            rotation: parent_world.rotation + local.rotation,
            scale: [
                parent_world.scale[0] * local.scale[0],
                parent_world.scale[1] * local.scale[1],
            ],
        }
    }
    pub fn configure_time(&mut self, scale: f64, fixed: f64, max: u32) -> Result<(), GameError> {
        self.require()?;
        if !scale.is_finite()
            || !(0.0..=100.0).contains(&scale)
            || !fixed.is_finite()
            || !(1.0 / 1000.0..=0.25).contains(&fixed)
            || !(1..=32).contains(&max)
        {
            return Err(GameError::InvalidValue);
        }
        self.time_scale = scale;
        self.fixed_delta = fixed;
        self.max_fixed_updates = max;
        self.accumulator = self.accumulator.min(fixed * max as f64);
        Ok(())
    }
    pub fn set_paused(&mut self, paused: bool) -> Result<(), GameError> {
        self.require()?;
        self.paused = paused;
        Ok(())
    }
    pub fn is_paused(&self) -> bool {
        self.paused
    }
    pub fn time_scale(&self) -> f64 {
        self.time_scale
    }
    pub fn fixed_delta(&self) -> f64 {
        self.fixed_delta
    }
    pub fn max_fixed_updates(&self) -> u32 {
        self.max_fixed_updates
    }
    pub fn interpolation(&self) -> f64 {
        self.interpolation
    }
    pub fn game_delta(&self) -> f64 {
        self.delta_time
    }
    pub fn game_time(&self) -> f64 {
        self.game_time
    }
    pub fn tick(&mut self, real: f64) -> Result<GameFrame, GameError> {
        self.require()?;
        if !real.is_finite() || real < 0. {
            return Err(GameError::InvalidValue);
        }
        let real = real.min(1.);
        let game = if self.paused {
            0.
        } else {
            real * self.time_scale
        };
        self.delta_time = game;
        self.game_time += game;
        if game > 0. {
            self.accumulator =
                (self.accumulator + game).min(self.fixed_delta * self.max_fixed_updates as f64);
        }
        let steps = if game > 0. {
            ((self.accumulator + f64::EPSILON) / self.fixed_delta)
                .floor()
                .min(self.max_fixed_updates as f64) as u32
        } else {
            0
        };
        self.accumulator = (self.accumulator - self.fixed_delta * steps as f64).max(0.);
        self.interpolation = self.accumulator / self.fixed_delta;
        self.last_frame = GameFrame {
            real_delta: real,
            game_delta: game,
            game_time: self.game_time,
            fixed_delta: self.fixed_delta,
            fixed_updates: steps,
            interpolation: self.interpolation,
        };
        Ok(self.last_frame)
    }
    pub fn last_frame(&self) -> GameFrame {
        self.last_frame
    }
    pub fn update_entities(&self) -> Vec<(i64, String)> {
        self.entities
            .live_ids()
            .into_iter()
            .filter_map(|id| {
                self.entities.get(id).and_then(|e| {
                    (e.scene == self.active_scene)
                        .then(|| e.update.clone())
                        .flatten()
                        .map(|cb| (id, cb))
                })
            })
            .collect()
    }
    pub fn draw_entities(&self) -> Vec<(i64, String)> {
        self.entities
            .live_ids()
            .into_iter()
            .filter_map(|id| {
                self.entities.get(id).and_then(|e| {
                    (e.scene == self.active_scene)
                        .then(|| e.draw.clone())
                        .flatten()
                        .map(|cb| (id, cb))
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn initialized() -> GameRuntime {
        let mut g = GameRuntime::default();
        g.initialize().unwrap();
        g
    }

    #[test]
    fn runtime_state_stack_respects_modal_update_and_render_policies() {
        let mut g = initialized();
        let game = g
            .register_state("game".into(), None, None, None, None, None)
            .unwrap();
        let pause = g
            .register_state("pause".into(), None, None, None, None, None)
            .unwrap();
        g.push_state(game, true, true).unwrap();
        g.push_state(pause, true, false).unwrap();
        assert_eq!(g.update_state_ids(), vec![pause]);
        assert_eq!(g.render_state_ids(), vec![game, pause]);
        assert_eq!(g.top_state(), Some(pause));
        assert!(g.state_input_active(pause));
        g.set_state_input(pause, false).unwrap();
        assert!(!g.state_input_active(pause));
        g.pop_state().unwrap();
        assert_eq!(g.update_state_ids(), vec![game]);
        assert!(g.state_is_active(game));
    }

    #[test]
    fn scenes_levels_and_transitions_validate_handles_and_completion() {
        let mut g = initialized();
        let village = g
            .register_scene("village".into(), None, None, None, None, None)
            .unwrap();
        let cave = g
            .register_scene("cave".into(), None, None, None, None, None)
            .unwrap();
        let first = g.register_level("one".into(), village).unwrap();
        let second = g.register_level("two".into(), cave).unwrap();
        assert_eq!(g.set_current_level(first).unwrap(), None);
        assert_eq!(g.move_level(1).unwrap(), Some(second));
        g.complete_level(first).unwrap();
        assert!(g.level_complete(first).unwrap());
        assert!(!g.level_complete(second).unwrap());
        assert_eq!(g.move_level(1).unwrap(), None);
        g.shutdown();
        assert!(matches!(g.scene(village), Err(GameError::InvalidHandle)));
        assert!(matches!(g.level(first), Err(GameError::InvalidHandle)));
    }

    #[test]
    fn entity_handles_hierarchy_cycles_and_parent_destruction_are_safe() {
        let mut g = initialized();
        let scene = g
            .register_scene("world".into(), None, None, None, None, None)
            .unwrap();
        g.set_active_scene(Some(scene)).unwrap();
        let parent = g.create_entity("parent".into(), None, None).unwrap();
        let child = g.create_entity("child".into(), None, None).unwrap();
        g.entity_mut(parent).unwrap().transform.position = [10., 20.];
        g.entity_mut(parent).unwrap().transform.rotation = 90.;
        g.entity_mut(child).unwrap().transform.position = [2., 0.];
        g.set_parent(child, Some(parent)).unwrap();
        assert!((g.world_transform(child).unwrap().position[0] - 10.).abs() < 0.001);
        assert!((g.world_transform(child).unwrap().position[1] - 22.).abs() < 0.001);
        assert_eq!(
            g.set_parent(parent, Some(child)),
            Err(GameError::InvalidHierarchy)
        );
        let before = g.world_transform(child).unwrap();
        g.destroy_entity(parent).unwrap();
        assert!(matches!(g.entity(parent), Err(GameError::InvalidHandle)));
        assert_eq!(g.entity(child).unwrap().parent, None);
        assert_eq!(g.world_transform(child).unwrap(), before);
        assert!(g.destroy_entity(parent).is_err());
    }

    #[test]
    fn scene_resource_release_waits_for_shared_owners_and_shutdown_invalidates_handles() {
        let mut g = initialized();
        let one = g
            .register_scene("one".into(), None, None, None, None, None)
            .unwrap();
        let two = g
            .register_scene("two".into(), None, None, None, None, None)
            .unwrap();
        g.track_texture(ResourceOwner::Scene(one), 77, true)
            .unwrap();
        g.track_texture(ResourceOwner::Scene(two), 77, false)
            .unwrap();
        assert!(g.release_scene_resources(one).unwrap().is_empty());
        assert_eq!(g.release_scene_resources(two).unwrap(), vec![77]);
        let id = g
            .register_state("state".into(), None, None, None, None, None)
            .unwrap();
        let released = g.shutdown();
        assert!(released.is_empty());
        assert!(matches!(g.state(id), Err(GameError::InvalidHandle)));
        assert_eq!(g.initialize(), Ok(()));
        assert_ne!(
            g.register_state("state".into(), None, None, None, None, None)
                .unwrap(),
            id
        );
    }

    #[test]
    fn time_scale_pause_fixed_accumulator_and_interpolation_are_deterministic() {
        let mut g = initialized();
        g.configure_time(2., 0.1, 3).unwrap();
        let frame = g.tick(0.02).unwrap();
        assert!((frame.game_delta - 0.04).abs() < 1e-9);
        assert_eq!(frame.fixed_updates, 0);
        let frame = g.tick(0.04).unwrap();
        assert_eq!(frame.fixed_updates, 1);
        assert!((frame.interpolation - 0.2).abs() < 1e-9);
        g.set_paused(true).unwrap();
        let frame = g.tick(0.5).unwrap();
        assert_eq!(frame.game_delta, 0.);
        assert_eq!(frame.game_time, 0.12);
        assert_eq!(frame.fixed_updates, 0);
        g.set_paused(false).unwrap();
        assert_eq!(g.tick(0.04).unwrap().fixed_updates, 1);
        assert!(g.configure_time(101., 0.1, 3).is_err());
        assert!(g.configure_time(1., 0.1, 0).is_err());
    }
}
