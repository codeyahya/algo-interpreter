//! Native bindings for optional point lighting and occluders.
use crate::{
    application::{LightingMode, SharedScene},
    lighting::LightingError,
    occluders::extract_alpha_segments,
};
use algo::{
    NativeRegistry,
    interpreter::{StructValue, Value},
    types::{DeclaredType, SimpleType},
};
use std::collections::HashMap;

fn ty(name: &str) -> DeclaredType {
    DeclaredType::Struct(name.into())
}
fn simple(t: SimpleType) -> DeclaredType {
    DeclaredType::Simple(t)
}
fn err(e: LightingError, span: algo::lexer::Span) -> algo::Diagnostic {
    algo::Diagnostic::runtime(format!("A2D lighting: {e:?}"), span)
}
fn handle(
    args: &[Value],
    i: usize,
    name: &str,
    span: algo::lexer::Span,
) -> Result<i64, algo::Diagnostic> {
    let Some(Value::Struct(s)) = args.get(i) else {
        return Err(algo::Diagnostic::runtime(
            format!("expected {name} handle"),
            span,
        ));
    };
    if !s.type_name.eq_ignore_ascii_case(name) {
        return Err(algo::Diagnostic::runtime(
            format!("expected {name} handle"),
            span,
        ));
    }
    match s.fields.get("id") {
        Some(Value::Integer(v)) => Ok(*v),
        _ => Err(algo::Diagnostic::runtime(
            format!("invalid {name} handle"),
            span,
        )),
    }
}
fn n(args: &[Value], i: usize, span: algo::lexer::Span) -> Result<f32, algo::Diagnostic> {
    match args.get(i) {
        Some(Value::Real(v)) if v.is_finite() && (*v as f32).is_finite() => Ok(*v as f32),
        Some(Value::Integer(v)) if (*v as f32).is_finite() => Ok(*v as f32),
        _ => Err(algo::Diagnostic::runtime("expected finite number", span)),
    }
}
fn vec(args: &[Value], i: usize, span: algo::lexer::Span) -> Result<[f32; 2], algo::Diagnostic> {
    let Some(Value::Struct(v)) = args.get(i) else {
        return Err(algo::Diagnostic::runtime("expected Vector2", span));
    };
    if !v.type_name.eq_ignore_ascii_case("Vector2") {
        return Err(algo::Diagnostic::runtime("expected Vector2", span));
    }
    let get = |key: &str| match v.fields.get(key) {
        Some(Value::Real(x)) if x.is_finite() && (*x as f32).is_finite() => Some(*x as f32),
        Some(Value::Integer(x)) if (*x as f32).is_finite() => Some(*x as f32),
        _ => None,
    };
    Ok([
        get("x").ok_or_else(|| algo::Diagnostic::runtime("invalid Vector2", span))?,
        get("y").ok_or_else(|| algo::Diagnostic::runtime("invalid Vector2", span))?,
    ])
}
fn color(args: &[Value], i: usize, span: algo::lexer::Span) -> Result<[f32; 4], algo::Diagnostic> {
    let Some(Value::Struct(c)) = args.get(i) else {
        return Err(algo::Diagnostic::runtime("expected Color", span));
    };
    let get = |k: &str| match c.fields.get(k) {
        Some(Value::Integer(v)) if (0..=255).contains(v) => Some(*v as u8),
        _ => None,
    };
    if !c.type_name.eq_ignore_ascii_case("Color") {
        return Err(algo::Diagnostic::runtime("expected Color", span));
    }
    Ok(crate::Color::rgba(
        get("r").ok_or_else(|| algo::Diagnostic::runtime("invalid Color", span))?,
        get("g").ok_or_else(|| algo::Diagnostic::runtime("invalid Color", span))?,
        get("b").ok_or_else(|| algo::Diagnostic::runtime("invalid Color", span))?,
        get("a").ok_or_else(|| algo::Diagnostic::runtime("invalid Color", span))?,
    )
    .linear())
}
fn value(name: &str, id: i64) -> Value {
    let mut f = HashMap::new();
    f.insert("id".into(), Value::Integer(id));
    Value::Struct(StructValue {
        type_name: name.into(),
        fields: f,
    })
}
fn parse_points(source: &str) -> Option<Vec<[f32; 2]>> {
    let points: Option<Vec<_>> = source
        .split(';')
        .map(|p| {
            let mut xy = p.split(',');
            let x = xy.next()?.trim().parse::<f32>().ok()?;
            let y = xy.next()?.trim().parse::<f32>().ok()?;
            if xy.next().is_some() || !x.is_finite() || !y.is_finite() {
                None
            } else {
                Some([x, y])
            }
        })
        .collect();
    points.filter(|p| p.len() >= 3 && p.len() <= 256)
}

