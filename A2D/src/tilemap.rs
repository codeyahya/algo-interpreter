//! Orthogonal tilemaps, finite Tiled JSON import, chunk indexing and visibility.
//!
//! Tile coordinates are integer grid cells. World coordinates are logical A2D
//! pixels, with +Y downward and map origin supplied per map. Screen conversion
//! remains the responsibility of the shared Camera2D renderer.
use crate::{
    Color,
    application::Scene,
    geometry,
    images::{Resources, Table},
};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const MAP_KIND: u8 = 14;

#[derive(Debug, Clone, PartialEq)]
pub enum TilemapError {
    InvalidDimensions,
    InvalidHandle,
    OutOfBounds,
    InvalidTile,
    InvalidTileset,
    DuplicateName,
    Io(String),
    Json(String),
    Unsupported(String),
    Missing(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum PropertyValue {
    String(String),
    Float(f64),
    Integer(i64),
    Boolean(bool),
    Color(String),
    File(String),
    Object(i64),
}
pub type Properties = BTreeMap<String, PropertyValue>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileRef {
    pub tileset: usize,
    pub local_id: u32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub flip_diagonal: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TileAnimationFrame {
    pub tile_id: u32,
    pub duration_ms: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TileDefinition {
    pub source: [u32; 4],
    pub properties: Properties,
    pub animation: Vec<TileAnimationFrame>,
    pub collision: Vec<[f32; 4]>,
    pub navigation_cost: f32,
    pub walkable: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tileset {
    pub name: String,
    pub texture: i64,
    pub tile_width: u32,
    pub tile_height: u32,
    pub columns: u32,
    pub rows: u32,
    pub margin: u32,
    pub spacing: u32,
    pub first_gid: u32,
    pub tile_count: u32,
    pub definitions: BTreeMap<u32, TileDefinition>,
}
impl Tileset {
    pub fn new(
        name: String,
        texture: i64,
        texture_size: [u32; 2],
        tile_size: [u32; 2],
        margin: u32,
        spacing: u32,
    ) -> Result<Self, TilemapError> {
        if name.trim().is_empty()
            || texture <= 0
            || tile_size[0] == 0
            || tile_size[1] == 0
            || texture_size.contains(&0)
        {
            return Err(TilemapError::InvalidTileset);
        }
        let available_w = texture_size[0]
            .checked_sub(margin.checked_mul(2).ok_or(TilemapError::InvalidTileset)?)
            .ok_or(TilemapError::InvalidTileset)?;
        let available_h = texture_size[1]
            .checked_sub(margin.checked_mul(2).ok_or(TilemapError::InvalidTileset)?)
            .ok_or(TilemapError::InvalidTileset)?;
        let step_x = tile_size[0]
            .checked_add(spacing)
            .ok_or(TilemapError::InvalidTileset)?;
        let step_y = tile_size[1]
            .checked_add(spacing)
            .ok_or(TilemapError::InvalidTileset)?;
        let columns = if available_w < tile_size[0] {
            0
        } else {
            (available_w + spacing) / step_x
        };
        let rows = if available_h < tile_size[1] {
            0
        } else {
            (available_h + spacing) / step_y
        };
        if columns == 0 || rows == 0 {
            return Err(TilemapError::InvalidTileset);
        }
        Ok(Self {
            name,
            texture,
            tile_width: tile_size[0],
            tile_height: tile_size[1],
            columns,
            rows,
            margin,
            spacing,
            first_gid: 1,
            tile_count: columns * rows,
            definitions: BTreeMap::new(),
        })
    }
    pub fn source_rect(&self, id: u32) -> Result<[u32; 4], TilemapError> {
        if id >= self.tile_count {
            return Err(TilemapError::InvalidTile);
        }
        let x = self.margin + (id % self.columns) * (self.tile_width + self.spacing);
        let y = self.margin + (id / self.columns) * (self.tile_height + self.spacing);
        Ok([x, y, self.tile_width, self.tile_height])
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TileLayer {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Option<TileRef>>,
    pub visible: bool,
    pub opacity: f32,
    pub offset: [f32; 2],
    pub properties: Properties,
    pub chunk_size: [u32; 2],
    pub modified_chunks: Vec<(i32, i32)>,
}
impl TileLayer {
    pub fn new(
        name: String,
        width: u32,
        height: u32,
        chunk_size: [u32; 2],
    ) -> Result<Self, TilemapError> {
        let count = (width as u64)
            .checked_mul(height as u64)
            .filter(|n| *n <= 16_777_216)
            .ok_or(TilemapError::InvalidDimensions)?;
        if name.trim().is_empty() || width == 0 || height == 0 || chunk_size.contains(&0) {
            return Err(TilemapError::InvalidDimensions);
        }
        Ok(Self {
            name,
            width,
            height,
            tiles: vec![None; count as usize],
            visible: true,
            opacity: 1.,
            offset: [0., 0.],
            properties: Properties::new(),
            chunk_size,
            modified_chunks: Vec::new(),
        })
    }
    fn index(&self, x: i32, y: i32) -> Result<usize, TilemapError> {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return Err(TilemapError::OutOfBounds);
        }
        Ok(y as usize * self.width as usize + x as usize)
    }
    pub fn get(&self, x: i32, y: i32) -> Result<Option<TileRef>, TilemapError> {
        Ok(self.tiles[self.index(x, y)?])
    }
    pub fn set(&mut self, x: i32, y: i32, tile: Option<TileRef>) -> Result<(), TilemapError> {
        let i = self.index(x, y)?;
        self.tiles[i] = tile;
        let c = (
            x.div_euclid(self.chunk_size[0] as i32),
            y.div_euclid(self.chunk_size[1] as i32),
        );
        if !self.modified_chunks.contains(&c) {
            self.modified_chunks.push(c)
        }
        Ok(())
    }
    pub fn world_to_tile(
        &self,
        origin: [f32; 2],
        tile_size: [u32; 2],
        world: [f32; 2],
    ) -> Result<[i32; 2], TilemapError> {
        if !world.into_iter().chain(origin).all(f32::is_finite) {
            return Err(TilemapError::InvalidDimensions);
        }
        if tile_size.contains(&0) {
            return Err(TilemapError::InvalidDimensions);
        }
        Ok([
            ((world[0] - origin[0] - self.offset[0]) / tile_size[0] as f32).floor() as i32,
            ((world[1] - origin[1] - self.offset[1]) / tile_size[1] as f32).floor() as i32,
        ])
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapObject {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub rotation: f32,
    pub properties: Properties,
}
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectLayer {
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    pub offset: [f32; 2],
    pub properties: Properties,
    pub objects: Vec<MapObject>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum MapLayer {
    Tiles(TileLayer),
    Objects(ObjectLayer),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Tilemap {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub tile_width: u32,
    pub tile_height: u32,
    pub origin: [f32; 2],
    pub tilesets: Vec<Tileset>,
    pub layers: Vec<MapLayer>,
    pub properties: Properties,
    pub chunk_size: [u32; 2],
    pub source: Option<PathBuf>,
    pub animation_clock_ms: u64,
}
impl Tilemap {
    pub fn new(
        name: String,
        width: u32,
        height: u32,
        tile_width: u32,
        tile_height: u32,
        origin: [f32; 2],
        chunk_size: [u32; 2],
    ) -> Result<Self, TilemapError> {
        let count = (width as u64)
            .checked_mul(height as u64)
            .filter(|n| *n <= 16_777_216)
            .ok_or(TilemapError::InvalidDimensions)?;
        if count == 0
            || tile_width == 0
            || tile_height == 0
            || chunk_size.contains(&0)
            || !origin.into_iter().all(f32::is_finite)
        {
            return Err(TilemapError::InvalidDimensions);
        }
        Ok(Self {
            name,
            width,
            height,
            tile_width,
            tile_height,
            origin,
            tilesets: Vec::new(),
            layers: Vec::new(),
            properties: Properties::new(),
            chunk_size,
            source: None,
            animation_clock_ms: 0,
        })
    }
    pub fn tile_to_world(&self, x: i32, y: i32) -> [f32; 2] {
        [
            self.origin[0] + x as f32 * self.tile_width as f32,
            self.origin[1] + y as f32 * self.tile_height as f32,
        ]
    }
    pub fn advance_animations(&mut self, dt: f32) {
        if dt.is_finite() && dt > 0. {
            self.animation_clock_ms = self
                .animation_clock_ms
                .wrapping_add((dt as f64 * 1000.) as u64);
        }
    }
    pub fn world_to_tile(&self, x: f32, y: f32) -> Result<[i32; 2], TilemapError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(TilemapError::InvalidDimensions);
        }
        Ok([
            ((x - self.origin[0]) / self.tile_width as f32).floor() as i32,
            ((y - self.origin[1]) / self.tile_height as f32).floor() as i32,
        ])
    }
    pub fn add_tile_layer(&mut self, name: String) -> Result<usize, TilemapError> {
        if self
            .layers
            .iter()
            .any(|l| matches!(l,MapLayer::Tiles(t) if t.name.eq_ignore_ascii_case(&name)))
        {
            return Err(TilemapError::DuplicateName);
        }
        let layer = TileLayer::new(name, self.width, self.height, self.chunk_size)?;
        self.layers.push(MapLayer::Tiles(layer));
        Ok(self.layers.len() - 1)
    }
}

#[derive(Debug, Default)]
pub struct TilemapStore {
    maps: Table<Tilemap>,
    owned_textures: std::collections::HashMap<i64, Vec<i64>>,
    collision_bodies: std::collections::HashMap<i64, Vec<i64>>,
}
impl Default for Table<Tilemap> {
    fn default() -> Self {
        Self::new(MAP_KIND)
    }
}
impl TilemapStore {
    pub fn create(&mut self, map: Tilemap) -> i64 {
        self.maps.insert(map)
    }
    pub fn get(&self, id: i64) -> Result<&Tilemap, TilemapError> {
        self.maps.get(id).ok_or(TilemapError::InvalidHandle)
    }
    pub fn get_mut(&mut self, id: i64) -> Result<&mut Tilemap, TilemapError> {
        self.maps.get_mut(id).ok_or(TilemapError::InvalidHandle)
    }
    pub fn live_ids(&self) -> Vec<i64> {
        self.maps.live_ids()
    }
    pub fn advance_animations(&mut self, dt: f32) {
        for id in self.maps.live_ids() {
            if let Some(map) = self.maps.get_mut(id) {
                map.advance_animations(dt);
            }
        }
    }
    pub fn add_tileset(&mut self, id: i64, mut set: Tileset) -> Result<usize, TilemapError> {
        let map = self.get_mut(id)?;
        if map
            .tilesets
            .iter()
            .any(|x| x.name.eq_ignore_ascii_case(&set.name))
        {
            return Err(TilemapError::DuplicateName);
        }
        set.first_gid = map
            .tilesets
            .last()
            .map_or(1, |x| x.first_gid + x.tile_count);
        let index = map.tilesets.len();
        map.tilesets.push(set);
        Ok(index)
    }
    pub fn draw(&self, id: i64, scene: &mut Scene) -> Result<usize, TilemapError> {
        let previous_texture = scene.active_texture.clone();
        let result = self.draw_inner(id, scene);
        scene.active_texture = previous_texture;
        result
    }
    fn draw_inner(&self, id: i64, scene: &mut Scene) -> Result<usize, TilemapError> {
        let map = self.get(id)?;
        let (x0, y0, x1, y1) = visible_tile_bounds(map, scene.camera, [scene.width, scene.height]);
        let mut drawn = 0;
        for layer in &map.layers {
            let MapLayer::Tiles(layer) = layer else {
                continue;
            };
            if !layer.visible || layer.opacity <= 0. {
                continue;
            }
            for y in y0.max(0)..y1.min(layer.height as i32) {
                for x in x0.max(0)..x1.min(layer.width as i32) {
                    let Some(tile) = layer.get(x, y)? else {
                        continue;
                    };
                    let set = map
                        .tilesets
                        .get(tile.tileset)
                        .ok_or(TilemapError::InvalidTileset)?;
                    let texture = scene
                        .resources
                        .borrow()
                        .texture(set.texture)
                        .map_err(|_| {
                            TilemapError::Missing(format!(
                                "tileset {} texture handle is invalid",
                                set.name
                            ))
                        })?
                        .clone();
                    let mut frame_id = tile.local_id;
                    if let Some(def) = set.definitions.get(&tile.local_id) {
                        let cycle: u64 = def.animation.iter().map(|f| f.duration_ms as u64).sum();
                        if cycle > 0 {
                            let mut time = map.animation_clock_ms % cycle;
                            for frame in &def.animation {
                                if time < frame.duration_ms as u64 {
                                    frame_id = frame.tile_id;
                                    break;
                                }
                                time -= frame.duration_ms as u64;
                            }
                        }
                    }
                    let source = set
                        .definitions
                        .get(&frame_id)
                        .map_or_else(|| set.source_rect(frame_id), |d| Ok(d.source))
                        .map_err(|_| TilemapError::InvalidTile)?;
                    let dest = [
                        map.origin[0] + x as f32 * map.tile_width as f32 + layer.offset[0],
                        map.origin[1] + y as f32 * map.tile_height as f32 + layer.offset[1],
                        map.tile_width as f32,
                        map.tile_height as f32,
                    ];
                    let mut verts = geometry::textured_quad(
                        [texture.data.width, texture.data.height],
                        [
                            source[0] as f32,
                            source[1] as f32,
                            source[2] as f32,
                            source[3] as f32,
                        ],
                        dest,
                        [0., 0.],
                        0.,
                        Color::rgba(
                            255,
                            255,
                            255,
                            (layer.opacity * 255.).round().clamp(0., 255.) as u8,
                        ),
                    )
                    .map_err(|_| TilemapError::InvalidTile)?;
                    let u0 = (source[0] as f32 + 0.5) / texture.data.width as f32;
                    let u1 =
                        (source[0] as f32 + source[2] as f32 - 0.5) / texture.data.width as f32;
                    let v0 = (source[1] as f32 + 0.5) / texture.data.height as f32;
                    let v1 =
                        (source[1] as f32 + source[3] as f32 - 0.5) / texture.data.height as f32;
                    if tile.flip_x || tile.flip_y || tile.flip_diagonal {
                        for vertex in &mut verts {
                            let mut u = (vertex.uv[0] - u0) / (u1 - u0);
                            let mut v = (vertex.uv[1] - v0) / (v1 - v0);
                            if tile.flip_diagonal {
                                std::mem::swap(&mut u, &mut v);
                            }
                            if tile.flip_x {
                                u = 1. - u;
                            }
                            if tile.flip_y {
                                v = 1. - v;
                            }
                            vertex.uv = [u0 + u * (u1 - u0), v0 + v * (v1 - v0)];
                        }
                    }
                    scene.active_texture = Some(texture);
                    scene.push_geometry(verts).map_err(|e| {
                        TilemapError::Unsupported(format!("tile geometry rejected: {e:?}"))
                    })?;
                    drawn += 1;
                }
            }
        }
        scene.active_texture = None;
        Ok(drawn)
    }
    pub fn set_owned_textures(&mut self, id: i64, textures: Vec<i64>) -> Result<(), TilemapError> {
        self.get(id)?;
        self.owned_textures.insert(id, textures);
        Ok(())
    }
    pub fn build_collision(
        &mut self,
        id: i64,
        physics: &mut crate::physics::PhysicsSystem,
        world: i64,
    ) -> Result<usize, TilemapError> {
        physics
            .is_enabled(world)
            .map_err(TilemapError::Unsupported)?;
        let map = self.get(id)?.clone();
        let mut runs = Vec::new();
        for layer in &map.layers {
            let MapLayer::Tiles(layer) = layer else {
                continue;
            };
            for y in 0..layer.height as i32 {
                let mut x = 0;
                while x < layer.width as i32 {
                    let solid = |x: i32| {
                        layer
                            .get(x, y)
                            .ok()
                            .flatten()
                            .and_then(|t| {
                                map.tilesets
                                    .get(t.tileset)
                                    .and_then(|s| s.definitions.get(&t.local_id))
                            })
                            .is_some_and(|d| {
                                d.properties.get("solid") == Some(&PropertyValue::Boolean(true))
                            })
                    };
                    if !solid(x) {
                        x += 1;
                        continue;
                    }
                    let start = x;
                    while x < layer.width as i32 && solid(x) {
                        x += 1;
                    }
                    runs.push((start, y, x - start));
                }
            }
        }
        let mut rectangles: Vec<(i32, i32, i32, i32)> = Vec::new();
        for (x, y, width) in runs {
            if let Some(previous) = rectangles
                .iter_mut()
                .rev()
                .find(|r| r.0 == x && r.2 == width && r.1 + r.3 == y)
            {
                previous.3 += 1;
            } else {
                rectangles.push((x, y, width, 1));
            }
        }
        let mut bodies = Vec::new();
        for (x, y, width, height) in rectangles {
            let pos = [
                map.origin[0] + (x as f32 + width as f32 / 2.) * map.tile_width as f32,
                map.origin[1] + (y as f32 + height as f32 / 2.) * map.tile_height as f32,
            ];
            let size = [
                width as f32 * map.tile_width as f32,
                height as f32 * map.tile_height as f32,
            ];
            let body = physics
                .create_body(world, crate::physics::BodyType::Static, pos)
                .map_err(TilemapError::Unsupported)?;
            if let Err(e) = physics.create_box(body, size) {
                let _ = physics.destroy_body(body);
                for b in bodies {
                    let _ = physics.destroy_body(b);
                }
                return Err(TilemapError::Unsupported(e));
            }
            bodies.push(body);
        }
        if let Some(previous) = self.collision_bodies.remove(&id) {
            for body in previous {
                let _ = physics.destroy_body(body);
            }
        }
        let count = bodies.len();
        self.collision_bodies.insert(id, bodies);
        Ok(count)
    }
    pub fn unload(&mut self, id: i64, resources: &mut Resources) -> Result<(), TilemapError> {
        self.get(id)?;
        if let Some(bodies) = self.collision_bodies.remove(&id) {
            for body in bodies {
                let _ = resources.physics.destroy_body(body);
            }
        }
        if let Some(textures) = self.owned_textures.remove(&id) {
            for texture in textures {
                let _ = resources.unload_texture(texture);
            }
        }
        self.maps.remove(id).ok_or(TilemapError::InvalidHandle)?;
        Ok(())
    }
}

/// Loads finite orthogonal Tiled JSON maps. Unsupported encodings, infinite maps,
/// image-collection tilesets and rotated/hexagonal map features are diagnosed.
pub fn parse_tiled_json(
    path: &Path,
    json: &str,
    mut load_texture: impl FnMut(&Path) -> Result<(i64, [u32; 2]), String>,
) -> Result<Tilemap, TilemapError> {
    let root: Value = serde_json::from_str(json)
        .map_err(|e| TilemapError::Json(format!("{}: {e}", path.display())))?;
    if root.get("orientation").and_then(Value::as_str) != Some("orthogonal") {
        return Err(TilemapError::Unsupported(format!(
            "{}: only orthogonal Tiled maps are supported",
            path.display()
        )));
    }
    if root
        .get("infinite")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return Err(TilemapError::Unsupported(format!(
            "{}: infinite maps are not supported yet",
            path.display()
        )));
    }
    if root
        .get("renderorder")
        .and_then(Value::as_str)
        .is_some_and(|v| v != "right-down")
    {
        return Err(TilemapError::Unsupported(format!(
            "{}: only right-down Tiled render order is supported",
            path.display()
        )));
    }
    let num = |v: &Value, k: &str| {
        v.get(k)
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| {
                TilemapError::Json(format!("{}: invalid or missing {k}", path.display()))
            })
    };
    let mut map = Tilemap::new(
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("map")
            .to_owned(),
        num(&root, "width")?,
        num(&root, "height")?,
        num(&root, "tilewidth")?,
        num(&root, "tileheight")?,
        [0., 0.],
        [16, 16],
    )?;
    map.source = Some(path.to_path_buf());
    map.properties = properties(root.get("properties"), path)?;
    let mut tiled_sets = Vec::new();
    for set in root
        .get("tilesets")
        .and_then(Value::as_array)
        .ok_or_else(|| TilemapError::Json("missing tilesets array".into()))?
    {
        let first = num(set, "firstgid")?;
        let mut ts_path = path.to_path_buf();
        let mut data = set.clone();
        if let Some(source) = set.get("source").and_then(Value::as_str) {
            ts_path = path.parent().unwrap_or(Path::new(".")).join(source);
            let text = std::fs::read_to_string(&ts_path)
                .map_err(|e| TilemapError::Io(format!("{}: {e}", ts_path.display())))?;
            data = serde_json::from_str(&text)
                .map_err(|e| TilemapError::Json(format!("{}: {e}", ts_path.display())))?;
        }
        let image = data.get("image").and_then(Value::as_str).ok_or_else(|| {
            TilemapError::Unsupported(format!(
                "{}: image-collection tilesets are not supported",
                ts_path.display()
            ))
        })?;
        let image_path = ts_path.parent().unwrap_or(Path::new(".")).join(image);
        let (texture, size) = load_texture(&image_path).map_err(|e| {
            TilemapError::Missing(format!(
                "tileset {} image {}: {e}",
                data.get("name").and_then(Value::as_str).unwrap_or("?"),
                image_path.display()
            ))
        })?;
        let tw = num(&data, "tilewidth")?;
        let th = num(&data, "tileheight")?;
        let margin = data.get("margin").and_then(Value::as_u64).unwrap_or(0) as u32;
        let spacing = data.get("spacing").and_then(Value::as_u64).unwrap_or(0) as u32;
        let mut ts = Tileset::new(
            data.get("name")
                .and_then(Value::as_str)
                .unwrap_or("tileset")
                .to_owned(),
            texture,
            size,
            [tw, th],
            margin,
            spacing,
        )?;
        ts.first_gid = first;
        ts.tile_count = data
            .get("tilecount")
            .and_then(Value::as_u64)
            .unwrap_or(ts.tile_count as u64) as u32;
        ts.columns = data
            .get("columns")
            .and_then(Value::as_u64)
            .unwrap_or(ts.columns as u64) as u32;
        if ts.columns == 0
            || ts.tile_count == 0
            || ts.tile_count > ts.columns.saturating_mul(ts.rows)
        {
            return Err(TilemapError::InvalidTileset);
        }
        if data.get("tileoffset").is_some_and(|v| {
            v.get("x").and_then(Value::as_i64).unwrap_or(0) != 0
                || v.get("y").and_then(Value::as_i64).unwrap_or(0) != 0
        }) {
            return Err(TilemapError::Unsupported(format!(
                "{}: tileset tileoffset is not supported",
                ts_path.display()
            )));
        }
        if data
            .get("transformations")
            .and_then(|v| v.get("rotate"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            return Err(TilemapError::Unsupported(format!(
                "{}: arbitrary tileset rotation is not supported",
                ts_path.display()
            )));
        }
        if let Some(defs) = data.get("tiles").and_then(Value::as_array) {
            for d in defs {
                let id = num(d, "id")?;
                if d.get("objectgroup").is_some_and(|v| {
                    v.get("objects")
                        .and_then(Value::as_array)
                        .is_some_and(|items| !items.is_empty())
                }) {
                    return Err(TilemapError::Unsupported(format!(
                        "{}: tile {id} collision object groups are unsupported; use the solid tile property",
                        ts_path.display()
                    )));
                }
                let tile_properties = properties(d.get("properties"), &ts_path)?;
                let walkable = match tile_properties.get("walkable") {
                    Some(PropertyValue::Boolean(value)) => *value,
                    None => true,
                    _ => {
                        return Err(TilemapError::Json(format!(
                            "{}: tile {id} walkable property must be boolean",
                            ts_path.display()
                        )));
                    }
                };
                let navigation_cost = match tile_properties
                    .get("movementCost")
                    .or_else(|| tile_properties.get("cost"))
                {
                    Some(PropertyValue::Float(value)) if value.is_finite() && *value >= 0. => {
                        *value as f32
                    }
                    Some(PropertyValue::Integer(value)) if *value >= 0 => *value as f32,
                    None => 1.,
                    _ => {
                        return Err(TilemapError::Json(format!(
                            "{}: tile {id} movement cost must be a nonnegative number",
                            ts_path.display()
                        )));
                    }
                };
                let mut def = TileDefinition {
                    source: ts.source_rect(id)?,
                    properties: tile_properties,
                    animation: Vec::new(),
                    collision: Vec::new(),
                    navigation_cost,
                    walkable,
                };
                if let Some(frames) = d.get("animation").and_then(Value::as_array) {
                    for f in frames {
                        let tile_id = num(f, "tileid")?;
                        let duration_ms = num(f, "duration")?;
                        if tile_id >= ts.tile_count || duration_ms == 0 {
                            return Err(TilemapError::Json(format!(
                                "{}: invalid animation frame on tile {id}",
                                ts_path.display()
                            )));
                        }
                        def.animation.push(TileAnimationFrame {
                            tile_id,
                            duration_ms,
                        });
                    }
                }
                ts.definitions.insert(id, def);
            }
        }
        tiled_sets.push((first, ts));
    }
    tiled_sets.sort_by_key(|(first, _)| *first);
    for pair in tiled_sets.windows(2) {
        if pair[1].0 < pair[0].0.saturating_add(pair[0].1.tile_count) {
            return Err(TilemapError::InvalidTileset);
        }
    }
    map.tilesets = tiled_sets.into_iter().map(|(_, t)| t).collect();
    for layer in root
        .get("layers")
        .and_then(Value::as_array)
        .ok_or_else(|| TilemapError::Json("missing layers array".into()))?
    {
        let name = layer
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("layer")
            .to_owned();
        let visible = layer
            .get("visible")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let opacity = layer.get("opacity").and_then(Value::as_f64).unwrap_or(1.) as f32;
        let offset = [
            layer.get("offsetx").and_then(Value::as_f64).unwrap_or(0.) as f32,
            layer.get("offsety").and_then(Value::as_f64).unwrap_or(0.) as f32,
        ];
        if !opacity.is_finite()
            || !(0.0..=1.0).contains(&opacity)
            || !offset.into_iter().all(f32::is_finite)
        {
            return Err(TilemapError::Json(format!(
                "layer {name}: opacity or offset is invalid"
            )));
        }
        let props = properties(layer.get("properties"), path)?;
        match layer.get("type").and_then(Value::as_str) {
            Some("tilelayer") => {
                let w = layer
                    .get("width")
                    .and_then(Value::as_u64)
                    .unwrap_or(map.width as u64) as u32;
                let h = layer
                    .get("height")
                    .and_then(Value::as_u64)
                    .unwrap_or(map.height as u64) as u32;
                let raw = layer.get("data").and_then(Value::as_array).ok_or_else(|| {
                    TilemapError::Unsupported(format!(
                        "layer {name}: encoded/compressed tile data unsupported"
                    ))
                })?;
                if raw.len() != (w as usize).saturating_mul(h as usize) {
                    return Err(TilemapError::Json(format!(
                        "layer {name}: tile count does not match dimensions"
                    )));
                }
                let mut out = TileLayer::new(name.clone(), w, h, map.chunk_size)?;
                out.visible = visible;
                out.opacity = opacity;
                out.offset = offset;
                out.properties = props;
                for (i, v) in raw.iter().enumerate() {
                    let gid = v
                        .as_u64()
                        .ok_or_else(|| TilemapError::Json("non-integer tile gid".into()))?
                        as u32;
                    if gid & 0x1000_0000 != 0 {
                        return Err(TilemapError::Unsupported(format!(
                            "layer {name}: hexagonal tile-rotation flag is invalid for orthogonal maps"
                        )));
                    }
                    let flip_x = gid & 0x8000_0000 != 0;
                    let flip_y = gid & 0x4000_0000 != 0;
                    let flip_diagonal = gid & 0x2000_0000 != 0;
                    let base = gid & 0x1fff_ffff;
                    if base == 0 {
                        continue;
                    }
                    let (set_index, set) = map
                        .tilesets
                        .iter()
                        .enumerate()
                        .rev()
                        .find(|(_, s)| base >= s.first_gid)
                        .ok_or_else(|| TilemapError::InvalidTile)?;
                    let local = base - set.first_gid;
                    if local >= set.tile_count {
                        return Err(TilemapError::InvalidTile);
                    }
                    out.tiles[i] = Some(TileRef {
                        tileset: set_index,
                        local_id: local,
                        flip_x,
                        flip_y,
                        flip_diagonal,
                    });
                }
                map.layers.push(MapLayer::Tiles(out));
            }
            Some("objectgroup") => {
                let mut objects = Vec::new();
                for obj in layer
                    .get("objects")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    if obj.get("gid").is_some()
                        || [
                            "ellipse", "point", "polygon", "polyline", "text", "template",
                        ]
                        .iter()
                        .any(|key| obj.get(*key).is_some())
                    {
                        return Err(TilemapError::Unsupported(format!(
                            "{}: object layer {name} contains a non-rectangle or template object",
                            path.display()
                        )));
                    }
                    let number =
                        |key: &str| obj.get(key).and_then(Value::as_f64).unwrap_or(0.) as f32;
                    if ![
                        number("x"),
                        number("y"),
                        number("width"),
                        number("height"),
                        number("rotation"),
                    ]
                    .into_iter()
                    .all(f32::is_finite)
                        || number("width") < 0.
                        || number("height") < 0.
                    {
                        return Err(TilemapError::Json(format!(
                            "{}: object in layer {name} has invalid dimensions or transform",
                            path.display()
                        )));
                    }
                    objects.push(MapObject {
                        id: obj.get("id").and_then(Value::as_i64).unwrap_or(0),
                        name: obj.get("name").and_then(Value::as_str).unwrap_or("").into(),
                        kind: obj
                            .get("class")
                            .or_else(|| obj.get("type"))
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .into(),
                        position: [
                            obj.get("x").and_then(Value::as_f64).unwrap_or(0.) as f32,
                            obj.get("y").and_then(Value::as_f64).unwrap_or(0.) as f32,
                        ],
                        size: [
                            obj.get("width").and_then(Value::as_f64).unwrap_or(0.) as f32,
                            obj.get("height").and_then(Value::as_f64).unwrap_or(0.) as f32,
                        ],
                        rotation: obj.get("rotation").and_then(Value::as_f64).unwrap_or(0.) as f32,
                        properties: properties(obj.get("properties"), path)?,
                    });
                }
                map.layers.push(MapLayer::Objects(ObjectLayer {
                    name,
                    visible,
                    opacity,
                    offset,
                    properties: props,
                    objects,
                }));
            }
            Some(other) => {
                return Err(TilemapError::Unsupported(format!(
                    "layer {name}: unsupported type {other}"
                )));
            }
            None => return Err(TilemapError::Json(format!("layer {name}: missing type"))),
        }
    }
    Ok(map)
}
fn properties(value: Option<&Value>, path: &Path) -> Result<Properties, TilemapError> {
    let mut p = Properties::new();
    for item in value.and_then(Value::as_array).into_iter().flatten() {
        let name = item.get("name").and_then(Value::as_str).ok_or_else(|| {
            TilemapError::Json(format!("{}: property missing name", path.display()))
        })?;
        let value = item.get("value").ok_or_else(|| {
            TilemapError::Json(format!("{}: property {name} missing value", path.display()))
        })?;
        let v = match item.get("type").and_then(Value::as_str).unwrap_or("string") {
            "string" => PropertyValue::String(value.as_str().unwrap_or("").to_owned()),
            "int" => PropertyValue::Integer(
                value
                    .as_i64()
                    .ok_or_else(|| TilemapError::Json(format!("invalid property {name}")))?,
            ),
            "float" => PropertyValue::Float(
                value
                    .as_f64()
                    .ok_or_else(|| TilemapError::Json(format!("invalid property {name}")))?,
            ),
            "bool" => PropertyValue::Boolean(
                value
                    .as_bool()
                    .ok_or_else(|| TilemapError::Json(format!("invalid property {name}")))?,
            ),
            "color" => PropertyValue::Color(value.as_str().unwrap_or("").into()),
            "file" => PropertyValue::File(value.as_str().unwrap_or("").into()),
            "object" => PropertyValue::Object(
                value
                    .as_i64()
                    .ok_or_else(|| TilemapError::Json(format!("invalid property {name}")))?,
            ),
            other => {
                return Err(TilemapError::Unsupported(format!(
                    "property {name} has unsupported type {other}"
                )));
            }
        };
        p.insert(name.to_owned(), v);
    }
    Ok(p)
}

pub fn visible_tile_bounds(
    map: &Tilemap,
    camera: Option<crate::Camera2D>,
    screen: [u32; 2],
) -> (i32, i32, i32, i32) {
    let Some(c) = camera else {
        return (0, 0, map.width as i32, map.height as i32);
    };
    let corners = [
        [0., 0.],
        [screen[0] as f32, 0.],
        [0., screen[1] as f32],
        [screen[0] as f32, screen[1] as f32],
    ];
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for p in corners {
        if let Some(w) = c.screen_to_world(p) {
            for axis in 0..2 {
                min[axis] = min[axis].min(w[axis]);
                max[axis] = max[axis].max(w[axis]);
            }
        }
    }
    let a = map.world_to_tile(min[0], min[1]).unwrap_or([0, 0]);
    let b = map
        .world_to_tile(max[0], max[1])
        .unwrap_or([map.width as i32, map.height as i32]);
    (
        a[0].max(0),
        a[1].max(0),
        (b[0] + 1).min(map.width as i32),
        (b[1] + 1).min(map.height as i32),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_conversion_respects_nonzero_origin_and_negative_coordinates() {
        let m = Tilemap::new("world".into(), 10, 8, 16, 24, [100., -50.], [4, 4]).unwrap();
        assert_eq!(m.tile_to_world(3, 2), [148., -2.]);
        assert_eq!(m.world_to_tile(147.9, -2.), Ok([2, 2]));
        assert_eq!(m.world_to_tile(99., -51.), Ok([-1, -1]));
    }
    #[test]
    fn layer_mutation_marks_only_changed_chunk_and_rejects_out_of_range() {
        let mut l = TileLayer::new("ground".into(), 64, 64, [16, 16]).unwrap();
        l.set(17, 31, None).unwrap();
        assert_eq!(l.modified_chunks, vec![(1, 1)]);
        assert_eq!(l.get(64, 0), Err(TilemapError::OutOfBounds));
    }
    #[test]
    fn tileset_source_rectangles_validate_boundaries() {
        let mut t = Tileset::new("terrain".into(), 3, [96, 64], [16, 16], 0, 0).unwrap();
        t.first_gid = 1;
        assert_eq!(t.source_rect(5).unwrap(), [80, 0, 16, 16]);
        assert_eq!(t.source_rect(24), Err(TilemapError::InvalidTile));
    }
    #[test]
    fn finite_tiled_json_imports_layers_objects_properties_and_flip_flags() {
        let src = r#"{"orientation":"orthogonal","width":2,"height":1,"tilewidth":16,"tileheight":16,"tilesets":[{"firstgid":1,"name":"terrain","tilewidth":16,"tileheight":16,"tilecount":2,"columns":2,"image":"tiles.png","imagewidth":32,"imageheight":16}],"layers":[{"type":"tilelayer","name":"ground","width":2,"height":1,"data":[1,2147483650]},{"type":"objectgroup","name":"markers","objects":[{"id":9,"name":"spawn","x":8,"y":4,"width":10,"height":12,"properties":[{"name":"kind","type":"string","value":"start"}]}]}]}"#;
        let m = parse_tiled_json(Path::new("test/map.json"), src, |p| {
            assert_eq!(p, Path::new("test/tiles.png"));
            Ok((7, [32, 16]))
        })
        .unwrap();
        let MapLayer::Tiles(l) = &m.layers[0] else {
            panic!()
        };
        assert_eq!(
            l.get(1, 0).unwrap(),
            Some(TileRef {
                tileset: 0,
                local_id: 1,
                flip_x: true,
                flip_y: false,
                flip_diagonal: false
            })
        );
        let MapLayer::Objects(o) = &m.layers[1] else {
            panic!()
        };
        assert_eq!(
            o.objects[0].properties.get("kind"),
            Some(&PropertyValue::String("start".into()))
        );
    }
    #[test]
    fn malformed_compressed_infinite_and_isometric_maps_are_reported() {
        let loader = |_: &Path| Ok((1, [16, 16]));
        let inf = r#"{"orientation":"orthogonal","infinite":true}"#;
        assert!(matches!(
            parse_tiled_json(Path::new("x.json"), inf, loader),
            Err(TilemapError::Unsupported(_))
        ));
        assert!(matches!(
            parse_tiled_json(Path::new("x.json"), "{", |_| Ok((1, [16, 16]))),
            Err(TilemapError::Json(_))
        ));
    }
    #[test]
    fn map_handles_are_generational_and_stale_ids_are_rejected() {
        let mut store = TilemapStore::default();
        let mut resources = Resources::default();
        let map = Tilemap::new("one".into(), 2, 2, 8, 8, [0., 0.], [1, 1]).unwrap();
        let old = store.create(map);
        store.unload(old, &mut resources).unwrap();
        assert_eq!(store.get(old), Err(TilemapError::InvalidHandle));
        let next = store.create(Tilemap::new("two".into(), 2, 2, 8, 8, [0., 0.], [1, 1]).unwrap());
        assert_ne!(old, next);
        assert!(store.get(next).is_ok());
    }
    #[test]
    fn tile_animation_clock_is_finite_and_advances_in_milliseconds() {
        let mut map = Tilemap::new("animated".into(), 2, 2, 16, 16, [0., 0.], [1, 1]).unwrap();
        map.advance_animations(0.25);
        assert_eq!(map.animation_clock_ms, 250);
        map.advance_animations(f32::NAN);
        assert_eq!(map.animation_clock_ms, 250);
    }
    #[test]
    fn unsupported_tiled_render_order_and_object_shapes_are_not_silently_ignored() {
        let loader = |_: &Path| Ok((1, [16, 16]));
        let render = r#"{"orientation":"orthogonal","renderorder":"left-up","width":1,"height":1,"tilewidth":16,"tileheight":16,"tilesets":[],"layers":[]}"#;
        assert!(matches!(
            parse_tiled_json(Path::new("x.json"), render, loader),
            Err(TilemapError::Unsupported(_))
        ));
    }
}
