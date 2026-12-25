use crate::{
    Color,
    application::{Scene, SceneGeometryError, SharedScene, run_callbacks},
    audio::{
        validate_pan as validate_audio_pan, validate_pitch as validate_audio_pitch,
        validate_unit as validate_audio_unit,
    },
    geometry::{self, BlendMode, ScissorRect, Vertex},
    images::{Filter, ImageError, Resources, Wrap},
    input::{Cursor, InputState, SharedInput},
};
use algo::{
    NativeRegistry,
    interpreter::{StructValue, Value},
    types::{DeclaredType, SimpleType},
};
use std::collections::HashMap;
use std::{cell::RefCell, rc::Rc};

fn custom(name: &str) -> DeclaredType {
    DeclaredType::Struct(name.into())
}
fn real() -> DeclaredType {
    DeclaredType::Simple(SimpleType::Real)
}
fn double() -> DeclaredType {
    DeclaredType::Simple(SimpleType::Real)
}
fn number(v: &Value) -> Option<f32> {
    match v {
        Value::Real(n) if n.is_finite() => {
            let value = *n as f32;
            value.is_finite().then_some(value)
        }
        Value::Integer(n) => {
            let value = *n as f32;
            value.is_finite().then_some(value)
        }
        _ => None,
    }
}
fn vec_value(x: f32, y: f32) -> Value {
    let mut fields = HashMap::new();
    fields.insert("x".into(), Value::Real(x as f64));
    fields.insert("y".into(), Value::Real(y as f64));
    Value::Struct(StructValue {
        type_name: "Vector2".into(),
        fields,
    })
}

