//! Algo bindings for ordered post-processing effects.
use crate::{
    application::SharedScene,
    post_processing::{EffectKind, PostError},
};
use algo::{
    NativeRegistry,
    interpreter::Value,
    types::{DeclaredType, SimpleType},
};

fn ty(name: &str) -> DeclaredType {
    DeclaredType::Struct(name.into())
}
fn simple(value: SimpleType) -> DeclaredType {
    DeclaredType::Simple(value)
}
fn effect_id(args: &[Value], span: algo::lexer::Span) -> Result<i64, algo::Diagnostic> {
    let Some(Value::Struct(value)) = args.first() else {
        return Err(algo::Diagnostic::runtime(
            "expected PostProcessingEffect handle",
            span,
        ));
    };
    if !value.type_name.eq_ignore_ascii_case("PostProcessingEffect") {
        return Err(algo::Diagnostic::runtime(
            "expected PostProcessingEffect handle",
            span,
        ));
    }
    match value.fields.get("id") {
        Some(Value::Integer(id)) => Ok(*id),
        _ => Err(algo::Diagnostic::runtime(
            "invalid PostProcessingEffect handle",
            span,
        )),
    }
}
fn error(error: PostError, span: algo::lexer::Span) -> algo::Diagnostic {
    algo::Diagnostic::runtime(format!("A2D post-processing: {error:?}"), span)
}
fn handle(id: i64) -> Value {
    let mut fields = std::collections::HashMap::new();
    fields.insert("id".into(), Value::Integer(id));
    Value::Struct(algo::interpreter::StructValue {
        type_name: "PostProcessingEffect".into(),
        fields,
    })
}

pub fn register_post_processing_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    registry.register_typed("InitializePostProcessing", vec![], None, move |_, _, _| {
        resources.borrow_mut().post_processing.initialize();
        Ok(Value::Boolean(true))
    })?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed("ClosePostProcessing", vec![], None, move |_, _, _| {
        resources.borrow_mut().post_processing.close();
        Ok(Value::Boolean(true))
    })?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "SetPostProcessingEnabled",
        vec![simple(SimpleType::Boolean)],
        None,
        move |_, args, span| {
            let Some(Value::Boolean(enabled)) = args.first() else {
                return Err(algo::Diagnostic::runtime(
                    "SetPostProcessingEnabled expects boolean",
                    span,
                ));
            };
            resources
                .borrow_mut()
                .post_processing
                .set_enabled(*enabled)
                .map_err(|e| error(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "IsPostProcessingEnabled",
        vec![],
        Some(simple(SimpleType::Boolean)),
        move |_, _, _| Ok(Value::Boolean(resources.borrow().post_processing.enabled())),
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed("AddPostProcessingEffect", vec![simple(SimpleType::String)], Some(ty("PostProcessingEffect")), move |_, args, span| {
        let Some(Value::String(name)) = args.first() else {
            return Err(algo::Diagnostic::runtime("AddPostProcessingEffect expects an effect name", span));
        };
        let kind = EffectKind::parse(name).ok_or_else(|| algo::Diagnostic::runtime(
            "unknown effect; use Grayscale, Invert, BrightnessContrast, ColorAdjust, Blur, or Vignette", span))?;
        let id = resources.borrow_mut().post_processing.add(kind).map_err(|e| error(e, span))?;
        Ok(handle(id))
    })?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "RemovePostProcessingEffect",
        vec![ty("PostProcessingEffect")],
        None,
        move |_, args, span| {
            let id = effect_id(args, span)?;
            resources
                .borrow_mut()
                .post_processing
                .remove(id)
                .map_err(|e| error(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "IsPostProcessingEffectValid",
        vec![ty("PostProcessingEffect")],
        Some(simple(SimpleType::Boolean)),
        move |_, args, _| {
            Ok(Value::Boolean(
                effect_id(args, algo::lexer::Span::new(0, 0))
                    .is_ok_and(|id| resources.borrow().post_processing.is_valid(id)),
            ))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "ClearPostProcessingEffects",
        vec![],
        None,
        move |_, _, _| {
            resources.borrow_mut().post_processing.clear();
            Ok(Value::Boolean(true))
        },
    )?;
    let resources = scene.borrow().resources.clone();
    registry.register_typed(
        "SetPostProcessingParameter",
        vec![
            ty("PostProcessingEffect"),
            simple(SimpleType::Integer),
            simple(SimpleType::Real),
        ],
        None,
        move |_, args, span| {
            let id = effect_id(args, span)?;
            let Some(Value::Integer(slot)) = args.get(1) else {
                return Err(algo::Diagnostic::runtime("expected parameter slot", span));
            };
            let value = match args.get(2) {
                Some(Value::Real(value)) => *value as f32,
                Some(Value::Integer(value)) => *value as f32,
                _ => {
                    return Err(algo::Diagnostic::runtime(
                        "expected numeric effect parameter",
                        span,
                    ));
                }
            };
            resources
                .borrow_mut()
                .post_processing
                .set_parameter(id, *slot, value)
                .map_err(|e| error(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let state = scene.clone();
    let resources = scene.borrow().resources.clone();
    registry.register_typed("BeginPostProcessing", vec![], None, move |_, _, span| {
        if !resources.borrow().post_processing.initialized() {
            return Err(error(PostError::NotInitialized, span));
        }
        if resources.borrow().post_processing.enabled() {
            state.borrow_mut().begin_post_processing();
        }
        Ok(Value::Boolean(true))
    })?;
    let state = scene.clone();
    let resources = scene.borrow().resources.clone();
    registry.register_typed("ApplyPostProcessing", vec![], None, move |_, _, span| {
        if !resources.borrow().post_processing.initialized() {
            return Err(error(PostError::NotInitialized, span));
        }
        if resources.borrow().post_processing.enabled() {
            if !state.borrow().post_process_capture {
                return Err(algo::Diagnostic::runtime(
                    "ApplyPostProcessing called without BeginPostProcessing",
                    span,
                ));
            }
            let effects = resources.borrow().post_processing.snapshots();
            state.borrow_mut().apply_post_processing(effects);
        }
        Ok(Value::Boolean(true))
    })?;
    Ok(())
}