pub fn register_lighting_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    registry.register_typed("InitializeLighting", vec![], None, move |_, _, _| {
        resources.borrow_mut().lighting.initialize();
        Ok(Value::Boolean(true))
    })?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed("CloseLighting", vec![], None, move |_, _, _| {
        resources.borrow_mut().lighting.close();
        Ok(Value::Boolean(true))
    })?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "SetLightingEnabled",
        vec![simple(SimpleType::Boolean)],
        None,
        move |_, a, span| {
            let Some(Value::Boolean(v)) = a.first() else {
                return Err(algo::Diagnostic::runtime("expected boolean", span));
            };
            resources
                .borrow_mut()
                .lighting
                .set_enabled(*v)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "IsLightingEnabled",
        vec![],
        Some(simple(SimpleType::Boolean)),
        move |_, _, _| Ok(Value::Boolean(resources.borrow().lighting.is_enabled())),
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "SetAmbientLight",
        vec![ty("Color")],
        None,
        move |_, a, span| {
            let c = color(a, 0, span)?;
            resources
                .borrow_mut()
                .lighting
                .set_ambient(c)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "GetAmbientLight",
        vec![],
        Some(ty("Color")),
        move |_, _, _| {
            let c = resources.borrow().lighting.ambient();
            let mut f = HashMap::new();
            for (k, v) in [("r", c[0]), ("g", c[1]), ("b", c[2]), ("a", c[3])] {
                f.insert(k.into(), Value::Integer((v * 255.).round() as i64));
            }
            Ok(Value::Struct(StructValue {
                type_name: "Color".into(),
                fields: f,
            }))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "CreatePointLight",
        vec![
            ty("Vector2"),
            ty("Color"),
            simple(SimpleType::Real),
            simple(SimpleType::Real),
        ],
        Some(ty("PointLight")),
        move |_, a, span| {
            let id = resources
                .borrow_mut()
                .lighting
                .create_light(
                    vec(a, 0, span)?,
                    color(a, 1, span)?,
                    n(a, 2, span)?,
                    n(a, 3, span)?,
                )
                .map_err(|e| err(e, span))?;
            Ok(value("PointLight", id))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "DestroyPointLight",
        vec![ty("PointLight")],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "PointLight", span)?;
            resources
                .borrow_mut()
                .lighting
                .destroy(id, true)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    for (name, kind) in [
        ("SetLightPosition", 0u8),
        ("SetLightColor", 1),
        ("SetLightIntensity", 2),
        ("SetLightRadius", 3),
        ("SetLightAttenuation", 4),
    ] {
        let r = resources.clone();
        let tyv = if kind == 0 {
            ty("Vector2")
        } else if kind == 1 {
            ty("Color")
        } else {
            simple(SimpleType::Real)
        };
        registry.register_typed(
            name,
            vec![ty("PointLight"), tyv],
            None,
            move |_, a, span| {
                let id = handle(a, 0, "PointLight", span)?;
                let result = match kind {
                    0 => r
                        .borrow_mut()
                        .lighting
                        .set_light_position(id, vec(a, 1, span)?),
                    1 => r
                        .borrow_mut()
                        .lighting
                        .set_light_color(id, color(a, 1, span)?),
                    2 => r
                        .borrow_mut()
                        .lighting
                        .set_light_intensity(id, n(a, 1, span)?),
                    3 => r.borrow_mut().lighting.set_light_radius(id, n(a, 1, span)?),
                    _ => r
                        .borrow_mut()
                        .lighting
                        .set_light_attenuation(id, n(a, 1, span)?),
                };
                result.map_err(|e| err(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "SetLightEnabled",
        vec![ty("PointLight"), simple(SimpleType::Boolean)],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "PointLight", span)?;
            let Some(Value::Boolean(v)) = a.get(1) else {
                return Err(algo::Diagnostic::runtime("expected boolean", span));
            };
            resources
                .borrow_mut()
                .lighting
                .set_light_enabled(id, *v)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "IsLightEnabled",
        vec![ty("PointLight")],
        Some(simple(SimpleType::Boolean)),
        move |_, a, span| {
            let id = handle(a, 0, "PointLight", span)?;
            Ok(Value::Boolean(
                resources
                    .borrow()
                    .lighting
                    .light_enabled(id)
                    .map_err(|e| err(e, span))?,
            ))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "SetLightLayer",
        vec![ty("PointLight"), simple(SimpleType::Integer)],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "PointLight", span)?;
            let Some(Value::Integer(layer)) = a.get(1) else {
                return Err(algo::Diagnostic::runtime("expected integer layer", span));
            };
            let layer = u8::try_from(*layer).map_err(|_| {
                algo::Diagnostic::runtime("lighting layer must be from 0 through 15", span)
            })?;
            resources
                .borrow_mut()
                .lighting
                .set_light_layer(id, layer)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let state = scene.clone();
    registry.register_typed(
        "SetLightingMode",
        vec![simple(SimpleType::Integer)],
        None,
        move |_, a, span| {
            let Some(Value::Integer(mode)) = a.first() else {
                return Err(algo::Diagnostic::runtime("expected lighting mode", span));
            };
            let mode = match mode {
                0 => LightingMode::Lit,
                1 => LightingMode::Unlit,
                _ => {
                    return Err(algo::Diagnostic::runtime(
                        "lighting mode must be 0 (lit) or 1 (unlit)",
                        span,
                    ));
                }
            };
            state.borrow_mut().set_lighting_mode(mode);
            Ok(Value::Boolean(true))
        },
    )?;
    let state = scene.clone();
    registry.register_typed(
        "SetObjectLighting",
        vec![simple(SimpleType::Boolean)],
        None,
        move |_, a, span| {
            let Some(Value::Boolean(lit)) = a.first() else {
                return Err(algo::Diagnostic::runtime("expected boolean", span));
            };
            state.borrow_mut().set_lighting_mode(if *lit {
                LightingMode::Lit
            } else {
                LightingMode::Unlit
            });
            Ok(Value::Boolean(true))
        },
    )?;
    let state = scene.clone();
    registry.register_typed("BeginUnlitMode", vec![], None, move |_, _, _| {
        state.borrow_mut().begin_unlit();
        Ok(Value::Boolean(true))
    })?;
    let state = scene.clone();
    registry.register_typed("EndLightingMode", vec![], None, move |_, _, span| {
        if !state.borrow_mut().end_lighting_mode() {
            return Err(algo::Diagnostic::runtime(
                "EndLightingMode called without BeginUnlitMode",
                span,
            ));
        }
        Ok(Value::Boolean(true))
    })?;
    let state = scene.clone();
    registry.register_typed(
        "SetLightingLayer",
        vec![simple(SimpleType::Integer)],
        None,
        move |_, a, span| {
            let Some(Value::Integer(v)) = a.first() else {
                return Err(algo::Diagnostic::runtime("expected integer layer", span));
            };
            if !(0..16).contains(v) {
                return Err(algo::Diagnostic::runtime(
                    "lighting layer must be from 0 through 15",
                    span,
                ));
            }
            state.borrow_mut().lighting_layer = *v as u8;
            Ok(Value::Boolean(true))
        },
    )?;
    register_occluders(registry, scene)?;
    register_texture_lighting(registry, scene)?;
    Ok(())
}

fn register_texture_lighting(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    let r = resources.clone();
    registry.register_typed(
        "SetTextureNormalMap",
        vec![ty("Texture"), ty("Texture")],
        None,
        move |_, a, span| {
            let base = handle(a, 0, "Texture", span)?;
            let normal = handle(a, 1, "Texture", span)?;
            r.borrow_mut().set_normal_map(base, normal).map_err(|e| {
                algo::Diagnostic::runtime(format!("invalid normal map: {e:?}"), span)
            })?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "ClearTextureNormalMap",
        vec![ty("Texture")],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Texture", span)?;
            r.borrow_mut()
                .clear_normal_map(id)
                .map_err(|e| algo::Diagnostic::runtime(format!("invalid texture: {e:?}"), span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "SetTextureLightingEnabled",
        vec![ty("Texture"), simple(SimpleType::Boolean)],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Texture", span)?;
            let Some(Value::Boolean(on)) = a.get(1) else {
                return Err(algo::Diagnostic::runtime("expected boolean", span));
            };
            r.borrow_mut()
                .set_texture_lighting(id, *on)
                .map_err(|e| algo::Diagnostic::runtime(format!("invalid texture: {e:?}"), span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "SetTextureEmission",
        vec![ty("Texture"), ty("Color")],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Texture", span)?;
            let c = color(a, 1, span)?;
            r.borrow_mut()
                .set_texture_emission(id, c)
                .map_err(|e| algo::Diagnostic::runtime(format!("invalid emission: {e:?}"), span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "SetTextureAmbientFactor",
        vec![ty("Texture"), simple(SimpleType::Real)],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Texture", span)?;
            let f = n(a, 1, span)?;
            r.borrow_mut()
                .set_texture_ambient_factor(id, f)
                .map_err(|e| {
                    algo::Diagnostic::runtime(format!("invalid ambient factor: {e:?}"), span)
                })?;
            Ok(Value::Boolean(true))
        },
    )?;
    registry.register_typed(
        "SetTextureShadowCasting",
        vec![ty("Texture"), simple(SimpleType::Boolean)],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Texture", span)?;
            let Some(Value::Boolean(on)) = a.get(1) else {
                return Err(algo::Diagnostic::runtime("expected boolean", span));
            };
            let mut res = resources.borrow_mut();
            res.set_texture_shadow_casting(id, *on)
                .map_err(|e| algo::Diagnostic::runtime(format!("invalid texture: {e:?}"), span))?;
            for (occluder, _) in res.lighting.texture_source_ids(id) {
                res.lighting
                    .set_occluder_enabled(occluder, *on)
                    .map_err(|e| err(e, span))?;
            }
            Ok(Value::Boolean(true))
        },
    )?;
    Ok(())
}

fn register_occluders(registry: &mut NativeRegistry, scene: &SharedScene) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    for (name, kind) in [
        ("CreateRectangleOccluder", 0u8),
        ("CreateCircleOccluder", 1),
    ] {
        let r = resources.clone();
        let args = if kind == 0 {
            vec![
                simple(SimpleType::Real),
                simple(SimpleType::Real),
                simple(SimpleType::Real),
                simple(SimpleType::Real),
            ]
        } else {
            vec![
                simple(SimpleType::Real),
                simple(SimpleType::Real),
                simple(SimpleType::Real),
            ]
        };
        registry.register_typed(name, args, Some(ty("Occluder")), move |_, a, span| {
            let mut l = r.borrow_mut();
            let id = if kind == 0 {
                l.lighting.create_rect_occluder(
                    n(a, 0, span)?,
                    n(a, 1, span)?,
                    n(a, 2, span)?,
                    n(a, 3, span)?,
                )
            } else {
                l.lighting
                    .create_circle_occluder(n(a, 0, span)?, n(a, 1, span)?, n(a, 2, span)?)
            }
            .map_err(|e| err(e, span))?;
            Ok(value("Occluder", id))
        })?;
    }
    let r = resources.clone();
    registry.register_typed(
        "CreatePolygonOccluder",
        vec![simple(SimpleType::String)],
        Some(ty("Occluder")),
        move |_, a, span| {
            let Some(Value::String(source)) = a.first() else {
                return Err(algo::Diagnostic::runtime(
                    "polygon points must be a string of x,y pairs separated by semicolons",
                    span,
                ));
            };
            let points = parse_points(source).ok_or_else(|| {
                algo::Diagnostic::runtime(
                    "invalid polygon points; use at least three finite x,y pairs",
                    span,
                )
            })?;
            let id = r
                .borrow_mut()
                .lighting
                .create_occluder(points, [0., 0.])
                .map_err(|e| err(e, span))?;
            Ok(value("Occluder", id))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "CreateTextureOccluder",
        vec![ty("Texture"), ty("Vector2"), simple(SimpleType::Integer)],
        Some(ty("Occluder")),
        move |_, a, span| {
            let tid = handle(a, 0, "Texture", span)?;
            let p = vec(a, 1, span)?;
            let Some(Value::Integer(t)) = a.get(2) else {
                return Err(algo::Diagnostic::runtime(
                    "expected alpha threshold from 0 through 255",
                    span,
                ));
            };
            let threshold = u8::try_from(*t).map_err(|_| {
                algo::Diagnostic::runtime("alpha threshold must be 0 through 255", span)
            })?;
            let texture = r
                .borrow()
                .texture(tid)
                .map_err(|e| algo::Diagnostic::runtime(format!("invalid texture: {e:?}"), span))?
                .clone();
            let segments = extract_alpha_segments(&texture, threshold).map_err(|e| err(e, span))?;
            let mut resources = r.borrow_mut();
            resources
                .set_texture_shadow_casting(tid, true)
                .map_err(|e| algo::Diagnostic::runtime(format!("invalid texture: {e:?}"), span))?;
            let id = resources
                .lighting
                .create_occluder(vec![[0., 0.], [1., 0.], [0., 1.]], p)
                .map_err(|e| err(e, span))?;
            resources
                .lighting
                .attach_texture_occluder(id, tid, texture.data.identity, segments, threshold)
                .map_err(|e| err(e, span))?;
            Ok(value("Occluder", id))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "DestroyOccluder",
        vec![ty("Occluder")],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Occluder", span)?;
            r.borrow_mut()
                .lighting
                .destroy(id, false)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    for (name, kind) in [("SetOccluderPosition", 0u8), ("SetOccluderRotation", 1)] {
        let r = resources.clone();
        let arg = if kind == 0 {
            ty("Vector2")
        } else {
            simple(SimpleType::Real)
        };
        registry.register_typed(name, vec![ty("Occluder"), arg], None, move |_, a, span| {
            let id = handle(a, 0, "Occluder", span)?;
            let result = if kind == 0 {
                r.borrow_mut()
                    .lighting
                    .set_occluder_position(id, vec(a, 1, span)?)
            } else {
                r.borrow_mut()
                    .lighting
                    .set_occluder_rotation(id, n(a, 1, span)?)
            };
            result.map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        })?;
    }
    let r = resources.clone();
    for (name, alias) in [
        ("SetOccluderEnabled", false),
        ("SetTextureOccluderEnabled", true),
    ] {
        let r = r.clone();
        registry.register_typed(
            name,
            vec![ty("Occluder"), simple(SimpleType::Boolean)],
            None,
            move |_, a, span| {
                let id = handle(a, 0, "Occluder", span)?;
                if alias && !r.borrow().lighting.texture_source(id).is_ok() {
                    return Err(err(LightingError::InvalidHandle, span));
                }
                let Some(Value::Boolean(v)) = a.get(1) else {
                    return Err(algo::Diagnostic::runtime("expected boolean", span));
                };
                r.borrow_mut()
                    .lighting
                    .set_occluder_enabled(id, *v)
                    .map_err(|e| err(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    let r = resources.clone();
    registry.register_typed(
        "IsOccluderEnabled",
        vec![ty("Occluder")],
        Some(simple(SimpleType::Boolean)),
        move |_, a, span| {
            let id = handle(a, 0, "Occluder", span)?;
            Ok(Value::Boolean(
                r.borrow()
                    .lighting
                    .occluder_enabled(id)
                    .map_err(|e| err(e, span))?,
            ))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "SetOccluderLayer",
        vec![ty("Occluder"), simple(SimpleType::Integer)],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Occluder", span)?;
            let Some(Value::Integer(x)) = a.get(1) else {
                return Err(algo::Diagnostic::runtime("expected layer", span));
            };
            let x = u8::try_from(*x)
                .map_err(|_| algo::Diagnostic::runtime("layer must be 0 through 15", span))?;
            r.borrow_mut()
                .lighting
                .set_occluder_layer(id, x)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "SetTextureOccluderThreshold",
        vec![ty("Occluder"), simple(SimpleType::Integer)],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Occluder", span)?;
            let Some(Value::Integer(t)) = a.get(1) else {
                return Err(algo::Diagnostic::runtime("expected alpha threshold", span));
            };
            let t = u8::try_from(*t)
                .map_err(|_| algo::Diagnostic::runtime("threshold must be 0 through 255", span))?;
            let (tid, _) = r
                .borrow()
                .lighting
                .texture_source(id)
                .map_err(|e| err(e, span))?;
            let tex = r
                .borrow()
                .texture(tid)
                .map_err(|e| {
                    algo::Diagnostic::runtime(
                        format!("source texture is no longer valid: {e:?}"),
                        span,
                    )
                })?
                .clone();
            let segments = extract_alpha_segments(&tex, t).map_err(|e| err(e, span))?;
            r.borrow_mut()
                .lighting
                .attach_texture_occluder(id, tid, tex.data.identity, segments, t)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "RegenerateTextureOccluder",
        vec![ty("Occluder")],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Occluder", span)?;
            let (tid, t) = r
                .borrow()
                .lighting
                .texture_source(id)
                .map_err(|e| err(e, span))?;
            let tex = r
                .borrow()
                .texture(tid)
                .map_err(|e| {
                    algo::Diagnostic::runtime(
                        format!("source texture is no longer valid: {e:?}"),
                        span,
                    )
                })?
                .clone();
            let segments = extract_alpha_segments(&tex, t).map_err(|e| err(e, span))?;
            r.borrow_mut()
                .lighting
                .attach_texture_occluder(id, tid, tex.data.identity, segments, t)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    Ok(())
}
