//! Native registration for sprite animation resources and drawing.
use crate::{
    Color,
    application::{SceneGeometryError, SharedScene},
    geometry,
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
fn diagnostic(message: impl Into<String>, span: algo::lexer::Span) -> algo::Diagnostic {
    algo::Diagnostic::runtime(message, span)
}
fn handle(
    args: &[Value],
    index: usize,
    name: &str,
    span: algo::lexer::Span,
) -> Result<i64, algo::Diagnostic> {
    let Some(Value::Struct(value)) = args.get(index) else {
        return Err(diagnostic(format!("expected {name} handle"), span));
    };
    if !value.type_name.eq_ignore_ascii_case(name) {
        return Err(diagnostic(format!("expected {name} handle"), span));
    }
    match value.fields.get("id") {
        Some(Value::Integer(id)) => Ok(*id),
        _ => Err(diagnostic(format!("invalid {name} handle"), span)),
    }
}
fn int(args: &[Value], index: usize, span: algo::lexer::Span) -> Result<i64, algo::Diagnostic> {
    match args.get(index) {
        Some(Value::Integer(v)) => Ok(*v),
        _ => Err(diagnostic("expected integer", span)),
    }
}
fn number(args: &[Value], index: usize, span: algo::lexer::Span) -> Result<f32, algo::Diagnostic> {
    match args.get(index) {
        Some(Value::Real(v)) if v.is_finite() && (*v as f32).is_finite() => Ok(*v as f32),
        Some(Value::Integer(v)) if (*v as f32).is_finite() => Ok(*v as f32),
        _ => Err(diagnostic("expected finite number", span)),
    }
}
fn flag(args: &[Value], index: usize, span: algo::lexer::Span) -> Result<bool, algo::Diagnostic> {
    match args.get(index) {
        Some(Value::Boolean(v)) => Ok(*v),
        _ => Err(diagnostic("expected boolean", span)),
    }
}
fn vector(
    args: &[Value],
    index: usize,
    span: algo::lexer::Span,
) -> Result<[f32; 2], algo::Diagnostic> {
    let Some(Value::Struct(v)) = args.get(index) else {
        return Err(diagnostic("expected Vector2", span));
    };
    if v.type_name != "Vector2" {
        return Err(diagnostic("expected Vector2", span));
    }
    let x = match v.fields.get("x") {
        Some(Value::Real(x)) => *x as f32,
        _ => return Err(diagnostic("invalid Vector2.x", span)),
    };
    let y = match v.fields.get("y") {
        Some(Value::Real(y)) => *y as f32,
        _ => return Err(diagnostic("invalid Vector2.y", span)),
    };
    if x.is_finite() && y.is_finite() {
        Ok([x, y])
    } else {
        Err(diagnostic("Vector2 must be finite", span))
    }
}
fn color(args: &[Value], index: usize, span: algo::lexer::Span) -> Result<Color, algo::Diagnostic> {
    let Some(Value::Struct(v)) = args.get(index) else {
        return Err(diagnostic("expected Color", span));
    };
    if v.type_name != "Color" {
        return Err(diagnostic("expected Color", span));
    }
    let get = |key: &str| match v.fields.get(key) {
        Some(Value::Integer(n)) if (0..=255).contains(n) => Some(*n as u8),
        _ => None,
    };
    match (get("r"), get("g"), get("b"), get("a")) {
        (Some(r), Some(g), Some(b), Some(a)) => Ok(Color::rgba(r, g, b, a)),
        _ => Err(diagnostic("invalid Color value", span)),
    }
}
fn sprite_animation(id: i64) -> Value {
    let mut fields = HashMap::new();
    fields.insert("id".into(), Value::Integer(id));
    Value::Struct(StructValue {
        type_name: "SpriteAnimation".into(),
        fields,
    })
}
fn scene_error(error: SceneGeometryError, span: algo::lexer::Span) -> algo::Diagnostic {
    diagnostic(format!("animation draw failed: {error:?}"), span)
}

pub fn register_animation_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    let animation_ty = ty("SpriteAnimation");
    let texture_ty = ty("Texture");
    let vector_ty = ty("Vector2");
    let color_ty = ty("Color");
    let target = scene.clone();
    registry.register_typed(
        "CreateSpriteAnimation",
        vec![
            texture_ty,
            integer(),
            integer(),
            integer(),
            integer(),
            integer(),
            real(),
            boolean(),
            boolean(),
        ],
        Some(animation_ty.clone()),
        {
            let resources = resources.clone();
            move |_, args, span| {
                let texture_id = handle(args, 0, "Texture", span)?;
                let (texture, start_col, start_row, fw, fh, count, fps, looping, reverse) = (
                    resources
                        .borrow()
                        .texture(texture_id)
                        .cloned()
                        .map_err(|e| diagnostic(format!("invalid Texture handle: {e:?}"), span))?,
                    int(args, 1, span)?,
                    int(args, 2, span)?,
                    int(args, 3, span)?,
                    int(args, 4, span)?,
                    int(args, 5, span)?,
                    number(args, 6, span)?,
                    flag(args, 7, span)?,
                    flag(args, 8, span)?,
                );
                let id = resources
                    .borrow_mut()
                    .animations
                    .create(
                        texture, start_col, start_row, fw, fh, count, fps, looping, reverse,
                    )
                    .map_err(|e| diagnostic(e, span))?;
                Ok(sprite_animation(id))
            }
        },
    )?;
    for (name, action) in [
        ("DestroySpriteAnimation", 0),
        ("PlayAnimation", 1),
        ("PauseAnimation", 2),
        ("ResumeAnimation", 3),
        ("StopAnimation", 4),
        ("RestartAnimation", 5),
    ] {
        registry.register_typed(name, vec![animation_ty.clone()], None, {
            let resources = resources.clone();
            move |_, args, span| {
                let id = handle(args, 0, "SpriteAnimation", span)?;
                let result = match action {
                    0 => resources.borrow_mut().animations.destroy(id),
                    1 => resources.borrow_mut().animations.play(id),
                    2 => resources.borrow_mut().animations.pause(id),
                    3 => resources.borrow_mut().animations.resume(id),
                    4 => resources.borrow_mut().animations.stop(id),
                    _ => resources.borrow_mut().animations.restart(id),
                };
                result.map_err(|e| diagnostic(e, span))?;
                Ok(Value::Boolean(true))
            }
        })?;
    }
    for (name, action) in [
        ("SetAnimationSpeed", 0),
        ("SetAnimationLooping", 1),
        ("SetAnimationFrame", 2),
    ] {
        let parameter = match action {
            0 => real(),
            1 => boolean(),
            _ => integer(),
        };
        registry.register_typed(name, vec![animation_ty.clone(), parameter], None, {
            let resources = resources.clone();
            move |_, args, span| {
                let id = handle(args, 0, "SpriteAnimation", span)?;
                let result = match action {
                    0 => resources
                        .borrow_mut()
                        .animations
                        .set_speed(id, number(args, 1, span)?),
                    1 => resources
                        .borrow_mut()
                        .animations
                        .set_looping(id, flag(args, 1, span)?),
                    _ => resources
                        .borrow_mut()
                        .animations
                        .set_frame(id, int(args, 1, span)?),
                };
                result.map_err(|e| diagnostic(e, span))?;
                Ok(Value::Boolean(true))
            }
        })?;
    }
    for (name, action) in [
        ("GetAnimationFrame", 0),
        ("IsAnimationPlaying", 1),
        ("IsAnimationFinished", 2),
    ] {
        let result_type = if action == 0 { integer() } else { boolean() };
        registry.register_typed(name, vec![animation_ty.clone()], Some(result_type), {
            let resources = resources.clone();
            move |_, args, span| {
                let id = handle(args, 0, "SpriteAnimation", span)?;
                let state = resources
                    .borrow()
                    .animations
                    .frame(id)
                    .map_err(|e| diagnostic(e, span))?;
                Ok(match action {
                    0 => Value::Integer(state.frame as i64),
                    1 => Value::Boolean(state.playing),
                    _ => Value::Boolean(state.finished),
                })
            }
        })?;
    }

    registry.register_typed(
        "DrawAnimation",
        vec![
            animation_ty,
            vector_ty.clone(),
            real(),
            real(),
            vector_ty,
            color_ty,
        ],
        None,
        move |_, args, span| {
            let id = handle(args, 0, "SpriteAnimation", span)?;
            let position = vector(args, 1, span)?;
            let scale = number(args, 2, span)?;
            let rotation = number(args, 3, span)?;
            let origin = vector(args, 4, span)?;
            let tint = color(args, 5, span)?;
            if scale <= 0.0 {
                return Err(diagnostic("animation scale must be positive", span));
            }
            let (texture, source) = {
                let r = resources.borrow();
                (
                    r.animations.texture(id).map_err(|e| diagnostic(e, span))?,
                    r.animations
                        .frame(id)
                        .map_err(|e| diagnostic(e, span))?
                        .source,
                )
            };
            let vertices = geometry::textured_quad(
                [texture.data.width, texture.data.height],
                source,
                [
                    position[0],
                    position[1],
                    source[2] * scale,
                    source[3] * scale,
                ],
                origin,
                rotation,
                tint,
            )
            .map_err(|e| diagnostic(format!("invalid animation geometry: {e:?}"), span))?;
            let mut target = target.borrow_mut();
            target.active_texture = Some(texture);
            let result = target
                .push_geometry(vertices)
                .map_err(|e| scene_error(e, span));
            target.active_texture = None;
            result?;
            Ok(Value::Boolean(true))
        },
    )?;

    Ok(())
}
