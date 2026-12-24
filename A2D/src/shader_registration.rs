//! Typed Algo bindings for the WGSL shader store.
use crate::{application::SharedScene, images::TextureResource, shaders::ShaderError};
use algo::{
    NativeRegistry,
    interpreter::Value,
    types::{DeclaredType, SimpleType},
};

fn ty(name: &str) -> DeclaredType {
    DeclaredType::Struct(name.into())
}
fn simple(t: SimpleType) -> DeclaredType {
    DeclaredType::Simple(t)
}
fn err(e: ShaderError, span: algo::lexer::Span) -> algo::Diagnostic {
    algo::Diagnostic::runtime(format!("A2D shader: {e:?}"), span)
}
fn handle(
    args: &[Value],
    index: usize,
    name: &str,
    span: algo::lexer::Span,
) -> Result<i64, algo::Diagnostic> {
    let Some(Value::Struct(s)) = args.get(index) else {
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
        Some(Value::Integer(id)) => Ok(*id),
        _ => Err(algo::Diagnostic::runtime(
            format!("invalid {name} handle"),
            span,
        )),
    }
}
fn integer(args: &[Value], index: usize, span: algo::lexer::Span) -> Result<i64, algo::Diagnostic> {
    match args.get(index) {
        Some(Value::Integer(v)) => Ok(*v),
        _ => Err(algo::Diagnostic::runtime("expected integer", span)),
    }
}
fn number(args: &[Value], index: usize, span: algo::lexer::Span) -> Result<f32, algo::Diagnostic> {
    match args.get(index) {
        Some(Value::Real(v)) if v.is_finite() && (*v as f32).is_finite() => Ok(*v as f32),
        Some(Value::Integer(v)) if (*v as f32).is_finite() => Ok(*v as f32),
        _ => Err(algo::Diagnostic::runtime("expected finite number", span)),
    }
}
fn vector(
    args: &[Value],
    index: usize,
    span: algo::lexer::Span,
) -> Result<[f32; 2], algo::Diagnostic> {
    let Some(Value::Struct(v)) = args.get(index) else {
        return Err(algo::Diagnostic::runtime("expected Vector2", span));
    };
    if !v.type_name.eq_ignore_ascii_case("Vector2") {
        return Err(algo::Diagnostic::runtime("expected Vector2", span));
    }
    let get = |k: &str| match v.fields.get(k) {
        Some(Value::Real(n)) if n.is_finite() && (*n as f32).is_finite() => Some(*n as f32),
        Some(Value::Integer(n)) if (*n as f32).is_finite() => Some(*n as f32),
        _ => None,
    };
    match (get("x"), get("y")) {
        (Some(x), Some(y)) => Ok([x, y]),
        _ => Err(algo::Diagnostic::runtime("invalid Vector2 value", span)),
    }
}
fn color(
    args: &[Value],
    index: usize,
    span: algo::lexer::Span,
) -> Result<[f32; 4], algo::Diagnostic> {
    let Some(Value::Struct(v)) = args.get(index) else {
        return Err(algo::Diagnostic::runtime("expected Color", span));
    };
    if !v.type_name.eq_ignore_ascii_case("Color") {
        return Err(algo::Diagnostic::runtime("expected Color", span));
    }
    let get = |k: &str| match v.fields.get(k) {
        Some(Value::Integer(n)) if (0..=255).contains(n) => Some(*n as u8),
        _ => None,
    };
    match (get("r"), get("g"), get("b"), get("a")) {
        (Some(r), Some(g), Some(b), Some(a)) => Ok(crate::Color::rgba(r, g, b, a).linear()),
        _ => Err(algo::Diagnostic::runtime("invalid Color value", span)),
    }
}

