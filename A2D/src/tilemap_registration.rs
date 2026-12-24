//! Algo API for optional tilemaps. Drawing uses the shared ordered Scene batches.
use crate::{
    application::SharedScene,
    images::Resources,
    tilemap::{MapLayer, PropertyValue, TileRef, Tilemap, TilemapError, Tileset},
};
use algo::{
    NativeRegistry,
    interpreter::{StructValue, Value},
    types::{DeclaredType, SimpleType},
};
use std::{collections::HashMap, path::Path};
fn ty(s: &str) -> DeclaredType {
    DeclaredType::Struct(s.into())
}
fn simple(s: SimpleType) -> DeclaredType {
    DeclaredType::Simple(s)
}
fn err(e: TilemapError, span: algo::lexer::Span) -> algo::Diagnostic {
    algo::Diagnostic::runtime(format!("A2D tilemap: {e:?}"), span)
}
fn h(a: &[Value], i: usize, k: &str, span: algo::lexer::Span) -> Result<i64, algo::Diagnostic> {
    if let Some(Value::Struct(v)) = a.get(i) {
        if v.type_name.eq_ignore_ascii_case(k) {
            if let Some(Value::Integer(id)) = v.fields.get("id") {
                return Ok(*id);
            }
        }
    }
    Err(algo::Diagnostic::runtime(
        format!("expected {k} handle"),
        span,
    ))
}
fn int(a: &[Value], i: usize, span: algo::lexer::Span) -> Result<i64, algo::Diagnostic> {
    match a.get(i) {
        Some(Value::Integer(v)) => Ok(*v),
        _ => Err(algo::Diagnostic::runtime("expected integer", span)),
    }
}
fn real(a: &[Value], i: usize, span: algo::lexer::Span) -> Result<f32, algo::Diagnostic> {
    match a.get(i) {
        Some(Value::Real(v)) if v.is_finite() && (*v as f32).is_finite() => Ok(*v as f32),
        Some(Value::Integer(v)) if (*v as f32).is_finite() => Ok(*v as f32),
        _ => Err(algo::Diagnostic::runtime("expected finite number", span)),
    }
}
fn text(a: &[Value], i: usize, span: algo::lexer::Span) -> Result<String, algo::Diagnostic> {
    match a.get(i) {
        Some(Value::String(v)) => Ok(v.clone()),
        _ => Err(algo::Diagnostic::runtime("expected string", span)),
    }
}
fn boolean(a: &[Value], i: usize, span: algo::lexer::Span) -> Result<bool, algo::Diagnostic> {
    match a.get(i) {
        Some(Value::Boolean(v)) => Ok(*v),
        _ => Err(algo::Diagnostic::runtime("expected boolean", span)),
    }
}
fn vec2(a: &[Value], i: usize, span: algo::lexer::Span) -> Result<[f32; 2], algo::Diagnostic> {
    let Some(Value::Struct(v)) = a.get(i) else {
        return Err(algo::Diagnostic::runtime("expected Vector2", span));
    };
    let get = |k: &str| match v.fields.get(k) {
        Some(Value::Real(x)) if x.is_finite() => Some(*x as f32),
        Some(Value::Integer(x)) => Some(*x as f32),
        _ => None,
    };
    Ok([
        get("x").ok_or_else(|| algo::Diagnostic::runtime("invalid Vector2.x", span))?,
        get("y").ok_or_else(|| algo::Diagnostic::runtime("invalid Vector2.y", span))?,
    ])
}
fn handle_value(k: &str, id: i64) -> Value {
    Value::Struct(StructValue {
        type_name: k.into(),
        fields: HashMap::from([("id".into(), Value::Integer(id))]),
    })
}
fn vector(v: [f32; 2]) -> Value {
    Value::Struct(StructValue {
        type_name: "Vector2".into(),
        fields: HashMap::from([
            ("x".into(), Value::Real(v[0] as f64)),
            ("y".into(), Value::Real(v[1] as f64)),
        ]),
    })
}
fn bind(
    registry: &mut NativeRegistry,
    name: &str,
    args: Vec<DeclaredType>,
    ret: Option<DeclaredType>,
    callback: impl for<'a> Fn(
        &mut algo::NativeContext<'a>,
        &[Value],
        algo::lexer::Span,
    ) -> Result<Value, algo::Diagnostic>
    + 'static,
) -> Result<(), String> {
    registry.register_typed(name, args, ret, callback)
}
pub fn register_tilemap_natives(
    reg: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let s = scene.clone();
    bind(
        reg,
        "CreateTilemap",
        vec![
            simple(SimpleType::String),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            ty("Vector2"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
        ],
        Some(ty("Tilemap")),
        move |_, a, sp| {
            let name = text(a, 0, sp)?;
            let (w, hg, tw, th, cw, ch) = (
                int(a, 1, sp)?,
                int(a, 2, sp)?,
                int(a, 3, sp)?,
                int(a, 4, sp)?,
                int(a, 6, sp)?,
                int(a, 7, sp)?,
            );
            if [w, hg, tw, th, cw, ch]
                .iter()
                .any(|n| *n <= 0 || *n > u32::MAX as i64)
            {
                return Err(algo::Diagnostic::runtime(
                    "tilemap and chunk dimensions must be positive 32-bit integers",
                    sp,
                ));
            }
            let m = Tilemap::new(
                name,
                w as u32,
                hg as u32,
                tw as u32,
                th as u32,
                vec2(a, 5, sp)?,
                [cw as u32, ch as u32],
            )
            .map_err(|e| err(e, sp))?;
            let id = s.borrow().resources.borrow_mut().tilemaps.create(m);
            Ok(handle_value("Tilemap", id))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "LoadTilemap",
        vec![simple(SimpleType::String)],
        Some(ty("Tilemap")),
        move |ctx, a, sp| {
            let raw = text(a, 0, sp)?;
            let path = Path::new(&raw);
            let path = if path.is_absolute() {
                path.to_path_buf()
            } else {
                ctx.working_directory().join(path)
            };
            let json = std::fs::read_to_string(&path).map_err(|e| {
                algo::Diagnostic::runtime(
                    format!("A2D tilemap: cannot read {}: {e}", path.display()),
                    sp,
                )
            })?;
            let mut loaded = Vec::new();
            let parsed = crate::tilemap::parse_tiled_json(&path, &json, |img| {
                let scene_ref = s.borrow();
                let mut r = scene_ref.resources.borrow_mut();
                let id = r.load_texture(img).map_err(|e| format!("{e:?}"))?;
                let t = r.texture(id).map_err(|e| format!("{e:?}"))?;
                loaded.push(id);
                Ok((id, [t.data.width, t.data.height]))
            });
            let map = match parsed {
                Ok(m) => m,
                Err(e) => {
                    for id in loaded {
                        let _ = s.borrow().resources.borrow_mut().unload_texture(id);
                    }
                    return Err(err(e, sp));
                }
            };
            let scene_ref = s.borrow();
            let mut r = scene_ref.resources.borrow_mut();
            let id = r.tilemaps.create(map);
            r.tilemaps
                .set_owned_textures(id, loaded)
                .map_err(|e| err(e, sp))?;
            Ok(handle_value("Tilemap", id))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "UnloadTilemap",
        vec![ty("Tilemap")],
        None,
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let scene_ref = s.borrow();
            let mut resources = scene_ref.resources.borrow_mut();
            let mut tilemaps = std::mem::take(&mut resources.tilemaps);
            let result = tilemaps.unload(id, &mut resources);
            resources.tilemaps = tilemaps;
            result.map_err(|e| err(e, sp))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "AddTilemapTileset",
        vec![
            ty("Tilemap"),
            simple(SimpleType::String),
            ty("Texture"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
        ],
        Some(simple(SimpleType::Integer)),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let name = text(a, 1, sp)?;
            let texture = h(a, 2, "Texture", sp)?;
            let (tw, th, margin, spacing) = (
                int(a, 3, sp)?,
                int(a, 4, sp)?,
                int(a, 5, sp)?,
                int(a, 6, sp)?,
            );
            if [tw, th].iter().any(|v| *v <= 0) || [margin, spacing].iter().any(|v| *v < 0) {
                return Err(algo::Diagnostic::runtime(
                    "invalid tileset dimensions, margin, or spacing",
                    sp,
                ));
            }
            let shared = s.borrow();
            let mut r = shared.resources.borrow_mut();
            let tex = r.texture(texture).map_err(|e| {
                algo::Diagnostic::runtime(format!("invalid tileset texture: {e:?}"), sp)
            })?;
            let set = Tileset::new(
                name,
                texture,
                [tex.data.width, tex.data.height],
                [tw as u32, th as u32],
                margin as u32,
                spacing as u32,
            )
            .map_err(|e| err(e, sp))?;
            let index = r.tilemaps.add_tileset(id, set).map_err(|e| err(e, sp))?;
            Ok(Value::Integer(index as i64))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "CreateTileLayer",
        vec![ty("Tilemap"), simple(SimpleType::String)],
        Some(simple(SimpleType::Integer)),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let name = text(a, 1, sp)?;
            let scene_ref = s.borrow();
            let mut r = scene_ref.resources.borrow_mut();
            let index = r
                .tilemaps
                .get_mut(id)
                .map_err(|e| err(e, sp))?
                .add_tile_layer(name)
                .map_err(|e| err(e, sp))?;
            Ok(Value::Integer(index as i64))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "SetMapTile",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
        ],
        None,
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let (li, x, y, si, ti) = (
                int(a, 1, sp)?,
                int(a, 2, sp)?,
                int(a, 3, sp)?,
                int(a, 4, sp)?,
                int(a, 5, sp)?,
            );
            let scene_ref = s.borrow();
            let mut r = scene_ref.resources.borrow_mut();
            let map = r.tilemaps.get_mut(id).map_err(|e| err(e, sp))?;
            let Some(MapLayer::Tiles(layer)) = map.layers.get_mut(
                usize::try_from(li)
                    .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
            ) else {
                return Err(algo::Diagnostic::runtime(
                    "tile layer index out of range",
                    sp,
                ));
            };
            let tile = if ti < 0 {
                None
            } else {
                if si < 0 || ti > u32::MAX as i64 {
                    return Err(algo::Diagnostic::runtime("invalid tileset or tile id", sp));
                }
                let set = map
                    .tilesets
                    .get(si as usize)
                    .ok_or_else(|| algo::Diagnostic::runtime("tileset index out of range", sp))?;
                if ti as u32 >= set.tile_count {
                    return Err(algo::Diagnostic::runtime("tile id out of range", sp));
                }
                Some(TileRef {
                    tileset: si as usize,
                    local_id: ti as u32,
                    flip_x: false,
                    flip_y: false,
                    flip_diagonal: false,
                })
            };
            layer
                .set(x as i32, y as i32, tile)
                .map_err(|e| err(e, sp))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "GetMapTile",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
        ],
        Some(simple(SimpleType::Integer)),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let (li, x, y) = (int(a, 1, sp)?, int(a, 2, sp)?, int(a, 3, sp)?);
            let r = s.borrow();
            let map = r.resources.borrow();
            let m = map.tilemaps.get(id).map_err(|e| err(e, sp))?;
            let Some(MapLayer::Tiles(l)) = m.layers.get(
                usize::try_from(li)
                    .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
            ) else {
                return Err(algo::Diagnostic::runtime(
                    "tile layer index out of range",
                    sp,
                ));
            };
            Ok(Value::Integer(
                l.get(x as i32, y as i32)
                    .map_err(|e| err(e, sp))?
                    .map_or(-1, |t| t.local_id as i64),
            ))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "DrawTilemap",
        vec![ty("Tilemap")],
        Some(simple(SimpleType::Integer)),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let mut sc = s.borrow_mut();
            let resources = sc.resources.clone();
            let tilemaps = {
                let mut r = resources.borrow_mut();
                std::mem::take(&mut r.tilemaps)
            };
            let result = tilemaps.draw(id, &mut sc).map_err(|e| err(e, sp));
            drop(sc);
            resources.borrow_mut().tilemaps = tilemaps;
            let drawn = result?;
            Ok(Value::Integer(drawn as i64))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "GetTilemapDimensions",
        vec![ty("Tilemap")],
        Some(ty("Vector2")),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let r = s.borrow();
            let res = r.resources.borrow();
            let m = res.tilemaps.get(id).map_err(|e| err(e, sp))?;
            Ok(vector([m.width as f32, m.height as f32]))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "TileToWorld",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
        ],
        Some(ty("Vector2")),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let x = int(a, 1, sp)? as i32;
            let y = int(a, 2, sp)? as i32;
            let r = s.borrow();
            let res = r.resources.borrow();
            Ok(vector(
                res.tilemaps
                    .get(id)
                    .map_err(|e| err(e, sp))?
                    .tile_to_world(x, y),
            ))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "WorldToTile",
        vec![ty("Tilemap"), ty("Vector2")],
        Some(ty("Vector2")),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let p = vec2(a, 1, sp)?;
            let r = s.borrow();
            let res = r.resources.borrow();
            let m = res.tilemaps.get(id).map_err(|e| err(e, sp))?;
            let t = m.world_to_tile(p[0], p[1]).map_err(|e| err(e, sp))?;
            Ok(vector([t[0] as f32, t[1] as f32]))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "SetTileLayerVisible",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Boolean),
        ],
        None,
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let i = int(a, 1, sp)?;
            let val = boolean(a, 2, sp)?;
            let scene_ref = s.borrow();
            let mut r = scene_ref.resources.borrow_mut();
            let m = r.tilemaps.get_mut(id).map_err(|e| err(e, sp))?;
            let Some(MapLayer::Tiles(l)) = m.layers.get_mut(
                usize::try_from(i)
                    .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
            ) else {
                return Err(algo::Diagnostic::runtime(
                    "tile layer index out of range",
                    sp,
                ));
            };
            l.visible = val;
            Ok(Value::Boolean(true))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "SetTileLayerOpacity",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Real),
        ],
        None,
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let i = int(a, 1, sp)?;
            let opacity = real(a, 2, sp)?;
            if !(0.0..=1.0).contains(&opacity) {
                return Err(algo::Diagnostic::runtime(
                    "layer opacity must be in [0,1]",
                    sp,
                ));
            }
            let scene_ref = s.borrow();
            let mut r = scene_ref.resources.borrow_mut();
            let m = r.tilemaps.get_mut(id).map_err(|e| err(e, sp))?;
            let Some(MapLayer::Tiles(l)) = m.layers.get_mut(
                usize::try_from(i)
                    .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
            ) else {
                return Err(algo::Diagnostic::runtime(
                    "tile layer index out of range",
                    sp,
                ));
            };
            l.opacity = opacity;
            Ok(Value::Boolean(true))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "SetTileLayerOffset",
        vec![ty("Tilemap"), simple(SimpleType::Integer), ty("Vector2")],
        None,
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let index = int(a, 1, sp)?;
            let offset = vec2(a, 2, sp)?;
            let scene_ref = s.borrow();
            let mut resources = scene_ref.resources.borrow_mut();
            let map = resources.tilemaps.get_mut(id).map_err(|e| err(e, sp))?;
            let Some(MapLayer::Tiles(layer)) = map.layers.get_mut(
                usize::try_from(index)
                    .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
            ) else {
                return Err(algo::Diagnostic::runtime(
                    "tile layer index out of range",
                    sp,
                ));
            };
            layer.offset = offset;
            Ok(Value::Boolean(true))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "MoveTilemapLayer",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
        ],
        None,
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let from = int(a, 1, sp)?;
            let to = int(a, 2, sp)?;
            let scene_ref = s.borrow();
            let mut resources = scene_ref.resources.borrow_mut();
            let map = resources.tilemaps.get_mut(id).map_err(|e| err(e, sp))?;
            let from = usize::try_from(from)
                .map_err(|_| algo::Diagnostic::runtime("invalid source layer index", sp))?;
            let to = usize::try_from(to)
                .map_err(|_| algo::Diagnostic::runtime("invalid destination layer index", sp))?;
            if from >= map.layers.len() || to >= map.layers.len() {
                return Err(algo::Diagnostic::runtime("layer index out of range", sp));
            }
            let layer = map.layers.remove(from);
            map.layers.insert(to, layer);
            Ok(Value::Boolean(true))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "SetTileNavigation",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::Boolean),
            simple(SimpleType::Real),
        ],
        None,
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let si = int(a, 1, sp)?;
            let ti = int(a, 2, sp)?;
            let walk = boolean(a, 3, sp)?;
            let cost = real(a, 4, sp)?;
            if cost < 0. {
                return Err(algo::Diagnostic::runtime(
                    "navigation cost cannot be negative",
                    sp,
                ));
            }
            let scene_ref = s.borrow();
            let mut r = scene_ref.resources.borrow_mut();
            let m = r.tilemaps.get_mut(id).map_err(|e| err(e, sp))?;
            let set = m
                .tilesets
                .get_mut(
                    usize::try_from(si)
                        .map_err(|_| algo::Diagnostic::runtime("invalid tileset index", sp))?,
                )
                .ok_or_else(|| algo::Diagnostic::runtime("tileset index out of range", sp))?;
            if ti < 0 {
                return Err(algo::Diagnostic::runtime("tile id cannot be negative", sp));
            }
            let source = set.source_rect(ti as u32).map_err(|e| err(e, sp))?;
            let d = set
                .definitions
                .entry(ti as u32)
                .or_insert(crate::tilemap::TileDefinition {
                    source,
                    properties: Default::default(),
                    animation: vec![],
                    collision: vec![],
                    navigation_cost: 1.,
                    walkable: true,
                });
            d.walkable = walk;
            d.navigation_cost = cost;
            Ok(Value::Boolean(true))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "GetTileNavigation",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
        ],
        Some(ty("Vector2")),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let si = int(a, 1, sp)?;
            let ti = int(a, 2, sp)?;
            let r = s.borrow();
            let rr = r.resources.borrow();
            let map = rr.tilemaps.get(id).map_err(|e| err(e, sp))?;
            let set = map
                .tilesets
                .get(
                    usize::try_from(si)
                        .map_err(|_| algo::Diagnostic::runtime("invalid tileset index", sp))?,
                )
                .ok_or_else(|| algo::Diagnostic::runtime("tileset index out of range", sp))?;
            let def = set.definitions.get(
                &u32::try_from(ti).map_err(|_| algo::Diagnostic::runtime("invalid tile id", sp))?,
            );
            Ok(vector([
                if def.is_some_and(|d| d.walkable) {
                    1.
                } else {
                    0.
                },
                def.map_or(1., |d| d.navigation_cost),
            ]))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "SetTileSolid",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::Boolean),
        ],
        None,
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let si = int(a, 1, sp)?;
            let ti = int(a, 2, sp)?;
            let solid = boolean(a, 3, sp)?;
            let scene_ref = s.borrow();
            let mut r = scene_ref.resources.borrow_mut();
            let m = r.tilemaps.get_mut(id).map_err(|e| err(e, sp))?;
            let set = m
                .tilesets
                .get_mut(
                    usize::try_from(si)
                        .map_err(|_| algo::Diagnostic::runtime("invalid tileset index", sp))?,
                )
                .ok_or_else(|| algo::Diagnostic::runtime("tileset index out of range", sp))?;
            if ti < 0 {
                return Err(algo::Diagnostic::runtime("tile id cannot be negative", sp));
            }
            let source = set.source_rect(ti as u32).map_err(|e| err(e, sp))?;
            let d = set
                .definitions
                .entry(ti as u32)
                .or_insert(crate::tilemap::TileDefinition {
                    source,
                    properties: Default::default(),
                    animation: vec![],
                    collision: vec![],
                    navigation_cost: 1.,
                    walkable: true,
                });
            d.properties
                .insert("solid".into(), PropertyValue::Boolean(solid));
            Ok(Value::Boolean(true))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "BuildTilemapCollision",
        vec![ty("Tilemap"), ty("PhysicsWorld")],
        Some(simple(SimpleType::Integer)),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let world = h(a, 1, "PhysicsWorld", sp)?;
            let scene_ref = s.borrow();
            let mut r = scene_ref.resources.borrow_mut();
            let Resources {
                tilemaps, physics, ..
            } = &mut *r;
            let n = tilemaps
                .build_collision(id, physics, world)
                .map_err(|e| err(e, sp))?;
            Ok(Value::Integer(n as i64))
        },
    )?;
    for (name, field) in [("GetTilemapLayerName", 0u8), ("GetTilemapLayerKind", 1u8)] {
        let s = scene.clone();
        bind(
            reg,
            name,
            vec![ty("Tilemap"), simple(SimpleType::Integer)],
            Some(simple(SimpleType::String)),
            move |_, a, sp| {
                let id = h(a, 0, "Tilemap", sp)?;
                let index = int(a, 1, sp)?;
                let r = s.borrow();
                let rr = r.resources.borrow();
                let map = rr.tilemaps.get(id).map_err(|e| err(e, sp))?;
                let layer = map
                    .layers
                    .get(
                        usize::try_from(index)
                            .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
                    )
                    .ok_or_else(|| algo::Diagnostic::runtime("layer index out of range", sp))?;
                let value = match layer {
                    MapLayer::Tiles(v) => {
                        if field == 0 {
                            v.name.clone()
                        } else {
                            "tile".into()
                        }
                    }
                    MapLayer::Objects(v) => {
                        if field == 0 {
                            v.name.clone()
                        } else {
                            "object".into()
                        }
                    }
                };
                Ok(Value::String(value))
            },
        )?;
    }
    let s = scene.clone();
    bind(
        reg,
        "GetMapObjectCount",
        vec![ty("Tilemap"), simple(SimpleType::Integer)],
        Some(simple(SimpleType::Integer)),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let i = int(a, 1, sp)?;
            let r = s.borrow();
            let rr = r.resources.borrow();
            let m = rr.tilemaps.get(id).map_err(|e| err(e, sp))?;
            let Some(MapLayer::Objects(o)) = m.layers.get(
                usize::try_from(i).map_err(|_| algo::Diagnostic::runtime("invalid layer", sp))?,
            ) else {
                return Err(algo::Diagnostic::runtime(
                    "object layer index out of range",
                    sp,
                ));
            };
            Ok(Value::Integer(o.objects.len() as i64))
        },
    )?;
    for (name, field) in [("GetMapObjectName", 0u8), ("GetMapObjectType", 1u8)] {
        let s = scene.clone();
        bind(
            reg,
            name,
            vec![
                ty("Tilemap"),
                simple(SimpleType::Integer),
                simple(SimpleType::Integer),
            ],
            Some(simple(SimpleType::String)),
            move |_, a, sp| {
                let id = h(a, 0, "Tilemap", sp)?;
                let li = int(a, 1, sp)?;
                let oi = int(a, 2, sp)?;
                let r = s.borrow();
                let rr = r.resources.borrow();
                let map = rr.tilemaps.get(id).map_err(|e| err(e, sp))?;
                let Some(MapLayer::Objects(layer)) = map.layers.get(
                    usize::try_from(li)
                        .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
                ) else {
                    return Err(algo::Diagnostic::runtime(
                        "object layer index out of range",
                        sp,
                    ));
                };
                let object = layer
                    .objects
                    .get(
                        usize::try_from(oi)
                            .map_err(|_| algo::Diagnostic::runtime("invalid object index", sp))?,
                    )
                    .ok_or_else(|| algo::Diagnostic::runtime("object index out of range", sp))?;
                Ok(Value::String(if field == 0 {
                    object.name.clone()
                } else {
                    object.kind.clone()
                }))
            },
        )?;
    }
    for (name, field) in [("GetMapObjectPosition", 0u8), ("GetMapObjectSize", 1u8)] {
        let s = scene.clone();
        bind(
            reg,
            name,
            vec![
                ty("Tilemap"),
                simple(SimpleType::Integer),
                simple(SimpleType::Integer),
            ],
            Some(ty("Vector2")),
            move |_, a, sp| {
                let id = h(a, 0, "Tilemap", sp)?;
                let li = int(a, 1, sp)?;
                let oi = int(a, 2, sp)?;
                let r = s.borrow();
                let rr = r.resources.borrow();
                let map = rr.tilemaps.get(id).map_err(|e| err(e, sp))?;
                let Some(MapLayer::Objects(layer)) = map.layers.get(
                    usize::try_from(li)
                        .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
                ) else {
                    return Err(algo::Diagnostic::runtime(
                        "object layer index out of range",
                        sp,
                    ));
                };
                let object = layer
                    .objects
                    .get(
                        usize::try_from(oi)
                            .map_err(|_| algo::Diagnostic::runtime("invalid object index", sp))?,
                    )
                    .ok_or_else(|| algo::Diagnostic::runtime("object index out of range", sp))?;
                Ok(vector(if field == 0 {
                    object.position
                } else {
                    object.size
                }))
            },
        )?;
    }
    let s = scene.clone();
    bind(
        reg,
        "GetMapObjectRotation",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
        ],
        Some(simple(SimpleType::Real)),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let li = int(a, 1, sp)?;
            let oi = int(a, 2, sp)?;
            let r = s.borrow();
            let rr = r.resources.borrow();
            let map = rr.tilemaps.get(id).map_err(|e| err(e, sp))?;
            let Some(MapLayer::Objects(layer)) = map.layers.get(
                usize::try_from(li)
                    .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
            ) else {
                return Err(algo::Diagnostic::runtime(
                    "object layer index out of range",
                    sp,
                ));
            };
            let obj = layer
                .objects
                .get(
                    usize::try_from(oi)
                        .map_err(|_| algo::Diagnostic::runtime("invalid object index", sp))?,
                )
                .ok_or_else(|| algo::Diagnostic::runtime("object index out of range", sp))?;
            Ok(Value::Real(obj.rotation as f64))
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "GetMapObjectStringProperty",
        vec![
            ty("Tilemap"),
            simple(SimpleType::Integer),
            simple(SimpleType::Integer),
            simple(SimpleType::String),
        ],
        Some(simple(SimpleType::String)),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let li = int(a, 1, sp)?;
            let oi = int(a, 2, sp)?;
            let key = text(a, 3, sp)?;
            let r = s.borrow();
            let rr = r.resources.borrow();
            let map = rr.tilemaps.get(id).map_err(|e| err(e, sp))?;
            let Some(MapLayer::Objects(layer)) = map.layers.get(
                usize::try_from(li)
                    .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
            ) else {
                return Err(algo::Diagnostic::runtime(
                    "object layer index out of range",
                    sp,
                ));
            };
            let object = layer
                .objects
                .get(
                    usize::try_from(oi)
                        .map_err(|_| algo::Diagnostic::runtime("invalid object index", sp))?,
                )
                .ok_or_else(|| algo::Diagnostic::runtime("object index out of range", sp))?;
            match object.properties.get(&key) {
                Some(PropertyValue::String(v)) => Ok(Value::String(v.clone())),
                None => Ok(Value::String(String::new())),
                _ => Err(algo::Diagnostic::runtime(
                    format!("object property {key} is not a string"),
                    sp,
                )),
            }
        },
    )?;
    let s = scene.clone();
    bind(
        reg,
        "CreateEntitiesFromMapObjects",
        vec![ty("Tilemap"), simple(SimpleType::Integer)],
        Some(simple(SimpleType::Integer)),
        move |_, a, sp| {
            let id = h(a, 0, "Tilemap", sp)?;
            let li = int(a, 1, sp)?;
            let scene_ref = s.borrow();
            let mut resources = scene_ref.resources.borrow_mut();
            let objects = {
                let map = resources.tilemaps.get(id).map_err(|e| err(e, sp))?;
                let Some(MapLayer::Objects(layer)) = map.layers.get(
                    usize::try_from(li)
                        .map_err(|_| algo::Diagnostic::runtime("invalid layer index", sp))?,
                ) else {
                    return Err(algo::Diagnostic::runtime(
                        "object layer index out of range",
                        sp,
                    ));
                };
                layer.objects.clone()
            };
            for object in &objects {
                let name = if object.name.is_empty() {
                    format!("map-object-{}", object.id)
                } else {
                    object.name.clone()
                };
                let entity = resources
                    .game
                    .create_entity(name, None, None)
                    .map_err(|e| {
                        algo::Diagnostic::runtime(format!("A2D game runtime: {e:?}"), sp)
                    })?;
                let e = resources.game.entity_mut(entity).map_err(|e| {
                    algo::Diagnostic::runtime(format!("A2D game runtime: {e:?}"), sp)
                })?;
                e.tag = object.kind.clone();
                e.transform.position = [object.position[0], object.position[1]];
            }
            Ok(Value::Integer(objects.len() as i64))
        },
    )?;
    Ok(())
}