/// Register the implemented, deterministic A2D native calls into an embedding host.
pub fn register(registry: &mut NativeRegistry) -> Result<(), String> {
    register_with_scene(registry).map(|_| ())
}
pub fn register_with_scene(registry: &mut NativeRegistry) -> Result<SharedScene, String> {
    let scene: SharedScene = Rc::new(RefCell::new(Scene {
        title: "A2D Application".into(),
        width: 800,
        height: 600,
        drawable_width: 800,
        drawable_height: 600,
        dpi_scale: 1.0,
        background: Color::BLACK,
        vertices: Vec::new(),
        batches: Vec::new(),
        blend: BlendMode::Alpha,
        line_width: 1.,
        scissor: None,
        scissor_stack: Vec::new(),
        camera: None,
        camera_stack: Vec::new(),
        active_texture: None,
        active_render_target: None,
        render_target_stack: Vec::new(),
        active_shader: None,
        shader_stack: Vec::new(),
        post_process_capture: false,
        post_process_boundaries: Vec::new(),
        lighting_mode: crate::application::LightingMode::Lit,
        lighting_mode_stack: Vec::new(),
        lighting_layer: 0,
        resources: Rc::new(RefCell::new(Resources::default())),
    }));
    let state = scene.clone();
    let input: SharedInput = Rc::new(RefCell::new(InputState::default()));
    registry.register_typed(
        "CreateWindow",
        vec![
            DeclaredType::Simple(SimpleType::String),
            DeclaredType::Simple(SimpleType::Integer),
            DeclaredType::Simple(SimpleType::Integer),
        ],
        Some(custom("Window")),
        move |_, args, span| {
            let (Some(Value::String(title)), Some(Value::Integer(w)), Some(Value::Integer(h))) =
                (args.first(), args.get(1), args.get(2))
            else {
                return Err(algo::Diagnostic::runtime(
                    "CreateWindow expects title, width, and height",
                    span,
                ));
            };
            if *w <= 0 || *h <= 0 || *w > 16384 || *h > 16384 {
                return Err(algo::Diagnostic::runtime(
                    "Window dimensions must be between 1 and 16384",
                    span,
                ));
            }
            let mut s = state.borrow_mut();
            s.title = title.clone();
            s.width = *w as u32;
            s.height = *h as u32;
            s.drawable_width = *w as u32;
            s.drawable_height = *h as u32;
            s.dpi_scale = 1.0;
            Ok(Value::Struct(StructValue {
                type_name: "Window".into(),
                fields: HashMap::new(),
            }))
        },
    )?;
    let integer = DeclaredType::Simple(SimpleType::Integer);
    for (name, field) in [
        ("GetScreenWidth", 0u8),
        ("GetScreenHeight", 1u8),
        ("GetDrawableWidth", 2u8),
        ("GetDrawableHeight", 3u8),
    ] {
        let state = scene.clone();
        registry.register_typed(name, vec![], Some(integer.clone()), move |_, _, _| {
            let scene = state.borrow();
            let value = match field {
                0 => scene.width,
                1 => scene.height,
                2 => scene.drawable_width,
                _ => scene.drawable_height,
            };
            Ok(Value::Integer(value as i64))
        })?;
    }
    {
        let state = scene.clone();
        registry.register_typed("GetDpiScale", vec![], Some(real()), move |_, _, _| {
            Ok(Value::Real(state.borrow().dpi_scale))
        })?;
    }
    let state = scene.clone();
    registry.register_typed(
        "ClearBackground",
        vec![custom("Color")],
        None,
        move |_, args, span| {
            let Some(c) = args.first().and_then(color_value) else {
                return Err(algo::Diagnostic::runtime(
                    "ClearBackground expects an A2D Color",
                    span,
                ));
            };
            let mut scene = state.borrow_mut();
            if let Some(target) = scene.active_render_target.as_mut() {
                target.clear = c;
            } else {
                scene.background = c;
            }
            Ok(Value::Boolean(true))
        },
    )?;
    let state = scene.clone();
    registry.register_typed(
        "DrawRectangle",
        vec![real(), real(), real(), real(), custom("Color")],
        None,
        move |_, args, span| {
            let (Some(x), Some(y), Some(w), Some(h), Some(c)) = (
                args.get(0).and_then(number),
                args.get(1).and_then(number),
                args.get(2).and_then(number),
                args.get(3).and_then(number),
                args.get(4).and_then(color_value),
            ) else {
                return Err(algo::Diagnostic::runtime(
                    "DrawRectangle expects x, y, width, height, and Color",
                    span,
                ));
            };
            if w < 0. || h < 0. {
                return Err(algo::Diagnostic::runtime(
                    "Rectangle dimensions cannot be negative",
                    span,
                ));
            }
            let vertices = geometry::rectangle(x, y, w, h, c).map_err(|e| {
                algo::Diagnostic::runtime(format!("Invalid rectangle: {e:?}"), span)
            })?;
            state
                .borrow_mut()
                .push_geometry(vertices)
                .map_err(|e| scene_error(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    let state = scene.clone();
    registry.register_typed(
        "DrawCircle",
        vec![real(), real(), real(), custom("Color")],
        None,
        move |_, args, span| {
            let (Some(x), Some(y), Some(r), Some(c)) = (
                args.get(0).and_then(number),
                args.get(1).and_then(number),
                args.get(2).and_then(number),
                args.get(3).and_then(color_value),
            ) else {
                return Err(algo::Diagnostic::runtime(
                    "DrawCircle expects x, y, radius, and Color",
                    span,
                ));
            };
            if r <= 0. {
                return Err(algo::Diagnostic::runtime(
                    "Circle radius must be positive",
                    span,
                ));
            }
            let vertices = geometry::ellipse(x, y, r, r, c, false, 1.)
                .map_err(|e| algo::Diagnostic::runtime(format!("Invalid circle: {e:?}"), span))?;
            state
                .borrow_mut()
                .push_geometry(vertices)
                .map_err(|e| scene_error(e, span))?;
            Ok(Value::Boolean(true))
        },
    )?;
    register_geometry_natives(registry, &scene)?;
    register_camera_natives(registry, &scene)?;
    register_image_texture_natives(registry, &scene)?;
    register_font_natives(registry, &scene)?;
    register_audio_natives(registry, &scene)?;
    crate::physics_registration::register_physics_natives(registry, &scene)?;
    crate::animation_registration::register_animation_natives(registry, &scene)?;
    crate::particles_registration::register_particle_natives(registry, &scene)?;
    crate::shader_registration::register_shader_natives(registry, &scene)?;
    crate::post_processing_registration::register_post_processing_natives(registry, &scene)?;
    crate::lighting_registration::register_lighting_natives(registry, &scene)?;
    crate::game_registration::register_game_natives(registry, &scene)?;
    crate::tilemap_registration::register_tilemap_natives(registry, &scene)?;
    for (name, query) in [
        (
            "IsKeyDown",
            InputState::key_down as fn(&InputState, i64) -> bool,
        ),
        ("IsKeyPressed", InputState::key_pressed),
        ("IsKeyReleased", InputState::key_released),
    ] {
        register_predicate(registry, name, input.clone(), query)?;
    }
    for (name, query) in [
        (
            "IsMouseButtonDown",
            InputState::mouse_down as fn(&InputState, i64) -> bool,
        ),
        ("IsMouseButtonPressed", InputState::mouse_pressed),
        ("IsMouseButtonReleased", InputState::mouse_released),
    ] {
        register_predicate(registry, name, input.clone(), query)?;
    }
    for (name, chars) in [("GetKeyPressed", false), ("GetCharPressed", true)] {
        let state = input.clone();
        registry.register_typed(
            name,
            vec![],
            Some(DeclaredType::Simple(SimpleType::Integer)),
            move |_, args, span| {
                if !args.is_empty() {
                    return Err(algo::Diagnostic::runtime(
                        format!("{name} expects no arguments"),
                        span,
                    ));
                }
                let v = if chars {
                    state.borrow_mut().pop_char()
                } else {
                    state.borrow_mut().pop_key()
                };
                Ok(Value::Integer(v))
            },
        )?;
    }
    for (name, x_axis) in [("GetMouseX", true), ("GetMouseY", false)] {
        let state = input.clone();
        registry.register_typed(name, vec![], Some(real()), move |_, args, span| {
            if !args.is_empty() {
                return Err(algo::Diagnostic::runtime(
                    format!("{name} expects no arguments"),
                    span,
                ));
            }
            let p = state.borrow().mouse_position();
            Ok(Value::Real(if x_axis { p.0 } else { p.1 }))
        })?;
    }
    {
        let state = input.clone();
        registry.register_typed(
            "GetMousePosition",
            vec![],
            Some(custom("Vector2")),
            move |_, args, span| {
                if !args.is_empty() {
                    return Err(algo::Diagnostic::runtime(
                        "GetMousePosition expects no arguments",
                        span,
                    ));
                }
                let (x, y) = state.borrow().mouse_position();
                Ok(vec_value(x as f32, y as f32))
            },
        )?;
    }
    {
        let state = input.clone();
        registry.register_typed(
            "GetMouseWheelMove",
            vec![],
            Some(real()),
            move |_, args, span| {
                if !args.is_empty() {
                    return Err(algo::Diagnostic::runtime(
                        "GetMouseWheelMove expects no arguments",
                        span,
                    ));
                }
                Ok(Value::Real(state.borrow().wheel()))
            },
        )?;
    }
    {
        let state = input.clone();
        registry.register_typed(
            "SetMousePosition",
            vec![real(), real()],
            None,
            move |_, args, span| {
                if args.len() != 2 {
                    return Err(algo::Diagnostic::runtime(
                        "SetMousePosition expects exactly two coordinates",
                        span,
                    ));
                }
                let (Some(x), Some(y)) =
                    (args.first().and_then(number), args.get(1).and_then(number))
                else {
                    return Err(algo::Diagnostic::runtime(
                        "SetMousePosition expects two finite coordinates",
                        span,
                    ));
                };
                state.borrow_mut().set_position(x as f64, y as f64);
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let state = input.clone();
        registry.register_typed(
            "SetMouseCursor",
            vec![DeclaredType::Simple(SimpleType::Integer)],
            None,
            move |_, args, span| {
                if args.len() != 1 {
                    return Err(algo::Diagnostic::runtime(
                        "SetMouseCursor expects exactly one cursor identifier",
                        span,
                    ));
                }
                let Some(Value::Integer(id)) = args.first() else {
                    return Err(algo::Diagnostic::runtime(
                        "SetMouseCursor expects an integer cursor identifier",
                        span,
                    ));
                };
                let cursor = match *id {
                    0 => Cursor::Default,
                    1 => Cursor::Pointer,
                    2 => Cursor::Text,
                    3 => Cursor::Crosshair,
                    4 => Cursor::Grab,
                    5 => Cursor::ResizeHorizontal,
                    6 => Cursor::ResizeVertical,
                    _ => {
                        return Err(algo::Diagnostic::runtime(
                            "Invalid cursor identifier; expected 0 through 6",
                            span,
                        ));
                    }
                };
                state.borrow_mut().set_cursor(cursor);
                Ok(Value::Boolean(true))
            },
        )?;
    }
    for (name, hidden) in [("ShowCursor", false), ("HideCursor", true)] {
        let state = input.clone();
        registry.register_typed(name, vec![], None, move |_, args, span| {
            if !args.is_empty() {
                return Err(algo::Diagnostic::runtime(
                    format!("{name} expects no arguments"),
                    span,
                ));
            }
            state.borrow_mut().set_hidden(hidden);
            Ok(Value::Boolean(true))
        })?;
    }
    for (name, hidden) in [("IsCursorHidden", true), ("IsCursorOnScreen", false)] {
        let state = input.clone();
        registry.register_typed(
            name,
            vec![],
            Some(DeclaredType::Simple(SimpleType::Boolean)),
            move |_, args, span| {
                if !args.is_empty() {
                    return Err(algo::Diagnostic::runtime(
                        format!("{name} expects no arguments"),
                        span,
                    ));
                }
                let s = state.borrow();
                Ok(Value::Boolean(if hidden {
                    s.is_cursor_hidden()
                } else {
                    s.is_cursor_inside()
                }))
            },
        )?;
    }
    let state = scene.clone();
    registry.register_typed("Run", vec![], None, move |context, args, span| {
        if !args.is_empty() {
            return Err(algo::Diagnostic::runtime("Run expects no arguments", span));
        }
        let run_result = run_callbacks(state.clone(), input.clone(), context);
        state.borrow().resources.borrow_mut().audio.close();
        run_result?;
        Ok(Value::Boolean(true))
    })?;
    registry.set_metadata(
        "Run",
        vec![],
        Some("Runs Init once, then Update(deltaTime) and Draw() until the window closes.".into()),
    )?;
    registry.set_metadata(
        "CreateWindow",
        vec!["title".into(), "width".into(), "height".into()],
        Some(
            "Creates the window configuration; the A2D host opens it after Algo finishes drawing."
                .into(),
        ),
    )?;
    registry.set_metadata(
        "DrawCircle",
        vec!["x".into(), "y".into(), "radius".into(), "color".into()],
        None,
    )?;
    registry.set_metadata("ClearBackground", vec!["color".into()], None)?;
    registry.set_metadata(
        "DrawRectangle",
        vec![
            "x".into(),
            "y".into(),
            "width".into(),
            "height".into(),
            "color".into(),
        ],
        None,
    )?;
    registry.register_typed(
        "CreateColor",
        vec![
            DeclaredType::Simple(SimpleType::Integer),
            DeclaredType::Simple(SimpleType::Integer),
            DeclaredType::Simple(SimpleType::Integer),
            DeclaredType::Simple(SimpleType::Integer),
        ],
        Some(custom("Color")),
        |_, a, span| {
            if let [
                Value::Integer(r),
                Value::Integer(g),
                Value::Integer(b),
                Value::Integer(alpha),
            ] = a
            {
                let Ok(c) = Color::from_values([*r as f64, *g as f64, *b as f64, *alpha as f64])
                else {
                    return Err(algo::Diagnostic::runtime(
                        "Color channels must be from 0 through 255",
                        span,
                    ));
                };
                let mut fields = HashMap::new();
                for (n, v) in [("r", c.r), ("g", c.g), ("b", c.b), ("a", c.a)] {
                    fields.insert(n.into(), Value::Integer(v as i64));
                }
                Ok(Value::Struct(StructValue {
                    type_name: "Color".into(),
                    fields,
                }))
            } else {
                Err(algo::Diagnostic::runtime(
                    "CreateColor expects four integer channels",
                    span,
                ))
            }
        },
    )?;
    registry.register_typed(
        "CreateVector",
        vec![real(), real()],
        Some(custom("Vector2")),
        |_, args, span| {
            let (Some(x), Some(y)) = (args.first().and_then(number), args.get(1).and_then(number))
            else {
                return Err(algo::Diagnostic::runtime(
                    "CreateVector expects two finite numbers",
                    span,
                ));
            };
            if args.len() != 2 {
                return Err(algo::Diagnostic::runtime(
                    "CreateVector expects two arguments",
                    span,
                ));
            }
            Ok(vec_value(x, y))
        },
    )?;
    registry.register_typed(
        "VectorLength",
        vec![custom("Vector2")],
        Some(double()),
        |_, args, span| {
            let Some(Value::Struct(v)) = args.first() else {
                return Err(algo::Diagnostic::runtime(
                    "VectorLength expects a Vector2",
                    span,
                ));
            };
            let (Some(x), Some(y)) = (
                v.fields.get("x").and_then(number),
                v.fields.get("y").and_then(number),
            ) else {
                return Err(algo::Diagnostic::runtime("Invalid Vector2 value", span));
            };
            Ok(Value::Real(x.hypot(y) as f64))
        },
    )?;
    registry.set_metadata(
        "CreateVector",
        vec!["x".into(), "y".into()],
        Some("Creates a two dimensional vector.".into()),
    )?;
    registry.set_metadata(
        "VectorLength",
        vec!["vector".into()],
        Some("Returns the Euclidean vector length.".into()),
    )?;
    // Keep the shared scene attached to the registry through a small host accessor.
    Ok(scene)
}

fn register_predicate(
    registry: &mut NativeRegistry,
    name: &'static str,
    state: SharedInput,
    query: fn(&InputState, i64) -> bool,
) -> Result<(), String> {
    registry.register_typed(
        name,
        vec![DeclaredType::Simple(SimpleType::Integer)],
        Some(DeclaredType::Simple(SimpleType::Boolean)),
        move |_, args, span| {
            if args.len() != 1 {
                return Err(algo::Diagnostic::runtime(
                    format!("{name} expects exactly one identifier"),
                    span,
                ));
            }
            let Some(Value::Integer(id)) = args.first() else {
                return Err(algo::Diagnostic::runtime(
                    format!("{name} expects an integer identifier"),
                    span,
                ));
            };
            Ok(Value::Boolean(query(&state.borrow(), *id)))
        },
    )?;
    Ok(())
}

fn register_geometry_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let color = custom("Color");
    let vector = custom("Vector2");
    let f = real();
    let i = DeclaredType::Simple(SimpleType::Integer);
    register_draw(
        registry,
        scene,
        "DrawPixel",
        vec![f.clone(), f.clone(), color.clone()],
        |a, _| {
            let x = arg_num(a, 0)?;
            let y = arg_num(a, 1)?;
            let c = arg_color(a, 2)?;
            geometry::rectangle(x, y, 1., 1., c).map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawPoint",
        vec![f.clone(), f.clone(), color.clone()],
        |a, width| {
            let x = arg_num(a, 0)?;
            let y = arg_num(a, 1)?;
            let c = arg_color(a, 2)?;
            geometry::rectangle(
                x - width * 0.5,
                y - width * 0.5,
                width.max(1.),
                width.max(1.),
                c,
            )
            .map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawLine",
        vec![f.clone(), f.clone(), f.clone(), f.clone(), color.clone()],
        |a, width| {
            geometry::line(
                [arg_num(a, 0)?, arg_num(a, 1)?],
                [arg_num(a, 2)?, arg_num(a, 3)?],
                width,
                arg_color(a, 4)?,
            )
            .map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawLineEx",
        vec![vector.clone(), vector.clone(), f.clone(), color.clone()],
        |a, _| {
            geometry::line(
                arg_vec(a, 0)?,
                arg_vec(a, 1)?,
                arg_num(a, 2)?,
                arg_color(a, 3)?,
            )
            .map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawRectangleLines",
        vec![f.clone(), f.clone(), f.clone(), f.clone(), color.clone()],
        |a, w| {
            rect_lines(
                arg_num(a, 0)?,
                arg_num(a, 1)?,
                arg_num(a, 2)?,
                arg_num(a, 3)?,
                w,
                arg_color(a, 4)?,
            )
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawRectangleRounded",
        vec![
            f.clone(),
            f.clone(),
            f.clone(),
            f.clone(),
            f.clone(),
            color.clone(),
        ],
        |a, _| {
            geometry::rounded_rectangle(
                arg_num(a, 0)?,
                arg_num(a, 1)?,
                arg_num(a, 2)?,
                arg_num(a, 3)?,
                arg_num(a, 4)?,
                arg_color(a, 5)?,
            )
            .map_err(geom_err)
        },
    )?;
    for (name, vertical) in [
        ("DrawRectangleGradientV", true),
        ("DrawRectangleGradientH", false),
    ] {
        register_draw(
            registry,
            scene,
            name,
            vec![
                f.clone(),
                f.clone(),
                f.clone(),
                f.clone(),
                color.clone(),
                color.clone(),
            ],
            move |a, _| {
                geometry::gradient_rect(
                    arg_num(a, 0)?,
                    arg_num(a, 1)?,
                    arg_num(a, 2)?,
                    arg_num(a, 3)?,
                    arg_color(a, 4)?,
                    arg_color(a, 5)?,
                    vertical,
                )
                .map_err(geom_err)
            },
        )?;
    }
    register_draw(
        registry,
        scene,
        "DrawRectangleGradientEx",
        vec![
            f.clone(),
            f.clone(),
            f.clone(),
            f.clone(),
            color.clone(),
            color.clone(),
            color.clone(),
            color.clone(),
        ],
        |a, _| {
            geometry::gradient_quad(
                [
                    arg_num(a, 0)?,
                    arg_num(a, 1)?,
                    arg_num(a, 2)?,
                    arg_num(a, 3)?,
                ],
                [
                    arg_color(a, 4)?,
                    arg_color(a, 5)?,
                    arg_color(a, 6)?,
                    arg_color(a, 7)?,
                ],
            )
            .map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawCircleLines",
        vec![f.clone(), f.clone(), f.clone(), color.clone()],
        |a, w| {
            geometry::ellipse(
                arg_num(a, 0)?,
                arg_num(a, 1)?,
                arg_num(a, 2)?,
                arg_num(a, 2)?,
                arg_color(a, 3)?,
                true,
                w,
            )
            .map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawEllipse",
        vec![f.clone(), f.clone(), f.clone(), f.clone(), color.clone()],
        |a, _| {
            geometry::ellipse(
                arg_num(a, 0)?,
                arg_num(a, 1)?,
                arg_num(a, 2)?,
                arg_num(a, 3)?,
                arg_color(a, 4)?,
                false,
                1.,
            )
            .map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawEllipseLines",
        vec![f.clone(), f.clone(), f.clone(), f.clone(), color.clone()],
        |a, w| {
            geometry::ellipse(
                arg_num(a, 0)?,
                arg_num(a, 1)?,
                arg_num(a, 2)?,
                arg_num(a, 3)?,
                arg_color(a, 4)?,
                true,
                w,
            )
            .map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawCircleGradient",
        vec![
            f.clone(),
            f.clone(),
            f.clone(),
            color.clone(),
            color.clone(),
        ],
        |a, _| {
            geometry::circle_gradient(
                arg_num(a, 0)?,
                arg_num(a, 1)?,
                arg_num(a, 2)?,
                arg_color(a, 3)?,
                arg_color(a, 4)?,
            )
            .map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawTriangle",
        vec![
            vector.clone(),
            vector.clone(),
            vector.clone(),
            color.clone(),
        ],
        |a, _| {
            geometry::triangle_fill(
                arg_vec(a, 0)?,
                arg_vec(a, 1)?,
                arg_vec(a, 2)?,
                arg_color(a, 3)?,
            )
            .map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawTriangleLines",
        vec![
            vector.clone(),
            vector.clone(),
            vector.clone(),
            color.clone(),
        ],
        |a, w| {
            polygon_lines(
                &[arg_vec(a, 0)?, arg_vec(a, 1)?, arg_vec(a, 2)?],
                w,
                arg_color(a, 3)?,
            )
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawPolygon",
        vec![DeclaredType::Simple(SimpleType::String), color.clone()],
        |a, _| {
            let points = parse_points(arg_string(a, 0)?)?;
            geometry::polygon(&points, arg_color(a, 1)?).map_err(geom_err)
        },
    )?;
    register_draw(
        registry,
        scene,
        "DrawPolyline",
        vec![
            DeclaredType::Simple(SimpleType::String),
            f.clone(),
            color.clone(),
        ],
        |a, _| {
            let points = parse_points(arg_string(a, 0)?)?;
            geometry::polyline(&points, arg_num(a, 1)?, arg_color(a, 2)?).map_err(geom_err)
        },
    )?;
    register_state(registry, scene, "SetBlendMode", vec![i.clone()], |s, a| {
        s.blend = match arg_int(a, 0)? {
            0 => BlendMode::Alpha,
            1 => BlendMode::Additive,
            2 => BlendMode::Opaque,
            _ => return Err("blend mode must be 0, 1 or 2".into()),
        };
        Ok(())
    })?;
    register_state(registry, scene, "SetLineWidth", vec![f.clone()], |s, a| {
        let w = arg_num(a, 0)?;
        if w <= 0. || w > 1024. {
            return Err("line width must be greater than 0 and at most 1024".into());
        }
        s.line_width = w;
        Ok(())
    })?;
    for (name, begin) in [("BeginScissorMode", true), ("SetScissor", false)] {
        register_state(
            registry,
            scene,
            name,
            vec![f.clone(), f.clone(), f.clone(), f.clone()],
            move |s, a| {
                let r = ScissorRect {
                    x: arg_num(a, 0)?,
                    y: arg_num(a, 1)?,
                    width: arg_num(a, 2)?,
                    height: arg_num(a, 3)?,
                };
                if r.width < 0. || r.height < 0. {
                    return Err("scissor dimensions cannot be negative".into());
                }
                if begin {
                    s.begin_scissor(r)
                } else {
                    s.scissor = Some(r)
                }
                Ok(())
            },
        )?;
    }
    register_state(registry, scene, "EndScissorMode", vec![], |s, _| {
        s.end_scissor();
        Ok(())
    })?;
    register_colors(registry)?;
    Ok(())
}

fn register_camera_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let camera = custom("Camera2D");
    let vector = custom("Vector2");
    let f = real();
    for (name, axis) in [("GetVectorX", 0usize), ("GetVectorY", 1usize)] {
        registry.register_typed(
            name,
            vec![vector.clone()],
            Some(f.clone()),
            move |_, args, span| {
                let value = arg_vec(args, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                Ok(Value::Real(value[axis] as f64))
            },
        )?;
    }
    registry.register_typed(
        "CreateCamera2D",
        vec![vector.clone(), vector.clone(), f.clone(), f.clone()],
        Some(camera.clone()),
        |_, a, span| {
            let target = arg_vec(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let offset = arg_vec(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let rotation = arg_num(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let zoom = arg_num(a, 3).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let value = crate::Camera2D::new(target, offset, rotation, zoom)
                .map_err(|e| algo::Diagnostic::runtime(format!("Invalid Camera2D: {e:?}"), span))?;
            Ok(camera_value(value))
        },
    )?;
    for (name, field) in [("SetCameraTarget", 0u8), ("SetCameraOffset", 1u8)] {
        registry.register_typed(
            name,
            vec![camera.clone(), vector.clone()],
            Some(camera.clone()),
            move |_, a, span| {
                let current = arg_camera(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let value = arg_vec(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let updated = if field == 0 {
                    current.with_target(value)
                } else {
                    current.with_offset(value)
                }
                .map_err(|e| algo::Diagnostic::runtime(format!("Invalid Camera2D: {e:?}"), span))?;
                Ok(camera_value(updated))
            },
        )?;
    }
    for (name, rotation) in [("SetCameraRotation", true), ("SetCameraZoom", false)] {
        registry.register_typed(
            name,
            vec![camera.clone(), f.clone()],
            Some(camera.clone()),
            move |_, a, span| {
                let current = arg_camera(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let value = arg_num(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let updated = if rotation {
                    current.with_rotation(value)
                } else {
                    current.with_zoom(value)
                }
                .map_err(|e| algo::Diagnostic::runtime(format!("Invalid Camera2D: {e:?}"), span))?;
                Ok(camera_value(updated))
            },
        )?;
    }
    for (name, to_world) in [("GetScreenToWorld", true), ("GetWorldToScreen", false)] {
        registry.register_typed(
            name,
            vec![camera.clone(), vector.clone()],
            Some(vector.clone()),
            move |_, a, span| {
                let cam = arg_camera(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let point = arg_vec(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let result = if to_world {
                    cam.screen_to_world(point)
                } else {
                    cam.world_to_screen(point)
                }
                .ok_or_else(|| {
                    algo::Diagnostic::runtime(
                        "Camera2D transform produced a non-finite coordinate",
                        span,
                    )
                })?;
                Ok(vec_value(result[0], result[1]))
            },
        )?;
    }
    {
        let target = scene.clone();
        registry.register_typed("BeginCamera2D", vec![camera], None, move |_, a, span| {
            let cam = arg_camera(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            target.borrow_mut().begin_camera(cam);
            Ok(Value::Boolean(true))
        })?;
    }
    {
        let target = scene.clone();
        registry.register_typed("EndCamera2D", vec![], None, move |_, a, span| {
            if !a.is_empty() {
                return Err(algo::Diagnostic::runtime(
                    "EndCamera2D expects no arguments",
                    span,
                ));
            }
            target.borrow_mut().end_camera();
            Ok(Value::Boolean(true))
        })?;
    }
    Ok(())
}

fn register_image_texture_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    let create_resources = resources.clone();
    let image_ty = custom("Image");
    let texture_ty = custom("Texture");
    let color_ty = custom("Color");
    let string = DeclaredType::Simple(SimpleType::String);
    let integer = DeclaredType::Simple(SimpleType::Integer);
    let boolean = DeclaredType::Simple(SimpleType::Boolean);
    let f = real();
    let rectangle = custom("Rectangle");
    let vector = custom("Vector2");
    registry.register_typed(
        "CreateImage",
        vec![integer.clone(), integer.clone(), color_ty.clone()],
        Some(image_ty.clone()),
        move |_, a, span| {
            let w = u32::try_from(arg_int(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?)
                .map_err(|_| algo::Diagnostic::runtime("image width must be positive", span))?;
            let h = u32::try_from(arg_int(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?)
                .map_err(|_| {
                algo::Diagnostic::runtime("image height must be positive", span)
            })?;
            let c = arg_color(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let id = create_resources
                .borrow_mut()
                .create_image(w, h, c)
                .map_err(|e| image_diag(e, span))?;
            Ok(handle_value("Image", id))
        },
    )?;
    {
        let r = resources.clone();
        registry.register_typed(
            "LoadImage",
            vec![string.clone()],
            Some(image_ty.clone()),
            move |ctx, a, span| {
                let path = arg_string(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let path = resolve_asset(ctx.working_directory(), path);
                let id = r
                    .borrow_mut()
                    .load_image(&path)
                    .map_err(|e| image_diag(e, span))?;
                Ok(handle_value("Image", id))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "UnloadImage",
            vec![image_ty.clone()],
            None,
            move |_, a, span| {
                let id =
                    arg_handle(a, 0, "Image").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                r.borrow_mut()
                    .unload_image(id)
                    .map_err(|e| image_diag(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    for (name, resize) in [("ResizeImage", true), ("CropImage", false)] {
        let r = resources.clone();
        let ty = image_ty.clone();
        let params = if resize {
            vec![ty, integer.clone(), integer.clone()]
        } else {
            vec![
                ty,
                integer.clone(),
                integer.clone(),
                integer.clone(),
                integer.clone(),
            ]
        };
        registry.register_typed(name, params, None, move |_, a, span| {
            let id = arg_handle(a, 0, "Image").map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let mut r = r.borrow_mut();
            let i = r.image_mut(id).map_err(|e| image_diag(e, span))?;
            if resize {
                let w =
                    u32::try_from(arg_int(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?)
                        .map_err(|_| algo::Diagnostic::runtime("invalid image width", span))?;
                let h =
                    u32::try_from(arg_int(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?)
                        .map_err(|_| algo::Diagnostic::runtime("invalid image height", span))?;
                i.resize(w, h).map_err(|e| image_diag(e, span))?;
            } else {
                let x =
                    u32::try_from(arg_int(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?)
                        .map_err(|_| algo::Diagnostic::runtime("invalid crop x", span))?;
                let y =
                    u32::try_from(arg_int(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?)
                        .map_err(|_| algo::Diagnostic::runtime("invalid crop y", span))?;
                let w =
                    u32::try_from(arg_int(a, 3).map_err(|e| algo::Diagnostic::runtime(e, span))?)
                        .map_err(|_| algo::Diagnostic::runtime("invalid crop width", span))?;
                let h =
                    u32::try_from(arg_int(a, 4).map_err(|e| algo::Diagnostic::runtime(e, span))?)
                        .map_err(|_| algo::Diagnostic::runtime("invalid crop height", span))?;
                i.crop(x, y, w, h).map_err(|e| image_diag(e, span))?;
            }
            Ok(Value::Boolean(true))
        })?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "FlipImage",
            vec![image_ty.clone(), boolean.clone(), boolean.clone()],
            None,
            move |_, a, span| {
                let id =
                    arg_handle(a, 0, "Image").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let h = arg_bool(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let v = arg_bool(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                r.borrow_mut()
                    .image_mut(id)
                    .map_err(|e| image_diag(e, span))?
                    .flip(h, v);
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "RotateImage",
            vec![image_ty.clone(), f.clone()],
            None,
            move |_, a, span| {
                let id =
                    arg_handle(a, 0, "Image").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let d = arg_num(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                r.borrow_mut()
                    .image_mut(id)
                    .map_err(|e| image_diag(e, span))?
                    .rotate(d)
                    .map_err(|e| image_diag(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    for (name, width) in [("GetImageWidth", true), ("GetImageHeight", false)] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![image_ty.clone()],
            Some(integer.clone()),
            move |_, a, span| {
                let id =
                    arg_handle(a, 0, "Image").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let r = r.borrow();
                let i = r.image(id).map_err(|e| image_diag(e, span))?;
                Ok(Value::Integer(
                    (if width { i.width } else { i.height }) as i64,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetImageColor",
            vec![image_ty.clone(), integer.clone(), integer.clone()],
            Some(color_ty.clone()),
            move |_, a, span| {
                let id =
                    arg_handle(a, 0, "Image").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let x = arg_int(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let y = arg_int(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                Ok(color_struct(
                    r.borrow()
                        .image(id)
                        .map_err(|e| image_diag(e, span))?
                        .color(x, y)
                        .map_err(|e| image_diag(e, span))?,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetImageColor",
            vec![
                image_ty.clone(),
                integer.clone(),
                integer.clone(),
                color_ty.clone(),
            ],
            None,
            move |_, a, span| {
                let id =
                    arg_handle(a, 0, "Image").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let x = arg_int(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let y = arg_int(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let c = arg_color(a, 3).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                r.borrow_mut()
                    .image_mut(id)
                    .map_err(|e| image_diag(e, span))?
                    .set_color(x, y, c)
                    .map_err(|e| image_diag(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "ExportImage",
            vec![image_ty.clone(), string.clone()],
            Some(boolean.clone()),
            move |ctx, a, span| {
                let id =
                    arg_handle(a, 0, "Image").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let path = resolve_asset(
                    ctx.working_directory(),
                    arg_string(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?,
                );
                r.borrow()
                    .image(id)
                    .map_err(|e| image_diag(e, span))?
                    .export(&path)
                    .map_err(|e| image_diag(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "LoadTexture",
            vec![string.clone()],
            Some(texture_ty.clone()),
            move |ctx, a, span| {
                let path = resolve_asset(
                    ctx.working_directory(),
                    arg_string(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?,
                );
                let id = r
                    .borrow_mut()
                    .load_texture(&path)
                    .map_err(|e| image_diag(e, span))?;
                Ok(handle_value("Texture", id))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "LoadTextureFromImage",
            vec![image_ty.clone()],
            Some(texture_ty.clone()),
            move |_, a, span| {
                let id =
                    arg_handle(a, 0, "Image").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let texture = r
                    .borrow_mut()
                    .create_texture(id)
                    .map_err(|e| image_diag(e, span))?;
                Ok(handle_value("Texture", texture))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "UnloadTexture",
            vec![texture_ty.clone()],
            None,
            move |_, a, span| {
                let id =
                    arg_handle(a, 0, "Texture").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let mut resources = r.borrow_mut();
                resources
                    .unload_texture(id)
                    .map_err(|e| image_diag(e, span))?;
                resources.lighting.invalidate_texture_occluders(id);
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "UpdateTexture",
            vec![texture_ty.clone(), image_ty.clone()],
            None,
            move |_, a, span| {
                let t =
                    arg_handle(a, 0, "Texture").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let i =
                    arg_handle(a, 1, "Image").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let mut resources = r.borrow_mut();
                resources
                    .update_texture(t, i)
                    .map_err(|e| image_diag(e, span))?;
                let texture = resources
                    .texture(t)
                    .map_err(|e| image_diag(e, span))?
                    .clone();
                let sources: Vec<_> = resources.lighting.texture_source_ids(t);
                for (_id, threshold) in sources {
                    if let Ok(segments) =
                        crate::occluders::extract_alpha_segments(&texture, threshold)
                    {
                        resources
                            .lighting
                            .refresh_texture_occluder(_id, t, texture.data.identity, &segments)
                            .ok();
                    } else {
                        resources.lighting.invalidate_texture_occluders(t);
                    }
                }
                Ok(Value::Boolean(true))
            },
        )?;
    }
    for (name, width) in [("GetTextureWidth", true), ("GetTextureHeight", false)] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![texture_ty.clone()],
            Some(integer.clone()),
            move |_, a, span| {
                let id =
                    arg_handle(a, 0, "Texture").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let r = r.borrow();
                let t = r.texture(id).map_err(|e| image_diag(e, span))?;
                Ok(Value::Integer(
                    (if width { t.data.width } else { t.data.height }) as i64,
                ))
            },
        )?;
    }
    for (name, is_filter) in [("SetTextureFilter", true), ("SetTextureWrap", false)] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![texture_ty.clone(), integer.clone()],
            None,
            move |_, a, span| {
                let id =
                    arg_handle(a, 0, "Texture").map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let v = arg_int(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let result = if is_filter {
                    match v {
                        0 => r.borrow_mut().set_filter(id, Filter::Nearest),
                        1 => r.borrow_mut().set_filter(id, Filter::Linear),
                        _ => {
                            return Err(algo::Diagnostic::runtime(
                                "texture filter must be 0 or 1",
                                span,
                            ));
                        }
                    }
                } else {
                    match v {
                        0 => r.borrow_mut().set_wrap(id, Wrap::Clamp),
                        1 => r.borrow_mut().set_wrap(id, Wrap::Repeat),
                        2 => r.borrow_mut().set_wrap(id, Wrap::Mirror),
                        _ => {
                            return Err(algo::Diagnostic::runtime(
                                "texture wrap must be 0, 1 or 2",
                                span,
                            ));
                        }
                    }
                };
                result.map_err(|e| image_diag(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    register_texture_draws(
        registry,
        scene,
        &resources,
        &texture_ty,
        &rectangle,
        &vector,
        &color_ty,
        &f,
    )?;
    let render_texture = custom("RenderTexture");
    {
        let r = resources.clone();
        registry.register_typed(
            "CreateRenderTexture",
            vec![integer.clone(), integer.clone()],
            Some(render_texture.clone()),
            move |_, a, span| {
                let (w, h) = (
                    arg_int(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?,
                    arg_int(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?,
                );
                if w <= 0 || h <= 0 || w > 8192 || h > 8192 {
                    return Err(algo::Diagnostic::runtime(
                        "render texture dimensions must be between 1 and 8192",
                        span,
                    ));
                }
                let id = r
                    .borrow_mut()
                    .create_render_texture(w as u32, h as u32)
                    .map_err(|e| image_diag(e, span))?;
                Ok(handle_value("RenderTexture", id))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "DestroyRenderTexture",
            vec![render_texture.clone()],
            None,
            move |_, a, span| {
                let id = arg_handle(a, 0, "RenderTexture")
                    .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                r.borrow_mut()
                    .destroy_render_texture(id)
                    .map_err(|e| image_diag(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    for (name, is_width) in [
        ("GetRenderTextureWidth", true),
        ("GetRenderTextureHeight", false),
    ] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![render_texture.clone()],
            Some(integer.clone()),
            move |_, a, span| {
                let id = arg_handle(a, 0, "RenderTexture")
                    .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let resource = r.borrow();
                let target = resource
                    .render_texture(id)
                    .map_err(|e| image_diag(e, span))?;
                Ok(Value::Integer(if is_width {
                    target.width
                } else {
                    target.height
                } as i64))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "IsRenderTextureValid",
            vec![render_texture.clone()],
            Some(boolean.clone()),
            move |_, a, _| {
                let Ok(id) = arg_handle(a, 0, "RenderTexture") else {
                    return Ok(Value::Boolean(false));
                };
                Ok(Value::Boolean(r.borrow().render_texture(id).is_ok()))
            },
        )?;
    }
    {
        let state = scene.clone();
        let r = resources.clone();
        let end_state = state.clone();
        registry.register_typed(
            "BeginTextureMode",
            vec![render_texture.clone()],
            None,
            move |_, a, span| {
                let id = arg_handle(a, 0, "RenderTexture")
                    .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let target = r
                    .borrow()
                    .render_texture(id)
                    .map_err(|e| image_diag(e, span))?
                    .clone();
                state.borrow_mut().begin_texture_mode(target).map_err(|_| {
                    algo::Diagnostic::runtime("nested BeginTextureMode is not supported", span)
                })?;
                Ok(Value::Boolean(true))
            },
        )?;
        registry.register_typed("EndTextureMode", vec![], None, move |_, _, span| {
            if !end_state.borrow_mut().end_texture_mode() {
                return Err(algo::Diagnostic::runtime(
                    "EndTextureMode called without BeginTextureMode",
                    span,
                ));
            }
            Ok(Value::Boolean(true))
        })?;
    }
    {
        let state = scene.clone();
        let r = resources.clone();
        registry.register_typed(
            "DrawRenderTexture",
            vec![
                render_texture.clone(),
                vector.clone(),
                f.clone(),
                color_ty.clone(),
            ],
            None,
            move |_, a, span| {
                let id = arg_handle(a, 0, "RenderTexture")
                    .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let pos = arg_vec(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let scale = arg_num(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                if !scale.is_finite() || scale <= 0.0 {
                    return Err(algo::Diagnostic::runtime(
                        "render texture scale must be finite and positive",
                        span,
                    ));
                }
                let tint = arg_color(a, 3).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let texture = r
                    .borrow()
                    .render_texture(id)
                    .map_err(|e| image_diag(e, span))?
                    .texture
                    .clone();
                let vertices = geometry::textured_quad(
                    [texture.data.width, texture.data.height],
                    [
                        0.0,
                        0.0,
                        texture.data.width as f32,
                        texture.data.height as f32,
                    ],
                    [
                        pos[0],
                        pos[1],
                        texture.data.width as f32 * scale,
                        texture.data.height as f32 * scale,
                    ],
                    [0.0, 0.0],
                    0.0,
                    tint,
                )
                .map_err(|e| {
                    algo::Diagnostic::runtime(
                        format!("Invalid render texture destination: {e:?}"),
                        span,
                    )
                })?;
                let mut scene = state.borrow_mut();
                scene.active_texture = Some(texture);
                let result = scene
                    .push_geometry(vertices)
                    .map_err(|e| scene_error(e, span));
                scene.active_texture = None;
                result?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    register_rectangle_value(registry, &rectangle, &f)?;
    Ok(())
}

fn register_audio_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    use crate::audio::{Action as A, PlaybackKind as K};
    let resources = scene.borrow().resources.clone();
    let string = DeclaredType::Simple(SimpleType::String);
    let boolean = DeclaredType::Simple(SimpleType::Boolean);
    let float = real();
    let sound = custom("Sound");
    let music = custom("Music");
    let sv = custom("SoundPlayback");
    let mv = custom("MusicPlayback");
    {
        let r = resources.clone();
        registry.register_typed("InitializeAudio", vec![], None, move |_, args, span| {
            if !args.is_empty() {
                return Err(algo::Diagnostic::runtime(
                    "InitializeAudio expects no arguments",
                    span,
                ));
            }
            r.borrow_mut()
                .audio
                .initialize()
                .map_err(|e| algo::Diagnostic::runtime(e, span))?;
            Ok(Value::Boolean(true))
        })?;
        let r = resources.clone();
        registry.register_typed("CloseAudio", vec![], None, move |_, args, span| {
            if !args.is_empty() {
                return Err(algo::Diagnostic::runtime(
                    "CloseAudio expects no arguments",
                    span,
                ));
            }
            r.borrow_mut().audio.close();
            Ok(Value::Boolean(true))
        })?;
        let r = resources.clone();
        registry.register_typed(
            "IsAudioReady",
            vec![],
            Some(boolean.clone()),
            move |_, args, span| {
                if !args.is_empty() {
                    return Err(algo::Diagnostic::runtime(
                        "IsAudioReady expects no arguments",
                        span,
                    ));
                }
                Ok(Value::Boolean(r.borrow().audio.is_ready()))
            },
        )?;
    }
    for (name, is_music) in [("LoadSound", false), ("LoadMusic", true)] {
        let r = resources.clone();
        let ty = if is_music {
            music.clone()
        } else {
            sound.clone()
        };
        registry.register_typed(
            name,
            vec![string.clone()],
            Some(ty),
            move |ctx, args, span| {
                let p = arg_string(args, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let p = resolve_asset(ctx.working_directory(), p);
                let mut r = r.borrow_mut();
                let id = if is_music {
                    r.audio.load_music(&p)
                } else {
                    r.audio.load_sound(&p)
                }
                .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                Ok(handle_value(if is_music { "Music" } else { "Sound" }, id))
            },
        )?;
    }
    for (name, is_music) in [("UnloadSound", false), ("UnloadMusic", true)] {
        let r = resources.clone();
        let ty = if is_music {
            music.clone()
        } else {
            sound.clone()
        };
        registry.register_typed(name, vec![ty], None, move |_, args, span| {
            let id = arg_handle(args, 0, if is_music { "Music" } else { "Sound" })
                .map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let mut r = r.borrow_mut();
            if is_music {
                r.audio.unload_music(id)
            } else {
                r.audio.unload_sound(id)
            }
            .map_err(|e| algo::Diagnostic::runtime(e, span))?;
            Ok(Value::Boolean(true))
        })?;
    }
    for (name, is_music) in [("IsSoundReady", false), ("IsMusicReady", true)] {
        let r = resources.clone();
        let ty = if is_music {
            music.clone()
        } else {
            sound.clone()
        };
        registry.register_typed(
            name,
            vec![ty],
            Some(boolean.clone()),
            move |_, args, span| {
                let id = arg_handle(args, 0, if is_music { "Music" } else { "Sound" })
                    .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                let r = r.borrow();
                Ok(Value::Boolean(
                    if is_music {
                        r.audio.music_ready(id)
                    } else {
                        r.audio.sound_ready(id)
                    }
                    .map_err(|e| algo::Diagnostic::runtime(e, span))?,
                ))
            },
        )?;
    }
    for (name, is_music) in [("PlaySound", false), ("PlayMusic", true)] {
        let r = resources.clone();
        let ty = if is_music {
            music.clone()
        } else {
            sound.clone()
        };
        let ret = if is_music { mv.clone() } else { sv.clone() };
        let params = if is_music {
            vec![ty, boolean.clone()]
        } else {
            vec![ty]
        };
        registry.register_typed(name, params, Some(ret), move |_, args, span| {
            let id = arg_handle(args, 0, if is_music { "Music" } else { "Sound" })
                .map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let mut r = r.borrow_mut();
            let v = if is_music {
                r.audio.play_music(
                    id,
                    arg_bool(args, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?,
                )
            } else {
                r.audio.play_sound(id)
            }
            .map_err(|e| algo::Diagnostic::runtime(e, span))?;
            Ok(handle_value(
                if is_music {
                    "MusicPlayback"
                } else {
                    "SoundPlayback"
                },
                v,
            ))
        })?;
    }
    for (name, kind, action) in [
        ("StopSound", K::Sound, A::Stop),
        ("PauseSound", K::Sound, A::Pause),
        ("ResumeSound", K::Sound, A::Resume),
        ("StopMusic", K::Music, A::Stop),
        ("PauseMusic", K::Music, A::Pause),
        ("ResumeMusic", K::Music, A::Resume),
    ] {
        let r = resources.clone();
        let ty = if matches!(kind, K::Sound) {
            sv.clone()
        } else {
            mv.clone()
        };
        let expected = if matches!(kind, K::Sound) {
            "SoundPlayback"
        } else {
            "MusicPlayback"
        };
        registry.register_typed(name, vec![ty], None, move |_, args, span| {
            let id =
                arg_handle(args, 0, expected).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            r.borrow_mut()
                .audio
                .control(id, kind, action)
                .map_err(|e| algo::Diagnostic::runtime(e, span))?;
            Ok(Value::Boolean(true))
        })?;
    }
    for (name, kind, mode) in [
        ("SetSoundVolume", K::Sound, 0),
        ("SetSoundPitch", K::Sound, 1),
        ("SetSoundPan", K::Sound, 2),
        ("SetMusicVolume", K::Music, 0),
        ("SetMusicPitch", K::Music, 1),
    ] {
        let r = resources.clone();
        let ty = if matches!(kind, K::Sound) {
            sv.clone()
        } else {
            mv.clone()
        };
        let expected = if matches!(kind, K::Sound) {
            "SoundPlayback"
        } else {
            "MusicPlayback"
        };
        registry.register_typed(name, vec![ty, float.clone()], None, move |_, args, span| {
            let id =
                arg_handle(args, 0, expected).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let v = arg_num(args, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let action = match mode {
                0 => {
                    validate_audio_unit(v, "volume")
                        .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                    A::Volume(v)
                }
                1 => {
                    validate_audio_pitch(v).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                    A::Pitch(v)
                }
                _ => {
                    validate_audio_pan(v).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                    A::Pan(v)
                }
            };
            r.borrow_mut()
                .audio
                .control(id, kind, action)
                .map_err(|e| algo::Diagnostic::runtime(e, span))?;
            Ok(Value::Boolean(true))
        })?;
    }
    for (name, kind) in [("IsSoundPlaying", K::Sound), ("IsMusicPlaying", K::Music)] {
        let r = resources.clone();
        let ty = if matches!(kind, K::Sound) {
            sv.clone()
        } else {
            mv.clone()
        };
        let expected = if matches!(kind, K::Sound) {
            "SoundPlayback"
        } else {
            "MusicPlayback"
        };
        registry.register_typed(
            name,
            vec![ty],
            Some(boolean.clone()),
            move |_, args, span| {
                let id = arg_handle(args, 0, expected)
                    .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                Ok(Value::Boolean(
                    r.borrow()
                        .audio
                        .is_playing(id, kind)
                        .map_err(|e| algo::Diagnostic::runtime(e, span))?,
                ))
            },
        )?;
    }
    for (name, length) in [("GetMusicTimePlayed", false), ("GetMusicTimeLength", true)] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![mv.clone()],
            Some(float.clone()),
            move |_, args, span| {
                let id = arg_handle(args, 0, "MusicPlayback")
                    .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                Ok(Value::Real(
                    r.borrow()
                        .audio
                        .music_time(id, length)
                        .map_err(|e| algo::Diagnostic::runtime(e, span))?,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetMasterVolume",
            vec![float.clone()],
            None,
            move |_, args, span| {
                let v = arg_num(args, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                r.borrow_mut()
                    .audio
                    .set_master(v)
                    .map_err(|e| algo::Diagnostic::runtime(e, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
        let r = resources.clone();
        registry.register_typed(
            "GetMasterVolume",
            vec![],
            Some(float),
            move |_, args, span| {
                if !args.is_empty() {
                    return Err(algo::Diagnostic::runtime(
                        "GetMasterVolume expects no arguments",
                        span,
                    ));
                }
                Ok(Value::Real(r.borrow().audio.master() as f64))
            },
        )?;
    }
    Ok(())
}

fn register_font_natives(registry: &mut NativeRegistry, scene: &SharedScene) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    let font_ty = custom("Font");
    let string = DeclaredType::Simple(SimpleType::String);
    let vector = custom("Vector2");
    let color = custom("Color");
    let f = real();
    {
        let store = resources.clone();
        registry.register_typed(
            "LoadFont",
            vec![string.clone()],
            Some(font_ty.clone()),
            move |ctx, args, span| {
                let path =
                    arg_string(args, 0).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let path = resolve_asset(ctx.working_directory(), path);
                let handle = store
                    .borrow_mut()
                    .load_font(&path)
                    .map_err(|error| font_diag(error, span))?;
                Ok(handle_value("Font", handle))
            },
        )?;
    }
    {
        let store = resources.clone();
        registry.register_typed(
            "UnloadFont",
            vec![font_ty.clone()],
            None,
            move |_, args, span| {
                let handle = arg_handle(args, 0, "Font")
                    .map_err(|error| algo::Diagnostic::runtime(error, span))?;
                store
                    .borrow_mut()
                    .unload_font(handle)
                    .map_err(|error| font_diag(error, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let store = resources.clone();
        registry.register_typed(
            "SetDefaultFont",
            vec![font_ty.clone()],
            None,
            move |_, args, span| {
                let handle = arg_handle(args, 0, "Font")
                    .map_err(|error| algo::Diagnostic::runtime(error, span))?;
                store
                    .borrow_mut()
                    .set_default_font(handle)
                    .map_err(|error| font_diag(error, span))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let target = scene.clone();
        registry.register_typed(
            "DrawText",
            vec![string.clone(), vector.clone(), f.clone(), color.clone()],
            None,
            move |_, args, span| {
                let (text, position, size, tint) = text_args(args, 0, 1, 2, 3, span)?;
                draw_text(
                    &target, None, text, position, size, 0.0, 0.0, None, tint, span,
                )?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let target = scene.clone();
        registry.register_typed(
            "DrawTextEx",
            vec![
                font_ty.clone(),
                string.clone(),
                vector.clone(),
                f.clone(),
                f.clone(),
                f.clone(),
                color.clone(),
            ],
            None,
            move |_, args, span| {
                let font = arg_handle(args, 0, "Font")
                    .map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let (text, position, size, tint) = text_args(args, 1, 2, 3, 6, span)?;
                let spacing =
                    arg_num(args, 4).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let line_spacing =
                    arg_num(args, 5).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                draw_text(
                    &target,
                    Some(font),
                    text,
                    position,
                    size,
                    spacing,
                    line_spacing,
                    None,
                    tint,
                    span,
                )?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let target = scene.clone();
        registry.register_typed(
            "DrawTextWrapped",
            vec![
                font_ty.clone(),
                string.clone(),
                vector.clone(),
                f.clone(),
                f.clone(),
                f.clone(),
                f.clone(),
                color.clone(),
            ],
            None,
            move |_, args, span| {
                let font = arg_handle(args, 0, "Font")
                    .map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let (text, position, size, tint) = text_args(args, 1, 2, 3, 7, span)?;
                let max_width =
                    arg_num(args, 4).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let spacing =
                    arg_num(args, 5).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let line_spacing =
                    arg_num(args, 6).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                draw_text(
                    &target,
                    Some(font),
                    text,
                    position,
                    size,
                    spacing,
                    line_spacing,
                    Some(max_width),
                    tint,
                    span,
                )?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let store = resources.clone();
        registry.register_typed(
            "MeasureText",
            vec![string.clone(), f.clone()],
            Some(vector.clone()),
            move |_, args, span| {
                let text =
                    arg_string(args, 0).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let size =
                    arg_num(args, 1).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let layout = store
                    .borrow_mut()
                    .layout_text(None, text, size, 0.0, 0.0, None)
                    .map_err(|error| font_diag(error, span))?;
                Ok(vec_value(layout.width, layout.height))
            },
        )?;
    }
    {
        let store = resources.clone();
        registry.register_typed(
            "MeasureTextEx",
            vec![font_ty, string, f.clone(), f.clone(), f],
            Some(vector),
            move |_, args, span| {
                let font = arg_handle(args, 0, "Font")
                    .map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let text =
                    arg_string(args, 1).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let size =
                    arg_num(args, 2).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let spacing =
                    arg_num(args, 3).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let line_spacing =
                    arg_num(args, 4).map_err(|error| algo::Diagnostic::runtime(error, span))?;
                let layout = store
                    .borrow_mut()
                    .layout_text(Some(font), text, size, spacing, line_spacing, None)
                    .map_err(|error| font_diag(error, span))?;
                Ok(vec_value(layout.width, layout.height))
            },
        )?;
    }
    Ok(())
}

fn text_args<'a>(
    args: &'a [Value],
    text_index: usize,
    position_index: usize,
    size_index: usize,
    color_index: usize,
    span: algo::lexer::Span,
) -> Result<(&'a str, [f32; 2], f32, Color), algo::Diagnostic> {
    let text =
        arg_string(args, text_index).map_err(|error| algo::Diagnostic::runtime(error, span))?;
    let position =
        arg_vec(args, position_index).map_err(|error| algo::Diagnostic::runtime(error, span))?;
    let size = arg_num(args, size_index).map_err(|error| algo::Diagnostic::runtime(error, span))?;
    let color =
        arg_color(args, color_index).map_err(|error| algo::Diagnostic::runtime(error, span))?;
    Ok((text, position, size, color))
}

#[allow(clippy::too_many_arguments)]
fn draw_text(
    target: &SharedScene,
    font: Option<i64>,
    text: &str,
    position: [f32; 2],
    size: f32,
    spacing: f32,
    line_spacing: f32,
    wrap_width: Option<f32>,
    tint: Color,
    span: algo::lexer::Span,
) -> Result<(), algo::Diagnostic> {
    let resources = target.borrow().resources.clone();
    let raster = resources
        .borrow_mut()
        .layout_text(font, text, size, spacing, line_spacing, wrap_width)
        .map_err(|error| font_diag(error, span))?;
    let Some(texture) = raster.texture else {
        return Ok(());
    };
    let destination = [
        position[0] + raster.offset_x,
        position[1] + raster.offset_y,
        texture.data.width as f32,
        texture.data.height as f32,
    ];
    let vertices = geometry::textured_quad(
        [texture.data.width, texture.data.height],
        [
            0.0,
            0.0,
            texture.data.width as f32,
            texture.data.height as f32,
        ],
        destination,
        [0.0, 0.0],
        0.0,
        tint,
    )
    .map_err(|error| {
        algo::Diagnostic::runtime(format!("Invalid text geometry: {error:?}"), span)
    })?;
    let mut scene = target.borrow_mut();
    scene.active_texture = Some(texture);
    let previous_mode = scene.lighting_mode;
    scene.lighting_mode = crate::application::LightingMode::Unlit;
    let result = scene
        .push_geometry(vertices)
        .map_err(|error| scene_error(error, span));
    scene.lighting_mode = previous_mode;
    scene.active_texture = None;
    result?;
    Ok(())
}

fn font_diag(error: crate::fonts::FontError, span: algo::lexer::Span) -> algo::Diagnostic {
    algo::Diagnostic::runtime(format!("A2D font/text error: {error:?}"), span)
}
fn register_rectangle_value(
    registry: &mut NativeRegistry,
    rectangle: &DeclaredType,
    f: &DeclaredType,
) -> Result<(), String> {
    registry.register_typed(
        "CreateRectangle",
        vec![f.clone(), f.clone(), f.clone(), f.clone()],
        Some(rectangle.clone()),
        |_, a, span| {
            let r = [
                arg_num(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?,
                arg_num(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?,
                arg_num(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?,
                arg_num(a, 3).map_err(|e| algo::Diagnostic::runtime(e, span))?,
            ];
            if r[2] < 0. || r[3] < 0. {
                return Err(algo::Diagnostic::runtime(
                    "rectangle dimensions cannot be negative",
                    span,
                ));
            }
            Ok(rect_value(r))
        },
    )?;
    for (name, index) in [
        ("GetRectangleX", 0usize),
        ("GetRectangleY", 1),
        ("GetRectangleWidth", 2),
        ("GetRectangleHeight", 3),
    ] {
        registry.register_typed(
            name,
            vec![rectangle.clone()],
            Some(f.clone()),
            move |_, a, span| {
                let r = arg_rect(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
                Ok(Value::Real(r[index] as f64))
            },
        )?;
    }
    Ok(())
}
fn register_texture_draws(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
    resources: &std::rc::Rc<RefCell<Resources>>,
    texture: &DeclaredType,
    rect: &DeclaredType,
    vector: &DeclaredType,
    color: &DeclaredType,
    f: &DeclaredType,
) -> Result<(), String> {
    let target = scene.clone();
    let r = resources.clone();
    registry.register_typed(
        "DrawTexture",
        vec![texture.clone(), f.clone(), f.clone(), color.clone()],
        None,
        move |_, a, span| {
            let id = arg_handle(a, 0, "Texture").map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let x = arg_num(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let y = arg_num(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let tint = arg_color(a, 3).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            draw_texture(
                &target,
                &r,
                id,
                [0., 0., -1., -1.],
                [x, y, -1., -1.],
                [0., 0.],
                0.,
                tint,
                span,
            )
        },
    )?;
    let target = scene.clone();
    let r = resources.clone();
    registry.register_typed(
        "DrawTextureEx",
        vec![
            texture.clone(),
            vector.clone(),
            f.clone(),
            f.clone(),
            color.clone(),
        ],
        None,
        move |_, a, span| {
            let id = arg_handle(a, 0, "Texture").map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let pos = arg_vec(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let rotation = arg_num(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let scale = arg_num(a, 3).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            if scale <= 0. {
                return Err(algo::Diagnostic::runtime(
                    "texture scale must be positive",
                    span,
                ));
            }
            let tint = arg_color(a, 4).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let size = {
                let borrowed = r.borrow();
                let t = borrowed.texture(id).map_err(|e| image_diag(e, span))?;
                [t.data.width as f32 * scale, t.data.height as f32 * scale]
            };
            draw_texture(
                &target,
                &r,
                id,
                [0., 0., -1., -1.],
                [pos[0], pos[1], size[0], size[1]],
                [0., 0.],
                rotation,
                tint,
                span,
            )
        },
    )?;
    let target = scene.clone();
    let r = resources.clone();
    registry.register_typed(
        "DrawTextureRec",
        vec![texture.clone(), rect.clone(), vector.clone(), color.clone()],
        None,
        move |_, a, span| {
            let id = arg_handle(a, 0, "Texture").map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let source = arg_rect(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let pos = arg_vec(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let tint = arg_color(a, 3).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            draw_texture(
                &target,
                &r,
                id,
                source,
                [pos[0], pos[1], source[2], source[3]],
                [0., 0.],
                0.,
                tint,
                span,
            )
        },
    )?;
    let target = scene.clone();
    let r = resources.clone();
    registry.register_typed(
        "DrawTexturePro",
        vec![
            texture.clone(),
            rect.clone(),
            rect.clone(),
            vector.clone(),
            f.clone(),
            color.clone(),
        ],
        None,
        move |_, a, span| {
            let id = arg_handle(a, 0, "Texture").map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let source = arg_rect(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let dest = arg_rect(a, 2).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let origin = arg_vec(a, 3).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let rotation = arg_num(a, 4).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let tint = arg_color(a, 5).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            draw_texture(&target, &r, id, source, dest, origin, rotation, tint, span)
        },
    )?;
    Ok(())
}
fn draw_texture(
    scene: &SharedScene,
    resources: &std::rc::Rc<RefCell<Resources>>,
    id: i64,
    mut source: [f32; 4],
    mut dest: [f32; 4],
    origin: [f32; 2],
    rotation: f32,
    tint: Color,
    span: algo::lexer::Span,
) -> Result<Value, algo::Diagnostic> {
    let texture = resources
        .borrow()
        .texture(id)
        .map_err(|e| image_diag(e, span))?
        .clone();
    if source[2] < 0. {
        source[2] = texture.data.width as f32
    }
    if source[3] < 0. {
        source[3] = texture.data.height as f32
    }
    if dest[2] < 0. {
        dest[2] = source[2]
    }
    if dest[3] < 0. {
        dest[3] = source[3]
    }
    let vertices = geometry::textured_quad(
        [texture.data.width, texture.data.height],
        source,
        dest,
        origin,
        rotation,
        tint,
    )
    .map_err(|e| {
        algo::Diagnostic::runtime(format!("Invalid texture source/destination: {e:?}"), span)
    })?;
    let mut s = scene.borrow_mut();
    s.active_texture = Some(texture);
    let result = s.push_geometry(vertices).map_err(|e| scene_error(e, span));
    s.active_texture = None;
    result?;
    Ok(Value::Boolean(true))
}
fn image_diag(error: ImageError, span: algo::lexer::Span) -> algo::Diagnostic {
    algo::Diagnostic::runtime(format!("A2D image/texture error: {error:?}"), span)
}
fn resolve_asset(base: &std::path::Path, path: &str) -> std::path::PathBuf {
    let path = std::path::Path::new(path);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        base.join(path)
    }
}
pub(crate) fn handle_value(name: &str, id: i64) -> Value {
    let mut fields = HashMap::new();
    fields.insert("id".into(), Value::Integer(id));
    Value::Struct(StructValue {
        type_name: name.into(),
        fields,
    })
}
fn arg_handle(args: &[Value], index: usize, expected: &str) -> Result<i64, String> {
    let Some(Value::Struct(s)) = args.get(index) else {
        return Err(format!("expected {expected} handle"));
    };
    if !s.type_name.eq_ignore_ascii_case(expected) {
        return Err(format!("expected {expected} handle"));
    }
    match s.fields.get("id") {
        Some(Value::Integer(id)) => Ok(*id),
        _ => Err(format!("invalid {expected} handle")),
    }
}
fn arg_bool(args: &[Value], index: usize) -> Result<bool, String> {
    match args.get(index) {
        Some(Value::Boolean(v)) => Ok(*v),
        _ => Err("expected a boolean".into()),
    }
}
fn rect_value(r: [f32; 4]) -> Value {
    let mut fields = HashMap::new();
    for (n, v) in [("x", r[0]), ("y", r[1]), ("width", r[2]), ("height", r[3])] {
        fields.insert(n.into(), Value::Real(v as f64));
    }
    Value::Struct(StructValue {
        type_name: "Rectangle".into(),
        fields,
    })
}
fn arg_rect(args: &[Value], index: usize) -> Result<[f32; 4], String> {
    let Some(Value::Struct(s)) = args.get(index) else {
        return Err("expected Rectangle".into());
    };
    if !s.type_name.eq_ignore_ascii_case("Rectangle") {
        return Err("expected Rectangle".into());
    }
    let get = |name: &str| match s.fields.get(name) {
        Some(Value::Real(v)) if v.is_finite() && (*v as f32).is_finite() => Ok(*v as f32),
        Some(Value::Integer(v)) if (*v as f32).is_finite() => Ok(*v as f32),
        _ => Err(format!("invalid Rectangle {name}")),
    };
    let r = [get("x")?, get("y")?, get("width")?, get("height")?];
    if r[2] < 0. || r[3] < 0. {
        return Err("rectangle dimensions cannot be negative".into());
    }
    Ok(r)
}
fn camera_value(c: crate::Camera2D) -> Value {
    let mut fields = HashMap::new();
    fields.insert("Target".into(), vec_value(c.target[0], c.target[1]));
    fields.insert("Offset".into(), vec_value(c.offset[0], c.offset[1]));
    fields.insert("Rotation".into(), Value::Real(c.rotation as f64));
    fields.insert("Zoom".into(), Value::Real(c.zoom as f64));
    Value::Struct(StructValue {
        type_name: "Camera2D".into(),
        fields,
    })
}
fn arg_camera(args: &[Value], index: usize) -> Result<crate::Camera2D, String> {
    let Some(Value::Struct(value)) = args.get(index) else {
        return Err("expected a Camera2D".into());
    };
    if !value.type_name.eq_ignore_ascii_case("Camera2D") {
        return Err("expected a Camera2D".into());
    }
    let vector = |name: &str| -> Result<[f32; 2], String> {
        let Some(v) = value.fields.get(name) else {
            return Err(format!("Camera2D missing {name}"));
        };
        arg_vec(&[v.clone()], 0)
    };
    let number = |name: &str| -> Result<f32, String> {
        match value.fields.get(name) {
            Some(Value::Real(n)) if n.is_finite() && (*n as f32).is_finite() => Ok(*n as f32),
            Some(Value::Integer(n)) if (*n as f32).is_finite() => Ok(*n as f32),
            _ => Err(format!("Camera2D has invalid {name}")),
        }
    };
    crate::Camera2D::new(
        vector("Target")?,
        vector("Offset")?,
        number("Rotation")?,
        number("Zoom")?,
    )
    .map_err(|e| format!("invalid Camera2D ({e:?})"))
}

fn register_draw<F>(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
    name: &'static str,
    params: Vec<DeclaredType>,
    build: F,
) -> Result<(), String>
where
    F: Fn(&[Value], f32) -> Result<Vec<Vertex>, String> + 'static,
{
    let target = scene.clone();
    registry.register_typed(name, params, None, move |_, args, span| {
        let width = target.borrow().line_width;
        let vertices = build(args, width)
            .map_err(|e| algo::Diagnostic::runtime(format!("{name}: {e}"), span))?;
        target
            .borrow_mut()
            .push_geometry(vertices)
            .map_err(|e| scene_error(e, span))?;
        Ok(Value::Boolean(true))
    })?;
    Ok(())
}
fn scene_error(error: SceneGeometryError, span: algo::lexer::Span) -> algo::Diagnostic {
    let message = match error {
        SceneGeometryError::VertexLimit => "A2D frame exceeded the 1000000 vertex limit",
        SceneGeometryError::NonFiniteTransform => "Camera2D transform produced non-finite geometry",
        SceneGeometryError::ActiveRenderTargetSample => {
            "a render texture cannot be sampled while it is the active render target"
        }
    };
    algo::Diagnostic::runtime(message, span)
}
fn register_state<F>(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
    name: &'static str,
    params: Vec<DeclaredType>,
    change: F,
) -> Result<(), String>
where
    F: Fn(&mut Scene, &[Value]) -> Result<(), String> + 'static,
{
    let target = scene.clone();
    registry.register_typed(name, params, None, move |_, args, span| {
        change(&mut target.borrow_mut(), args)
            .map_err(|e| algo::Diagnostic::runtime(format!("{name}: {e}"), span))?;
        Ok(Value::Boolean(true))
    })?;
    Ok(())
}
fn arg_num(a: &[Value], i: usize) -> Result<f32, String> {
    number(a.get(i).ok_or("missing numeric argument")?)
        .ok_or_else(|| "expected a finite number".into())
}
fn arg_int(a: &[Value], i: usize) -> Result<i64, String> {
    match a.get(i) {
        Some(Value::Integer(n)) => Ok(*n),
        _ => Err("expected an integer".into()),
    }
}
fn arg_string(a: &[Value], i: usize) -> Result<&str, String> {
    match a.get(i) {
        Some(Value::String(s)) => Ok(s),
        _ => Err("expected a string".into()),
    }
}
fn arg_color(a: &[Value], i: usize) -> Result<Color, String> {
    a.get(i)
        .and_then(color_value)
        .ok_or_else(|| "expected a valid Color".into())
}
fn arg_vec(a: &[Value], i: usize) -> Result<[f32; 2], String> {
    let Some(Value::Struct(v)) = a.get(i) else {
        return Err("expected a Vector2".into());
    };
    if !v.type_name.eq_ignore_ascii_case("Vector2") {
        return Err("expected a Vector2".into());
    }
    let mut xy = [0.; 2];
    for (slot, n) in xy.iter_mut().zip(["x", "y"]) {
        *slot = match v.fields.get(n) {
            Some(Value::Real(x)) if x.is_finite() && (*x as f32).is_finite() => *x as f32,
            Some(Value::Integer(x)) if (*x as f32).is_finite() => *x as f32,
            _ => return Err("invalid Vector2 fields".into()),
        }
    }
    Ok(xy)
}
fn geom_err(e: geometry::GeometryError) -> String {
    format!("invalid geometry ({e:?})")
}
fn rect_lines(x: f32, y: f32, w: f32, h: f32, width: f32, c: Color) -> Result<Vec<Vertex>, String> {
    polygon_lines(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]], width, c)
}
fn polygon_lines(points: &[[f32; 2]], width: f32, c: Color) -> Result<Vec<Vertex>, String> {
    let mut out = Vec::new();
    for i in 0..points.len() {
        out.extend(
            geometry::line(points[i], points[(i + 1) % points.len()], width, c)
                .map_err(geom_err)?,
        )
    }
    Ok(out)
}
fn parse_points(text: &str) -> Result<Vec<[f32; 2]>, String> {
    let mut points = Vec::new();
    for pair in text.split(';') {
        let Some((x, y)) = pair.split_once(',') else {
            return Err("points must use x,y;x,y format".into());
        };
        let x = x.trim().parse::<f32>().map_err(|_| "invalid point x")?;
        let y = y.trim().parse::<f32>().map_err(|_| "invalid point y")?;
        if !x.is_finite() || !y.is_finite() {
            return Err("point coordinates must be finite".into());
        }
        points.push([x, y]);
        if points.len() > 10000 {
            return Err("too many polyline points".into());
        }
    }
    Ok(points)
}

fn register_colors(registry: &mut NativeRegistry) -> Result<(), String> {
    let c = custom("Color");
    let f = real();
    registry.register_typed(
        "Fade",
        vec![c.clone(), f.clone()],
        Some(c.clone()),
        |_, a, span| {
            let color = arg_color(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let alpha = arg_num(a, 1)
                .map_err(|e| algo::Diagnostic::runtime(e, span))?
                .clamp(0., 1.);
            Ok(color_struct(Color::rgba(
                color.r,
                color.g,
                color.b,
                (color.a as f32 * alpha).round() as u8,
            )))
        },
    )?;
    registry.register_typed(
        "ColorAlpha",
        vec![c.clone(), f.clone()],
        Some(c.clone()),
        |_, a, span| {
            let color = arg_color(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let alpha = arg_num(a, 1)
                .map_err(|e| algo::Diagnostic::runtime(e, span))?
                .clamp(0., 1.);
            Ok(color_struct(Color::rgba(
                color.r,
                color.g,
                color.b,
                (alpha * 255.).round() as u8,
            )))
        },
    )?;
    registry.register_typed(
        "ColorLerp",
        vec![c.clone(), c.clone(), f.clone()],
        Some(c.clone()),
        |_, a, span| {
            let x = arg_color(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let y = arg_color(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let t = arg_num(a, 2)
                .map_err(|e| algo::Diagnostic::runtime(e, span))?
                .clamp(0., 1.);
            let mix = |u: u8, v: u8| ((u as f32) + (v as f32 - u as f32) * t).round() as u8;
            Ok(color_struct(Color::rgba(
                mix(x.r, y.r),
                mix(x.g, y.g),
                mix(x.b, y.b),
                mix(x.a, y.a),
            )))
        },
    )?;
    registry.register_typed(
        "ColorTint",
        vec![c.clone(), c.clone()],
        Some(c.clone()),
        |_, a, span| {
            let x = arg_color(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let y = arg_color(a, 1).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let mul = |u: u8, v: u8| ((u as u16 * v as u16 + 127) / 255) as u8;
            Ok(color_struct(Color::rgba(
                mul(x.r, y.r),
                mul(x.g, y.g),
                mul(x.b, y.b),
                mul(x.a, y.a),
            )))
        },
    )?;
    registry.register_typed(
        "ColorBrightness",
        vec![c.clone(), f.clone()],
        Some(c.clone()),
        |_, a, span| {
            let x = arg_color(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
            let k = arg_num(a, 1)
                .map_err(|e| algo::Diagnostic::runtime(e, span))?
                .clamp(-1., 1.);
            let adj = |v: u8| {
                if k < 0. {
                    (v as f32 * (1. + k)).round() as u8
                } else {
                    (v as f32 + (255. - v as f32) * k).round() as u8
                }
            };
            Ok(color_struct(Color::rgba(adj(x.r), adj(x.g), adj(x.b), x.a)))
        },
    )?;
    registry.register_typed("ColorInvert", vec![c.clone()], Some(c), |_, a, span| {
        let x = arg_color(a, 0).map_err(|e| algo::Diagnostic::runtime(e, span))?;
        Ok(color_struct(Color::rgba(
            255 - x.r,
            255 - x.g,
            255 - x.b,
            x.a,
        )))
    })?;
    Ok(())
}
fn color_struct(c: Color) -> Value {
    let mut fields = HashMap::new();
    for (n, v) in [("r", c.r), ("g", c.g), ("b", c.b), ("a", c.a)] {
        fields.insert(n.into(), Value::Integer(v as i64));
    }
    Value::Struct(StructValue {
        type_name: "Color".into(),
        fields,
    })
}
fn color_value(v: &Value) -> Option<Color> {
    let Value::Struct(s) = v else { return None };
    if !s.type_name.eq_ignore_ascii_case("Color") {
        return None;
    }
    let get = |name: &str| match s.fields.get(name) {
        Some(Value::Integer(n)) => u8::try_from(*n).ok(),
        _ => None,
    };
    Some(Color::rgba(get("r")?, get("g")?, get("b")?, get("a")?))
}