pub fn register_shader_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    let shader = ty("Shader");
    let texture = ty("Texture");
    let slot = simple(SimpleType::Integer);
    let real = simple(SimpleType::Real);
    let string = simple(SimpleType::String);
    let boolean = simple(SimpleType::Boolean);
    {
        let r = resources.clone();
        registry.register_typed(
            "LoadShader",
            vec![string],
            Some(shader.clone()),
            move |ctx, args, span| {
                let Some(Value::String(path)) = args.first() else {
                    return Err(algo::Diagnostic::runtime(
                        "LoadShader expects a WGSL file path",
                        span,
                    ));
                };
                let path = {
                    let p = std::path::Path::new(path);
                    if p.is_absolute() {
                        p.to_path_buf()
                    } else {
                        ctx.working_directory().join(p)
                    }
                };
                let source = std::fs::read_to_string(&path).map_err(|e| {
                    algo::Diagnostic::runtime(
                        format!("could not read WGSL file '{}': {e}", path.display()),
                        span,
                    )
                })?;
                let id = r
                    .borrow_mut()
                    .shaders
                    .create(source)
                    .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                Ok(crate::registration::handle_value("Shader", id))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "UnloadShader",
            vec![shader.clone()],
            None,
            move |_, args, span| {
                let id = handle(args, 0, "Shader", span)?;
                r.borrow_mut()
                    .shaders
                    .destroy(id)
                    .map_err(|e| err(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
        let r = resources.clone();
        registry.register_typed(
            "IsShaderValid",
            vec![shader.clone()],
            Some(boolean),
            move |_, args, _| {
                let Ok(id) = handle(args, 0, "Shader", algo::lexer::Span::new(0, 0)) else {
                    return Ok(Value::Boolean(false));
                };
                Ok(Value::Boolean(r.borrow().shaders.is_valid(id)))
            },
        )?;
    }
    {
        let state = scene.clone();
        let r = resources.clone();
        registry.register_typed(
            "SetShader",
            vec![shader.clone()],
            None,
            move |_, args, span| {
                let id = handle(args, 0, "Shader", span)?;
                let snapshot = r.borrow().shaders.snapshot(id).map_err(|e| err(e, span))?;
                state.borrow_mut().active_shader = Some(snapshot);
                Ok(Value::Boolean(true))
            },
        )?;
        let state = scene.clone();
        let r = resources.clone();
        registry.register_typed(
            "BeginShaderMode",
            vec![shader.clone()],
            None,
            move |_, args, span| {
                let id = handle(args, 0, "Shader", span)?;
                let snapshot = r.borrow().shaders.snapshot(id).map_err(|e| err(e, span))?;
                state.borrow_mut().begin_shader_mode(snapshot);
                Ok(Value::Boolean(true))
            },
        )?;
        let state = scene.clone();
        registry.register_typed("EndShaderMode", vec![], None, move |_, _, span| {
            if !state.borrow_mut().end_shader_mode() {
                return Err(algo::Diagnostic::runtime(
                    "EndShaderMode called without BeginShaderMode",
                    span,
                ));
            }
            Ok(Value::Boolean(true))
        })?;
    }
    for (name, mode) in [
        ("SetShaderFloat", 0u8),
        ("SetShaderVector", 1),
        ("SetShaderColor", 2),
    ] {
        let r = resources.clone();
        let state = scene.clone();
        let params = if mode == 0 {
            vec![shader.clone(), slot.clone(), real.clone()]
        } else if mode == 1 {
            vec![shader.clone(), slot.clone(), ty("Vector2")]
        } else {
            vec![shader.clone(), slot.clone(), ty("Color")]
        };
        registry.register_typed(name, params, None, move |_, args, span| {
            let id = handle(args, 0, "Shader", span)?;
            let index = integer(args, 1, span)?;
            {
                let mut rr = r.borrow_mut();
                let result = match mode {
                    0 => rr.shaders.set_float(id, index, number(args, 2, span)?),
                    1 => rr.shaders.set_vector(id, index, vector(args, 2, span)?),
                    _ => rr.shaders.set_color(id, index, color(args, 2, span)?),
                };
                result.map_err(|e| err(e, span))?;
            }
            if state
                .borrow()
                .active_shader
                .as_ref()
                .is_some_and(|s| s.id == id)
            {
                state.borrow_mut().active_shader = r.borrow().shaders.snapshot(id).ok();
            }
            Ok(Value::Boolean(true))
        })?;
    }
    {
        let r = resources.clone();
        let state = scene.clone();
        registry.register_typed(
            "SetShaderTexture",
            vec![shader.clone(), texture],
            None,
            move |_, args, span| {
                let id = handle(args, 0, "Shader", span)?;
                let texture_id = handle(args, 1, "Texture", span)?;
                let tex: TextureResource = r
                    .borrow()
                    .texture(texture_id)
                    .map_err(|e| {
                        algo::Diagnostic::runtime(format!("invalid Texture handle: {e:?}"), span)
                    })?
                    .clone();
                r.borrow_mut()
                    .shaders
                    .set_texture(id, tex)
                    .map_err(|e| err(e, span))?;
                if state
                    .borrow()
                    .active_shader
                    .as_ref()
                    .is_some_and(|s| s.id == id)
                {
                    state.borrow_mut().active_shader = r.borrow().shaders.snapshot(id).ok();
                }
                Ok(Value::Boolean(true))
            },
        )?;
        let r = resources.clone();
        let state = scene.clone();
        registry.register_typed(
            "ClearShaderTexture",
            vec![shader.clone()],
            None,
            move |_, args, span| {
                let id = handle(args, 0, "Shader", span)?;
                r.borrow_mut()
                    .shaders
                    .clear_texture(id)
                    .map_err(|e| err(e, span))?;
                if state
                    .borrow()
                    .active_shader
                    .as_ref()
                    .is_some_and(|s| s.id == id)
                {
                    state.borrow_mut().active_shader = r.borrow().shaders.snapshot(id).ok();
                }
                Ok(Value::Boolean(true))
            },
        )?;
    }
    Ok(())
}
