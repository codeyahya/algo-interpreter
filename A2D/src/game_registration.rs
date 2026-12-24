//! Native API and callback scheduling for the optional game runtime.
use crate::{
    application::SharedScene,
    game::{GameError, ResourceOwner},
    images::Resources,
};
use algo::{
    Diagnostic, NativeContext, NativeRegistry,
    interpreter::{StructValue, Value},
    lexer::Span,
    types::{DeclaredType, SimpleType},
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

fn custom(name: &str) -> DeclaredType {
    DeclaredType::Struct(name.into())
}
fn simple(t: SimpleType) -> DeclaredType {
    DeclaredType::Simple(t)
}
fn real() -> DeclaredType {
    simple(SimpleType::Real)
}
fn err(e: GameError, span: Span) -> Diagnostic {
    Diagnostic::runtime(format!("A2D game runtime: {e:?}"), span)
}
fn handle(a: &[Value], i: usize, kind: &str, span: Span) -> Result<i64, Diagnostic> {
    let Some(Value::Struct(v)) = a.get(i) else {
        return Err(Diagnostic::runtime(format!("expected {kind} handle"), span));
    };
    if !v.type_name.eq_ignore_ascii_case(kind) {
        return Err(Diagnostic::runtime(format!("expected {kind} handle"), span));
    }
    match v.fields.get("id") {
        Some(Value::Integer(id)) if *id != 0 => Ok(*id),
        _ => Err(Diagnostic::runtime(format!("invalid {kind} handle"), span)),
    }
}
fn string(a: &[Value], i: usize, span: Span) -> Result<String, Diagnostic> {
    match a.get(i) {
        Some(Value::String(v)) => Ok(v.clone()),
        _ => Err(Diagnostic::runtime("expected string", span)),
    }
}
fn boolean(a: &[Value], i: usize, span: Span) -> Result<bool, Diagnostic> {
    match a.get(i) {
        Some(Value::Boolean(v)) => Ok(*v),
        _ => Err(Diagnostic::runtime("expected boolean", span)),
    }
}
fn number(a: &[Value], i: usize, span: Span) -> Result<f64, Diagnostic> {
    match a.get(i) {
        Some(Value::Real(v)) if v.is_finite() => Ok(*v),
        Some(Value::Integer(v)) => Ok(*v as f64),
        _ => Err(Diagnostic::runtime("expected finite number", span)),
    }
}
fn vector(a: &[Value], i: usize, span: Span) -> Result<[f32; 2], Diagnostic> {
    let Some(Value::Struct(v)) = a.get(i) else {
        return Err(Diagnostic::runtime("expected Vector2", span));
    };
    if !v.type_name.eq_ignore_ascii_case("Vector2") {
        return Err(Diagnostic::runtime("expected Vector2", span));
    }
    let get = |k: &str| match v.fields.get(k) {
        Some(Value::Real(n)) if n.is_finite() && (*n as f32).is_finite() => Some(*n as f32),
        Some(Value::Integer(n)) if (*n as f32).is_finite() => Some(*n as f32),
        _ => None,
    };
    Ok([
        get("x").ok_or_else(|| Diagnostic::runtime("invalid Vector2", span))?,
        get("y").ok_or_else(|| Diagnostic::runtime("invalid Vector2", span))?,
    ])
}
fn value(name: &str, id: i64) -> Value {
    let mut fields = HashMap::new();
    fields.insert("id".into(), Value::Integer(id));
    Value::Struct(StructValue {
        type_name: name.into(),
        fields,
    })
}
fn vector_value(v: [f32; 2]) -> Value {
    let mut fields = HashMap::new();
    fields.insert("x".into(), Value::Real(v[0] as f64));
    fields.insert("y".into(), Value::Real(v[1] as f64));
    Value::Struct(StructValue {
        type_name: "Vector2".into(),
        fields,
    })
}
fn optional_callback(
    context: &mut NativeContext<'_>,
    name: &str,
    params: &[DeclaredType],
    span: Span,
) -> Result<Option<String>, Diagnostic> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(None);
    }
    context.validate_procedure_callback(name, params, span)?;
    Ok(Some(name.to_string()))
}
fn invoke(
    context: &mut NativeContext<'_>,
    callback: &Option<String>,
    args: &[Value],
    span: Span,
) -> Result<(), Diagnostic> {
    if let Some(name) = callback {
        context.invoke_procedure_callback(name, args, span)?;
    }
    Ok(())
}
fn update_arg(dt: f64) -> [Value; 1] {
    [Value::Real(dt)]
}
fn cleanup_textures(resources: &mut Resources, ids: Vec<i64>) {
    for id in ids {
        let _ = resources.unload_texture(id);
    }
}

