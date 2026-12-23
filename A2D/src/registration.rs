use crate::{
    Color,
    application::{Scene, SceneGeometryError, SharedScene, run_callbacks},
    geometry::{self, BlendMode, ScissorRect, Vertex},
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
        background: Color::BLACK,
        vertices: Vec::new(),
        batches: Vec::new(),
        blend: BlendMode::Alpha,
        line_width: 1.,
        scissor: None,
        scissor_stack: Vec::new(),
        camera: None,
        camera_stack: Vec::new(),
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
            Ok(Value::Struct(StructValue {
                type_name: "Window".into(),
                fields: HashMap::new(),
            }))
        },
    )?;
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
            state.borrow_mut().background = c;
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
        run_callbacks(state.clone(), input.clone(), context)?;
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
