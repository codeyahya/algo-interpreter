//! Native registration for pooled particle systems.
use crate::{
    Color, application::SharedScene, geometry::BlendMode, images::TextureResource,
    particles::ParticleBlend,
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
fn real() -> DeclaredType {
    DeclaredType::Simple(SimpleType::Real)
}
fn integer() -> DeclaredType {
    DeclaredType::Simple(SimpleType::Integer)
}
fn boolean() -> DeclaredType {
    DeclaredType::Simple(SimpleType::Boolean)
}
fn error(message: impl Into<String>, span: algo::lexer::Span) -> algo::Diagnostic {
    algo::Diagnostic::runtime(message, span)
}
fn handle(
    args: &[Value],
    i: usize,
    expected: &str,
    span: algo::lexer::Span,
) -> Result<i64, algo::Diagnostic> {
    let Some(Value::Struct(value)) = args.get(i) else {
        return Err(error(format!("expected {expected} handle"), span));
    };
    if !value.type_name.eq_ignore_ascii_case(expected) {
        return Err(error(format!("expected {expected} handle"), span));
    }
    match value.fields.get("id") {
        Some(Value::Integer(id)) => Ok(*id),
        _ => Err(error(format!("invalid {expected} handle"), span)),
    }
}
fn system_handle(id: i64) -> Value {
    let mut fields = HashMap::new();
    fields.insert("id".into(), Value::Integer(id));
    Value::Struct(StructValue {
        type_name: "ParticleSystem".into(),
        fields,
    })
}
fn int(args: &[Value], i: usize, span: algo::lexer::Span) -> Result<i64, algo::Diagnostic> {
    match args.get(i) {
        Some(Value::Integer(v)) => Ok(*v),
        _ => Err(error("expected integer", span)),
    }
}
fn number(args: &[Value], i: usize, span: algo::lexer::Span) -> Result<f32, algo::Diagnostic> {
    match args.get(i) {
        Some(Value::Real(v)) if v.is_finite() && (*v as f32).is_finite() => Ok(*v as f32),
        Some(Value::Integer(v)) if (*v as f32).is_finite() => Ok(*v as f32),
        _ => Err(error("expected finite number", span)),
    }
}
fn vector(args: &[Value], i: usize, span: algo::lexer::Span) -> Result<[f32; 2], algo::Diagnostic> {
    let Some(Value::Struct(v)) = args.get(i) else {
        return Err(error("expected Vector2", span));
    };
    if v.type_name != "Vector2" {
        return Err(error("expected Vector2", span));
    }
    let x = match v.fields.get("x") {
        Some(Value::Real(n)) => *n as f32,
        _ => return Err(error("invalid Vector2.x", span)),
    };
    let y = match v.fields.get("y") {
        Some(Value::Real(n)) => *n as f32,
        _ => return Err(error("invalid Vector2.y", span)),
    };
    if x.is_finite() && y.is_finite() {
        Ok([x, y])
    } else {
        Err(error("Vector2 must be finite", span))
    }
}
fn color(args: &[Value], i: usize, span: algo::lexer::Span) -> Result<Color, algo::Diagnostic> {
    let Some(Value::Struct(v)) = args.get(i) else {
        return Err(error("expected Color", span));
    };
    if v.type_name != "Color" {
        return Err(error("expected Color", span));
    }
    let component = |key: &str| match v.fields.get(key) {
        Some(Value::Integer(n)) if (0..=255).contains(n) => Some(*n as u8),
        _ => None,
    };
    match (
        component("r"),
        component("g"),
        component("b"),
        component("a"),
    ) {
        (Some(r), Some(g), Some(b), Some(a)) => Ok(Color::rgba(r, g, b, a)),
        _ => Err(error("invalid Color value", span)),
    }
}

pub fn register_particle_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    let system_ty = ty("ParticleSystem");
    let vector_ty = ty("Vector2");
    let color_ty = ty("Color");
    let texture_ty = ty("Texture");
    registry.register_typed(
        "CreateParticleSystem",
        vec![integer(), integer()],
        Some(system_ty.clone()),
        {
            let resources = resources.clone();
            move |_, args, span| {
                let id = resources
                    .borrow_mut()
                    .particles
                    .create(int(args, 0, span)?, int(args, 1, span)?)
                    .map_err(|e| error(e, span))?;
                Ok(system_handle(id))
            }
        },
    )?;
    for (name, action) in [
        ("DestroyParticleSystem", 0),
        ("StartParticleSystem", 1),
        ("StopParticleSystem", 2),
        ("PauseParticleSystem", 3),
        ("ResumeParticleSystem", 4),
        ("ClearParticleSystem", 5),
    ] {
        registry.register_typed(name, vec![system_ty.clone()], None, {
            let resources = resources.clone();
            move |_, args, span| {
                let id = handle(args, 0, "ParticleSystem", span)?;
                let result = match action {
                    0 => resources.borrow_mut().particles.destroy(id),
                    1 => resources.borrow_mut().particles.start(id),
                    2 => resources.borrow_mut().particles.stop(id),
                    3 => resources.borrow_mut().particles.pause(id),
                    4 => resources.borrow_mut().particles.resume(id),
                    _ => resources.borrow_mut().particles.clear(id),
                };
                result.map_err(|e| error(e, span))?;
                Ok(Value::Boolean(true))
            }
        })?;
    }
    registry.register_typed(
        "SetParticleEmissionRate",
        vec![system_ty.clone(), real()],
        None,
        {
            let resources = resources.clone();
            move |_, args, span| {
                resources
                    .borrow_mut()
                    .particles
                    .set_emission_rate(
                        handle(args, 0, "ParticleSystem", span)?,
                        number(args, 1, span)?,
                    )
                    .map_err(|e| error(e, span))?;
                Ok(Value::Boolean(true))
            }
        },
    )?;
    registry.register_typed(
        "SetParticleLifetime",
        vec![system_ty.clone(), real(), real()],
        None,
        {
            let resources = resources.clone();
            move |_, args, span| {
                resources
                    .borrow_mut()
                    .particles
                    .set_lifetime(
                        handle(args, 0, "ParticleSystem", span)?,
                        number(args, 1, span)?,
                        number(args, 2, span)?,
                    )
                    .map_err(|e| error(e, span))?;
                Ok(Value::Boolean(true))
            }
        },
    )?;
    for (name, action) in [("SetParticlePosition", 0), ("SetParticleVelocity", 1)] {
        registry.register_typed(
            name,
            vec![system_ty.clone(), vector_ty.clone(), vector_ty.clone()],
            None,
            {
                let resources = resources.clone();
                move |_, args, span| {
                    let id = handle(args, 0, "ParticleSystem", span)?;
                    let value = vector(args, 1, span)?;
                    let variation = vector(args, 2, span)?;
                    let result = if action == 0 {
                        resources
                            .borrow_mut()
                            .particles
                            .set_position(id, value, variation)
                    } else {
                        resources
                            .borrow_mut()
                            .particles
                            .set_velocity(id, value, variation)
                    };
                    result.map_err(|e| error(e, span))?;
                    Ok(Value::Boolean(true))
                }
            },
        )?;
    }
    registry.register_typed(
        "SetParticleAcceleration",
        vec![system_ty.clone(), vector_ty],
        None,
        {
            let resources = resources.clone();
            move |_, args, span| {
                resources
                    .borrow_mut()
                    .particles
                    .set_acceleration(
                        handle(args, 0, "ParticleSystem", span)?,
                        vector(args, 1, span)?,
                    )
                    .map_err(|e| error(e, span))?;
                Ok(Value::Boolean(true))
            }
        },
    )?;
    registry.register_typed(
        "SetParticleSize",
        vec![system_ty.clone(), real(), real(), real()],
        None,
        {
            let resources = resources.clone();
            move |_, args, span| {
                resources
                    .borrow_mut()
                    .particles
                    .set_size(
                        handle(args, 0, "ParticleSystem", span)?,
                        number(args, 1, span)?,
                        number(args, 2, span)?,
                        number(args, 3, span)?,
                    )
                    .map_err(|e| error(e, span))?;
                Ok(Value::Boolean(true))
            }
        },
    )?;
    registry.register_typed(
        "SetParticleColor",
        vec![system_ty.clone(), color_ty.clone(), color_ty, real()],
        None,
        {
            let resources = resources.clone();
            move |_, args, span| {
                resources
                    .borrow_mut()
                    .particles
                    .set_color(
                        handle(args, 0, "ParticleSystem", span)?,
                        color(args, 1, span)?,
                        color(args, 2, span)?,
                        number(args, 3, span)?,
                    )
                    .map_err(|e| error(e, span))?;
                Ok(Value::Boolean(true))
            }
        },
    )?;
    registry.register_typed(
        "SetParticleRotation",
        vec![system_ty.clone(), real(), real(), real()],
        None,
        {
            let resources = resources.clone();
            move |_, args, span| {
                resources
                    .borrow_mut()
                    .particles
                    .set_rotation(
                        handle(args, 0, "ParticleSystem", span)?,
                        number(args, 1, span)?,
                        number(args, 2, span)?,
                        number(args, 3, span)?,
                    )
                    .map_err(|e| error(e, span))?;
                Ok(Value::Boolean(true))
            }
        },
    )?;
    registry.register_typed(
        "SetParticleMaxCount",
        vec![system_ty.clone(), integer()],
        None,
        {
            let resources = resources.clone();
            move |_, args, span| {
                resources
                    .borrow_mut()
                    .particles
                    .set_max_count(
                        handle(args, 0, "ParticleSystem", span)?,
                        int(args, 1, span)?,
                    )
                    .map_err(|e| error(e, span))?;
                Ok(Value::Boolean(true))
            }
        },
    )?;
    registry.register_typed(
        "SetParticleTexture",
        vec![system_ty.clone(), texture_ty],
        None,
        {
            let resources = resources.clone();
            move |_, args, span| {
                let id = handle(args, 0, "ParticleSystem", span)?;
                let texture_id = handle(args, 1, "Texture", span)?;
                let texture: TextureResource = resources
                    .borrow()
                    .texture(texture_id)
                    .cloned()
                    .map_err(|e| error(format!("invalid Texture handle: {e:?}"), span))?;
                resources
                    .borrow_mut()
                    .particles
                    .set_texture(id, texture)
                    .map_err(|e| error(e, span))?;
                Ok(Value::Boolean(true))
            }
        },
    )?;
    registry.register_typed("ClearParticleTexture", vec![system_ty.clone()], None, {
        let resources = resources.clone();
        move |_, args, span| {
            resources
                .borrow_mut()
                .particles
                .clear_texture(handle(args, 0, "ParticleSystem", span)?)
                .map_err(|e| error(e, span))?;
            Ok(Value::Boolean(true))
        }
    })?;
    registry.register_typed(
        "SetParticleBlendMode",
        vec![system_ty.clone(), integer()],
        None,
        {
            let resources = resources.clone();
            move |_, args, span| {
                resources
                    .borrow_mut()
                    .particles
                    .set_blend(
                        handle(args, 0, "ParticleSystem", span)?,
                        int(args, 1, span)?,
                    )
                    .map_err(|e| error(e, span))?;
                Ok(Value::Boolean(true))
            }
        },
    )?;
    registry.register_typed("EmitParticles", vec![system_ty.clone(), integer()], None, {
        let resources = resources.clone();
        move |_, args, span| {
            resources
                .borrow_mut()
                .particles
                .emit(
                    handle(args, 0, "ParticleSystem", span)?,
                    int(args, 1, span)?,
                )
                .map_err(|e| error(e, span))?;
            Ok(Value::Boolean(true))
        }
    })?;
    for (name, result) in [
        ("IsParticleSystemActive", boolean()),
        ("GetParticleCount", integer()),
    ] {
        let is_bool = name.starts_with("Is");
        registry.register_typed(name, vec![system_ty.clone()], Some(result), {
            let resources = resources.clone();
            move |_, args, span| {
                let id = handle(args, 0, "ParticleSystem", span)?;
                if is_bool {
                    Ok(Value::Boolean(
                        resources
                            .borrow()
                            .particles
                            .active(id)
                            .map_err(|e| error(e, span))?,
                    ))
                } else {
                    Ok(Value::Integer(
                        resources
                            .borrow()
                            .particles
                            .count(id)
                            .map_err(|e| error(e, span))? as i64,
                    ))
                }
            }
        })?;
    }
    let target = scene.clone();
    registry.register_typed("DrawParticleSystem", vec![system_ty], None, {
        let resources = resources.clone();
        move |_, args, span| {
            let mut draw = resources
                .borrow_mut()
                .particles
                .draw(handle(args, 0, "ParticleSystem", span)?)
                .map_err(|e| error(e, span))?;
            if draw.vertices.is_empty() {
                resources
                    .borrow_mut()
                    .particles
                    .return_draw_buffer(draw.vertices);
                return Ok(Value::Boolean(true));
            }
            let mut target = target.borrow_mut();
            let old_blend = target.blend;
            let old_texture = target.active_texture.clone();
            target.blend = match draw.blend {
                ParticleBlend::Alpha => BlendMode::Alpha,
                ParticleBlend::Additive => BlendMode::Additive,
                ParticleBlend::Opaque => BlendMode::Opaque,
            };
            target.active_texture = draw.texture.clone();
            let result = target
                .push_geometry_buffer(&mut draw.vertices)
                .map_err(|e| error(format!("particle draw failed: {e:?}"), span));
            target.blend = old_blend;
            target.active_texture = old_texture;
            resources
                .borrow_mut()
                .particles
                .return_draw_buffer(draw.vertices);
            result?;
            Ok(Value::Boolean(true))
        }
    })?;
    Ok(())
}