pub fn register_game_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    let r = resources.clone();
    registry.register_typed("InitializeGameRuntime", vec![], None, move |_, a, span| {
        if !a.is_empty() {
            return Err(Diagnostic::runtime(
                "InitializeGameRuntime expects no arguments",
                span,
            ));
        }
        r.borrow_mut().game.initialize().map_err(|e| err(e, span))?;
        Ok(Value::Boolean(true))
    })?;
    let r = resources.clone();
    registry.register_typed("ShutdownGameRuntime", vec![], None, move |ctx, a, span| {
        if !a.is_empty() {
            return Err(Diagnostic::runtime(
                "ShutdownGameRuntime expects no arguments",
                span,
            ));
        }
        shutdown_resources(&r, ctx, span)?;
        Ok(Value::Boolean(true))
    })?;
    let r = resources.clone();
    registry.register_typed(
        "IsGameRuntimeInitialized",
        vec![],
        Some(simple(SimpleType::Boolean)),
        move |_, a, span| {
            if !a.is_empty() {
                return Err(Diagnostic::runtime(
                    "IsGameRuntimeInitialized expects no arguments",
                    span,
                ));
            }
            Ok(Value::Boolean(r.borrow().game.is_initialized()))
        },
    )?;

    let r = resources.clone();
    registry.register_typed(
        "RegisterGameState",
        vec![simple(SimpleType::String); 6],
        Some(custom("GameState")),
        move |ctx, a, span| {
            let name = string(a, 0, span)?;
            let enter = optional_callback(ctx, &string(a, 1, span)?, &[], span)?;
            let update = optional_callback(ctx, &string(a, 2, span)?, &[real()], span)?;
            let fixed = optional_callback(ctx, &string(a, 3, span)?, &[real()], span)?;
            let draw = optional_callback(ctx, &string(a, 4, span)?, &[], span)?;
            let exit = optional_callback(ctx, &string(a, 5, span)?, &[], span)?;
            let id = r
                .borrow_mut()
                .game
                .register_state(name, enter, update, fixed, draw, exit)
                .map_err(|e| err(e, span))?;
            Ok(value("GameState", id))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "PushGameState",
        vec![
            custom("GameState"),
            simple(SimpleType::Boolean),
            simple(SimpleType::Boolean),
        ],
        None,
        move |ctx, a, span| {
            let id = handle(a, 0, "GameState", span)?;
            let render = boolean(a, 1, span)?;
            let update = boolean(a, 2, span)?;
            let enter = {
                let res = r.borrow();
                res.game.state(id).map_err(|e| err(e, span))?.enter.clone()
            };
            r.borrow_mut()
                .game
                .push_state(id, render, update)
                .map_err(|e| err(e, span))?;
            if let Err(e) = invoke(ctx, &enter, &[], span) {
                let _ = r.borrow_mut().game.pop_state();
                let released = { r.borrow_mut().game.release_state_resources(id) };
                if let Ok(ids) = released {
                    let mut resources = r.borrow_mut();
                    cleanup_textures(&mut resources, ids);
                }
                return Err(e);
            }
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "ReplaceGameState",
        vec![
            custom("GameState"),
            simple(SimpleType::Boolean),
            simple(SimpleType::Boolean),
        ],
        None,
        move |ctx, a, span| {
            let id = handle(a, 0, "GameState", span)?;
            let render = boolean(a, 1, span)?;
            let update = boolean(a, 2, span)?;
            let old = {
                let res = r.borrow();
                res.game
                    .top_state()
                    .map(|old| {
                        res.game.state(old).map(|s| {
                            (
                                old,
                                s.exit.clone(),
                                s.enter.clone(),
                                res.game.top_state_policy().unwrap_or((true, true)),
                            )
                        })
                    })
                    .transpose()
                    .map_err(|e| err(e, span))?
            };
            if let Some((_, exit, _, _)) = &old {
                invoke(ctx, exit, &[], span)?;
            }
            let enter = {
                let res = r.borrow();
                res.game.state(id).map_err(|e| err(e, span))?.enter.clone()
            };
            let previous = r
                .borrow_mut()
                .game
                .replace_state(id, render, update)
                .map_err(|e| err(e, span))?;
            if let Err(e) = invoke(ctx, &enter, &[], span) {
                let _ = r.borrow_mut().game.pop_state();
                let released = { r.borrow_mut().game.release_state_resources(id) };
                if let Ok(ids) = released {
                    let mut resources = r.borrow_mut();
                    cleanup_textures(&mut resources, ids);
                }
                if let Some((old, _, enter_old, policy)) = old {
                    let _ = r.borrow_mut().game.push_state(old, policy.0, policy.1);
                    let _ = invoke(ctx, &enter_old, &[], span);
                }
                return Err(e);
            }
            if let Some(previous) = previous {
                let ids = r
                    .borrow_mut()
                    .game
                    .release_state_resources(previous)
                    .map_err(|e| err(e, span))?;
                cleanup_textures(&mut r.borrow_mut(), ids);
            }
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed("PopGameState", vec![], None, move |ctx, a, span| {
        if !a.is_empty() {
            return Err(Diagnostic::runtime(
                "PopGameState expects no arguments",
                span,
            ));
        }
        let top = r
            .borrow()
            .game
            .top_state()
            .ok_or_else(|| Diagnostic::runtime("game state stack is empty", span))?;
        let exit = {
            r.borrow()
                .game
                .state(top)
                .map_err(|e| err(e, span))?
                .exit
                .clone()
        };
        invoke(ctx, &exit, &[], span)?;
        r.borrow_mut().game.pop_state().map_err(|e| err(e, span))?;
        let ids = r
            .borrow_mut()
            .game
            .release_state_resources(top)
            .map_err(|e| err(e, span))?;
        let mut resources = r.borrow_mut();
        cleanup_textures(&mut resources, ids);
        Ok(Value::Boolean(true))
    })?;
    let r = resources.clone();
    registry.register_typed(
        "GetCurrentGameState",
        vec![],
        Some(custom("GameState")),
        move |_, a, span| {
            if !a.is_empty() {
                return Err(Diagnostic::runtime(
                    "GetCurrentGameState expects no arguments",
                    span,
                ));
            }
            Ok(value("GameState", r.borrow().game.top_state().unwrap_or(0)))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "DestroyGameState",
        vec![custom("GameState")],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "GameState", span)?;
            let mut res = r.borrow_mut();
            let textures = res.game.destroy_state(id).map_err(|e| err(e, span))?;
            cleanup_textures(&mut res, textures);
            Ok(Value::Boolean(true))
        },
    )?;
    for (name, paused) in [("PauseGameState", true), ("ResumeGameState", false)] {
        let r = resources.clone();
        registry.register_typed(name, vec![custom("GameState")], None, move |_, a, span| {
            let id = handle(a, 0, "GameState", span)?;
            r.borrow_mut()
                .game
                .set_state_paused(id, paused)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        })?;
    }
    for (name, active) in [("SetGameStateInputEnabled", true)] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![custom("GameState"), simple(SimpleType::Boolean)],
            None,
            move |_, a, span| {
                let id = handle(a, 0, "GameState", span)?;
                let enabled = boolean(a, 1, span)?;
                let _ = active;
                r.borrow_mut()
                    .game
                    .set_state_input(id, enabled)
                    .map_err(|e| err(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    let r = resources.clone();
    registry.register_typed(
        "IsGameStateActive",
        vec![custom("GameState")],
        Some(simple(SimpleType::Boolean)),
        move |_, a, span| {
            let id = handle(a, 0, "GameState", span)?;
            let res = r.borrow();
            res.game.state(id).map_err(|e| err(e, span))?;
            Ok(Value::Boolean(res.game.state_is_active(id)))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "IsGameStateInputActive",
        vec![custom("GameState")],
        Some(simple(SimpleType::Boolean)),
        move |_, a, span| {
            let id = handle(a, 0, "GameState", span)?;
            let res = r.borrow();
            res.game.state(id).map_err(|e| err(e, span))?;
            Ok(Value::Boolean(res.game.state_input_active(id)))
        },
    )?;

    let r = resources.clone();
    registry.register_typed(
        "RegisterGameScene",
        vec![simple(SimpleType::String); 6],
        Some(custom("GameScene")),
        move |ctx, a, span| {
            let name = string(a, 0, span)?;
            let load = optional_callback(ctx, &string(a, 1, span)?, &[], span)?;
            let unload = optional_callback(ctx, &string(a, 2, span)?, &[], span)?;
            let update = optional_callback(ctx, &string(a, 3, span)?, &[real()], span)?;
            let fixed = optional_callback(ctx, &string(a, 4, span)?, &[real()], span)?;
            let draw = optional_callback(ctx, &string(a, 5, span)?, &[], span)?;
            let id = r
                .borrow_mut()
                .game
                .register_scene(name, load, unload, update, fixed, draw)
                .map_err(|e| err(e, span))?;
            Ok(value("GameScene", id))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "LoadGameScene",
        vec![custom("GameScene")],
        None,
        move |ctx, a, span| {
            let id = handle(a, 0, "GameScene", span)?;
            load_scene(&r, ctx, id, span)?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "UnloadGameScene",
        vec![custom("GameScene")],
        None,
        move |ctx, a, span| {
            let id = handle(a, 0, "GameScene", span)?;
            if r.borrow().game.active_scene() == Some(id) {
                return Err(Diagnostic::runtime("cannot unload the active scene", span));
            }
            let (loaded, cb) = {
                let res = r.borrow();
                let s = res.game.scene(id).map_err(|e| err(e, span))?;
                (s.loaded, s.unload.clone())
            };
            if loaded {
                invoke(ctx, &cb, &[], span)?;
                let mut res = r.borrow_mut();
                res.game
                    .set_scene_loaded(id, false)
                    .map_err(|e| err(e, span))?;
                let ids = res
                    .game
                    .release_scene_resources(id)
                    .map_err(|e| err(e, span))?;
                cleanup_textures(&mut res, ids);
            }
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "DestroyGameScene",
        vec![custom("GameScene")],
        None,
        move |ctx, a, span| {
            let id = handle(a, 0, "GameScene", span)?;
            if r.borrow().game.active_scene() == Some(id) {
                return Err(Diagnostic::runtime(
                    "switch away before destroying the active scene",
                    span,
                ));
            }
            let (loaded, unload) = {
                let res = r.borrow();
                let s = res.game.scene(id).map_err(|e| err(e, span))?;
                (s.loaded, s.unload.clone())
            };
            if loaded {
                invoke(ctx, &unload, &[], span)?;
            }
            let mut res = r.borrow_mut();
            let textures = res.game.destroy_scene(id).map_err(|e| err(e, span))?;
            cleanup_textures(&mut res, textures);
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "SwitchGameScene",
        vec![custom("GameScene")],
        None,
        move |ctx, a, span| {
            let id = handle(a, 0, "GameScene", span)?;
            switch_scene(&r, ctx, id, span)?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "IsGameSceneActive",
        vec![custom("GameScene")],
        Some(simple(SimpleType::Boolean)),
        move |_, a, span| {
            let id = handle(a, 0, "GameScene", span)?;
            let res = r.borrow();
            res.game.scene(id).map_err(|e| err(e, span))?;
            Ok(Value::Boolean(res.game.active_scene() == Some(id)))
        },
    )?;

    let r = resources.clone();
    registry.register_typed(
        "RegisterGameLevel",
        vec![simple(SimpleType::String), custom("GameScene")],
        Some(custom("GameLevel")),
        move |_, a, span| {
            let id = r
                .borrow_mut()
                .game
                .register_level(string(a, 0, span)?, handle(a, 1, "GameScene", span)?)
                .map_err(|e| err(e, span))?;
            Ok(value("GameLevel", id))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "LoadGameLevel",
        vec![custom("GameLevel")],
        None,
        move |ctx, a, span| {
            let id = handle(a, 0, "GameLevel", span)?;
            let target = r.borrow().game.level(id).map_err(|e| err(e, span))?.scene;
            switch_scene(&r, ctx, target, span)?;
            r.borrow_mut()
                .game
                .set_current_level(id)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "CompleteGameLevel",
        vec![custom("GameLevel")],
        None,
        move |_, a, span| {
            r.borrow_mut()
                .game
                .complete_level(handle(a, 0, "GameLevel", span)?)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "IsGameLevelComplete",
        vec![custom("GameLevel")],
        Some(simple(SimpleType::Boolean)),
        move |_, a, span| {
            Ok(Value::Boolean(
                r.borrow()
                    .game
                    .level_complete(handle(a, 0, "GameLevel", span)?)
                    .map_err(|e| err(e, span))?,
            ))
        },
    )?;
    for (name, direction) in [("NextGameLevel", 1isize), ("PreviousGameLevel", -1)] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![],
            Some(simple(SimpleType::Boolean)),
            move |ctx, a, span| {
                if !a.is_empty() {
                    return Err(Diagnostic::runtime(
                        format!("{name} expects no arguments"),
                        span,
                    ));
                }
                let old = r.borrow().game.current_level();
                let next = r
                    .borrow_mut()
                    .game
                    .move_level(direction)
                    .map_err(|e| err(e, span))?;
                let Some(id) = next else {
                    return Ok(Value::Boolean(false));
                };
                let target = r.borrow().game.level(id).map_err(|e| err(e, span))?.scene;
                if let Err(e) = switch_scene(&r, ctx, target, span) {
                    if let Some(old) = old {
                        let _ = r.borrow_mut().game.set_current_level(old);
                    }
                    return Err(e);
                }
                Ok(Value::Boolean(true))
            },
        )?;
    }
    let r = resources.clone();
    registry.register_typed(
        "GetCurrentGameLevel",
        vec![],
        Some(custom("GameLevel")),
        move |_, a, span| {
            if !a.is_empty() {
                return Err(Diagnostic::runtime(
                    "GetCurrentGameLevel expects no arguments",
                    span,
                ));
            }
            Ok(value(
                "GameLevel",
                r.borrow().game.current_level().unwrap_or(0),
            ))
        },
    )?;

    let r = resources.clone();
    registry.register_typed(
        "CreateEntity",
        vec![
            simple(SimpleType::String),
            simple(SimpleType::String),
            simple(SimpleType::String),
        ],
        Some(custom("Entity")),
        move |ctx, a, span| {
            let name = string(a, 0, span)?;
            let update =
                optional_callback(ctx, &string(a, 1, span)?, &[custom("Entity"), real()], span)?;
            let draw = optional_callback(ctx, &string(a, 2, span)?, &[custom("Entity")], span)?;
            let id = r
                .borrow_mut()
                .game
                .create_entity(name, update, draw)
                .map_err(|e| err(e, span))?;
            Ok(value("Entity", id))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "DestroyEntity",
        vec![custom("Entity")],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Entity", span)?;
            let mut res = r.borrow_mut();
            let textures = res.game.destroy_entity(id).map_err(|e| err(e, span))?;
            cleanup_textures(&mut res, textures);
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "IsEntityValid",
        vec![custom("Entity")],
        Some(simple(SimpleType::Boolean)),
        move |_, a, span| {
            let id = handle(a, 0, "Entity", span)?;
            Ok(Value::Boolean(r.borrow().game.entity(id).is_ok()))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "GetEntityName",
        vec![custom("Entity")],
        Some(simple(SimpleType::String)),
        move |_, a, span| {
            let id = handle(a, 0, "Entity", span)?;
            Ok(Value::String(
                r.borrow()
                    .game
                    .entity(id)
                    .map_err(|e| err(e, span))?
                    .name
                    .clone(),
            ))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "SetEntityTag",
        vec![custom("Entity"), simple(SimpleType::String)],
        None,
        move |_, a, span| {
            let id = handle(a, 0, "Entity", span)?;
            r.borrow_mut()
                .game
                .entity_mut(id)
                .map_err(|e| err(e, span))?
                .tag = string(a, 1, span)?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "GetEntityTag",
        vec![custom("Entity")],
        Some(simple(SimpleType::String)),
        move |_, a, span| {
            let id = handle(a, 0, "Entity", span)?;
            Ok(Value::String(
                r.borrow()
                    .game
                    .entity(id)
                    .map_err(|e| err(e, span))?
                    .tag
                    .clone(),
            ))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "GetEntityCount",
        vec![],
        Some(simple(SimpleType::Integer)),
        move |_, _, _| Ok(Value::Integer(r.borrow().game.entity_ids().len() as i64)),
    )?;
    let r = resources.clone();
    registry.register_typed(
        "GetEntityAt",
        vec![simple(SimpleType::Integer)],
        Some(custom("Entity")),
        move |_, a, span| {
            let index = number(a, 0, span)?;
            if index < 0. || index.fract() != 0. {
                return Err(Diagnostic::runtime(
                    "entity index must be a nonnegative integer",
                    span,
                ));
            }
            let id = r
                .borrow()
                .game
                .entity_ids()
                .get(index as usize)
                .copied()
                .unwrap_or(0);
            Ok(value("Entity", id))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "SetEntityParent",
        vec![custom("Entity"), custom("Entity")],
        None,
        move |_, a, span| {
            r.borrow_mut()
                .game
                .set_parent(
                    handle(a, 0, "Entity", span)?,
                    Some(handle(a, 1, "Entity", span)?),
                )
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "ClearEntityParent",
        vec![custom("Entity")],
        None,
        move |_, a, span| {
            r.borrow_mut()
                .game
                .set_parent(handle(a, 0, "Entity", span)?, None)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    for (name, field) in [
        ("SetEntityPosition", 0u8),
        ("SetEntityRotation", 1),
        ("SetEntityScale", 2),
    ] {
        let r = resources.clone();
        let ty = if field == 1 {
            real()
        } else {
            custom("Vector2")
        };
        registry.register_typed(name, vec![custom("Entity"), ty], None, move |_, a, span| {
            let id = handle(a, 0, "Entity", span)?;
            let mut rt = r.borrow_mut();
            let e = rt.game.entity_mut(id).map_err(|e| err(e, span))?;
            match field {
                0 => e.transform.position = vector(a, 1, span)?,
                1 => {
                    let x = number(a, 1, span)? as f32;
                    if !x.is_finite() {
                        return Err(Diagnostic::runtime("rotation must be finite", span));
                    }
                    e.transform.rotation = x;
                }
                _ => {
                    let x = vector(a, 1, span)?;
                    if x[0] <= 0. || x[1] <= 0. {
                        return Err(Diagnostic::runtime("entity scale must be positive", span));
                    }
                    e.transform.scale = x;
                }
            }
            Ok(Value::Boolean(true))
        })?;
    }
    for (name, field) in [
        ("GetEntityWorldPosition", 0u8),
        ("GetEntityWorldRotation", 1),
        ("GetEntityWorldScale", 2),
    ] {
        let r = resources.clone();
        let ty = if field == 1 {
            real()
        } else {
            custom("Vector2")
        };
        registry.register_typed(name, vec![custom("Entity")], Some(ty), move |_, a, span| {
            let t = r
                .borrow()
                .game
                .world_transform(handle(a, 0, "Entity", span)?)
                .map_err(|e| err(e, span))?;
            Ok(if field == 0 {
                vector_value(t.position)
            } else if field == 1 {
                Value::Real(t.rotation as f64)
            } else {
                vector_value(t.scale)
            })
        })?;
    }
    let r = resources.clone();
    registry.register_typed(
        "TrackGameStateTexture",
        vec![
            custom("GameState"),
            custom("Texture"),
            simple(SimpleType::Boolean),
        ],
        None,
        move |_, a, span| {
            let state = handle(a, 0, "GameState", span)?;
            let texture = handle(a, 1, "Texture", span)?;
            let owns = boolean(a, 2, span)?;
            let mut res = r.borrow_mut();
            res.texture(texture)
                .map_err(|_| Diagnostic::runtime("invalid Texture handle", span))?;
            res.game
                .track_texture(ResourceOwner::State(state), texture, owns)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "TrackSceneTexture",
        vec![
            custom("GameScene"),
            custom("Texture"),
            simple(SimpleType::Boolean),
        ],
        None,
        move |_, a, span| {
            let scene = handle(a, 0, "GameScene", span)?;
            let texture = handle(a, 1, "Texture", span)?;
            let owns = boolean(a, 2, span)?;
            let mut res = r.borrow_mut();
            res.texture(texture)
                .map_err(|_| Diagnostic::runtime("invalid Texture handle", span))?;
            res.game
                .track_texture(ResourceOwner::Scene(scene), texture, owns)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "TrackEntityTexture",
        vec![
            custom("Entity"),
            custom("Texture"),
            simple(SimpleType::Boolean),
        ],
        None,
        move |_, a, span| {
            let entity = handle(a, 0, "Entity", span)?;
            let texture = handle(a, 1, "Texture", span)?;
            let owns = boolean(a, 2, span)?;
            let mut res = r.borrow_mut();
            res.texture(texture)
                .map_err(|_| Diagnostic::runtime("invalid Texture handle", span))?;
            res.game
                .track_texture(ResourceOwner::Entity(entity), texture, owns)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;

    for (name, paused) in [("PauseGame", true), ("ResumeGame", false)] {
        let r = resources.clone();
        registry.register_typed(name, vec![], None, move |_, a, span| {
            if !a.is_empty() {
                return Err(Diagnostic::runtime(
                    format!("{name} expects no arguments"),
                    span,
                ));
            }
            r.borrow_mut()
                .game
                .set_paused(paused)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        })?;
    }
    let r = resources.clone();
    registry.register_typed(
        "IsGamePaused",
        vec![],
        Some(simple(SimpleType::Boolean)),
        move |_, _, _| Ok(Value::Boolean(r.borrow().game.is_paused())),
    )?;
    let r = resources.clone();
    registry.register_typed("SetGameTimeScale", vec![real()], None, move |_, a, span| {
        let scale = number(a, 0, span)?;
        let mut res = r.borrow_mut();
        let fixed = res.game.fixed_delta();
        let max = res.game.max_fixed_updates();
        res.game
            .configure_time(scale, fixed, max)
            .map_err(|e| err(e, span))?;
        Ok(Value::Boolean(true))
    })?;
    let r = resources.clone();
    registry.register_typed("GetGameTimeScale", vec![], Some(real()), move |_, _, _| {
        Ok(Value::Real(r.borrow().game.time_scale()))
    })?;
    let r = resources.clone();
    registry.register_typed("GetGameDeltaTime", vec![], Some(real()), move |_, _, _| {
        Ok(Value::Real(r.borrow().game.game_delta()))
    })?;
    let r = resources.clone();
    registry.register_typed("GetGameTime", vec![], Some(real()), move |_, _, _| {
        Ok(Value::Real(r.borrow().game.game_time()))
    })?;
    let r = resources.clone();
    registry.register_typed(
        "SetGameFixedTimeStep",
        vec![real(), simple(SimpleType::Integer)],
        None,
        move |_, a, span| {
            let step = number(a, 0, span)?;
            let max = number(a, 1, span)?;
            if max.fract() != 0. || max < 0. || max > u32::MAX as f64 {
                return Err(Diagnostic::runtime(
                    "maximum fixed updates must be an integer",
                    span,
                ));
            }
            let mut g = r.borrow_mut();
            let scale = g.game.time_scale();
            g.game
                .configure_time(scale, step, max as u32)
                .map_err(|e| err(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let r = resources.clone();
    registry.register_typed(
        "GetGameInterpolationAlpha",
        vec![],
        Some(real()),
        move |_, _, _| Ok(Value::Real(r.borrow().game.interpolation())),
    )?;
    Ok(())
}

fn load_scene(
    resources: &Rc<RefCell<Resources>>,
    ctx: &mut NativeContext<'_>,
    id: i64,
    span: Span,
) -> Result<(), Diagnostic> {
    let (loaded, cb) = {
        let res = resources.borrow();
        let s = res.game.scene(id).map_err(|e| err(e, span))?;
        (s.loaded, s.load.clone())
    };
    if !loaded {
        if let Err(error) = invoke(ctx, &cb, &[], span) {
            let cleanup = resources
                .borrow()
                .game
                .scene(id)
                .ok()
                .and_then(|s| s.unload.clone());
            let _ = invoke(ctx, &cleanup, &[], span);
            let mut res = resources.borrow_mut();
            let ids = res.game.release_scene_resources(id).unwrap_or_default();
            cleanup_textures(&mut res, ids);
            return Err(error);
        }
        resources
            .borrow_mut()
            .game
            .set_scene_loaded(id, true)
            .map_err(|e| err(e, span))?;
    }
    Ok(())
}
fn switch_scene(
    resources: &Rc<RefCell<Resources>>,
    ctx: &mut NativeContext<'_>,
    target: i64,
    span: Span,
) -> Result<(), Diagnostic> {
    resources
        .borrow_mut()
        .game
        .begin_scene_transition()
        .map_err(|e| err(e, span))?;
    let result = switch_scene_inner(resources, ctx, target, span);
    resources.borrow_mut().game.end_scene_transition();
    result
}
fn switch_scene_inner(
    resources: &Rc<RefCell<Resources>>,
    ctx: &mut NativeContext<'_>,
    target: i64,
    span: Span,
) -> Result<(), Diagnostic> {
    let old = resources.borrow().game.active_scene();
    if old == Some(target) {
        return Ok(());
    }
    load_scene(resources, ctx, target, span)?;
    if let Some(old) = old {
        let unload = {
            resources
                .borrow()
                .game
                .scene(old)
                .map_err(|e| err(e, span))?
                .unload
                .clone()
        };
        if let Err(e) = invoke(ctx, &unload, &[], span) {
            let cb = resources
                .borrow()
                .game
                .scene(target)
                .map_err(|x| err(x, span))?
                .unload
                .clone();
            let _ = invoke(ctx, &cb, &[], span);
            let mut res = resources.borrow_mut();
            let _ = res.game.set_scene_loaded(target, false);
            let ids = res.game.release_scene_resources(target).unwrap_or_default();
            cleanup_textures(&mut res, ids);
            return Err(e);
        }
        let mut res = resources.borrow_mut();
        res.game
            .set_scene_loaded(old, false)
            .map_err(|e| err(e, span))?;
        let ids = res
            .game
            .release_scene_resources(old)
            .map_err(|e| err(e, span))?;
        cleanup_textures(&mut res, ids);
    }
    resources
        .borrow_mut()
        .game
        .set_active_scene(Some(target))
        .map_err(|e| err(e, span))?;
    Ok(())
}

pub(crate) fn shutdown_game_runtime(
    scene: &SharedScene,
    ctx: &mut NativeContext<'_>,
    span: Span,
) -> Result<(), Diagnostic> {
    let resources = scene.borrow().resources.clone();
    shutdown_resources(&resources, ctx, span)
}
fn shutdown_resources(
    resources: &Rc<RefCell<Resources>>,
    ctx: &mut NativeContext<'_>,
    span: Span,
) -> Result<(), Diagnostic> {
    if !resources.borrow_mut().game.begin_shutdown() {
        return Ok(());
    }
    let (state_exits, scene_exit) = {
        let res = resources.borrow();
        let exits = res
            .game
            .render_state_ids()
            .into_iter()
            .rev()
            .filter_map(|id| res.game.state(id).ok().and_then(|s| s.exit.clone()))
            .collect::<Vec<_>>();
        let scene_exit = res
            .game
            .active_scene()
            .and_then(|id| res.game.scene(id).ok())
            .and_then(|s| s.unload.clone());
        (exits, scene_exit)
    };
    let mut first_error = None;
    for cb in state_exits {
        if let Err(e) = invoke(ctx, &Some(cb), &[], span) {
            if first_error.is_none() {
                first_error = Some(e);
            }
        }
    }
    if let Err(e) = invoke(ctx, &scene_exit, &[], span) {
        if first_error.is_none() {
            first_error = Some(e);
        }
    }
    let mut res = resources.borrow_mut();
    let ids = res.game.shutdown();
    cleanup_textures(&mut res, ids);
    if let Some(error) = first_error {
        Err(error)
    } else {
        Ok(())
    }
}

pub(crate) fn update_game_runtime(
    scene: &SharedScene,
    ctx: &mut NativeContext<'_>,
    real_dt: f64,
    span: Span,
) -> Result<f64, Diagnostic> {
    let resources = scene.borrow().resources.clone();
    let (frame, states, scene_callbacks, entities) = {
        let res = resources.borrow();
        if !res.game.is_initialized() {
            return Ok(real_dt);
        }
        let frame = res.game.last_frame();
        let mut states = Vec::new();
        for id in res.game.update_state_ids() {
            let s = res.game.state(id).map_err(|e| err(e, span))?;
            if !s.paused {
                states.push((s.update.clone(), s.fixed_update.clone()));
            }
        }
        let scene_callbacks = (frame.game_delta > 0.)
            .then(|| {
                res.game
                    .active_scene()
                    .and_then(|id| res.game.scene(id).ok())
                    .map(|s| (s.update.clone(), s.fixed_update.clone()))
            })
            .flatten();
        let entities = if frame.game_delta > 0. {
            res.game.update_entities()
        } else {
            Vec::new()
        };
        (frame, states, scene_callbacks, entities)
    };
    let arg = update_arg(frame.game_delta);
    for (update, _) in &states {
        invoke(ctx, update, &arg, span)?;
    }
    if let Some((update, _)) = &scene_callbacks {
        invoke(ctx, update, &arg, span)?;
    }
    for (id, cb) in entities {
        if resources.borrow().game.entity(id).is_ok() {
            let mut args = vec![value("Entity", id)];
            args.extend(arg.iter().cloned());
            invoke(ctx, &Some(cb), &args, span)?;
        }
    }
    for _ in 0..frame.fixed_updates {
        let fixed = update_arg(frame.fixed_delta);
        for (_, callback) in &states {
            invoke(ctx, callback, &fixed, span)?;
        }
        if let Some((_, callback)) = &scene_callbacks {
            invoke(ctx, callback, &fixed, span)?;
        }
    }
    Ok(frame.game_delta)
}

pub(crate) fn begin_game_frame(
    scene: &SharedScene,
    real_dt: f64,
    span: Span,
) -> Result<f64, Diagnostic> {
    let resources = scene.borrow().resources.clone();
    let mut res = resources.borrow_mut();
    if !res.game.is_initialized() {
        return Ok(real_dt);
    }
    Ok(res.game.tick(real_dt).map_err(|e| err(e, span))?.game_delta)
}
pub(crate) fn draw_game_runtime(
    scene: &SharedScene,
    ctx: &mut NativeContext<'_>,
    span: Span,
) -> Result<(), Diagnostic> {
    let resources = scene.borrow().resources.clone();
    let (states, scene_callback, entities) = {
        let res = resources.borrow();
        let game = &res.game;
        if !game.is_initialized() {
            return Ok(());
        }
        let states = game
            .render_state_ids()
            .into_iter()
            .filter_map(|id| game.state(id).ok().and_then(|s| s.draw.clone()))
            .collect::<Vec<_>>();
        let scene_callback = game
            .active_scene()
            .and_then(|id| game.scene(id).ok())
            .and_then(|s| s.draw.clone());
        (states, scene_callback, game.draw_entities())
    };
    if let Some(cb) = scene_callback {
        invoke(ctx, &Some(cb), &[], span)?;
    }
    for (id, cb) in entities {
        if resources.borrow().game.entity(id).is_ok() {
            invoke(ctx, &Some(cb), &[value("Entity", id)], span)?;
        }
    }
    for cb in states {
        invoke(ctx, &Some(cb), &[], span)?;
    }
    Ok(())
}
