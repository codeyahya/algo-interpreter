//! Generic native declarations for the Rapier-backed physics subsystem.
use crate::{application::SharedScene, physics::BodyType};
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
fn string() -> DeclaredType {
    DeclaredType::Simple(SimpleType::String)
}
fn diag(e: String, span: algo::lexer::Span) -> algo::Diagnostic {
    algo::Diagnostic::runtime(format!("A2D physics: {e}"), span)
}
fn handle(args: &[Value], i: usize, name: &str) -> Result<i64, String> {
    let Some(Value::Struct(s)) = args.get(i) else {
        return Err(format!("expected {name} handle"));
    };
    if !s.type_name.eq_ignore_ascii_case(name) {
        return Err(format!("expected {name} handle"));
    }
    match s.fields.get("id") {
        Some(Value::Integer(id)) => Ok(*id),
        _ => Err(format!("invalid {name} handle")),
    }
}
fn num(args: &[Value], i: usize) -> Result<f32, String> {
    match args.get(i) {
        Some(Value::Real(v)) if v.is_finite() && (*v as f32).is_finite() => Ok(*v as f32),
        Some(Value::Integer(v)) if (*v as f32).is_finite() => Ok(*v as f32),
        _ => Err("expected a finite number".into()),
    }
}
fn int(args: &[Value], i: usize) -> Result<i64, String> {
    match args.get(i) {
        Some(Value::Integer(v)) => Ok(*v),
        _ => Err("expected an integer".into()),
    }
}
fn boolean_arg(args: &[Value], i: usize) -> Result<bool, String> {
    match args.get(i) {
        Some(Value::Boolean(v)) => Ok(*v),
        _ => Err("expected a boolean".into()),
    }
}
fn vector(args: &[Value], i: usize) -> Result<[f32; 2], String> {
    let Some(Value::Struct(s)) = args.get(i) else {
        return Err("expected Vector2".into());
    };
    if !s.type_name.eq_ignore_ascii_case("Vector2") {
        return Err("expected Vector2".into());
    }
    let x = match s.fields.get("x") {
        Some(Value::Real(v)) if v.is_finite() => *v as f32,
        Some(Value::Integer(v)) => *v as f32,
        _ => return Err("invalid Vector2.x".into()),
    };
    let y = match s.fields.get("y") {
        Some(Value::Real(v)) if v.is_finite() => *v as f32,
        Some(Value::Integer(v)) => *v as f32,
        _ => return Err("invalid Vector2.y".into()),
    };
    if x.is_finite() && y.is_finite() {
        Ok([x, y])
    } else {
        Err("Vector2 must be finite".into())
    }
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
pub fn register_physics_natives(
    registry: &mut NativeRegistry,
    scene: &SharedScene,
) -> Result<(), String> {
    let resources = scene.borrow().resources.clone();
    let world = ty("PhysicsWorld");
    let body = ty("PhysicsBody");
    let collider = ty("Collider");
    let vec = ty("Vector2");
    for (name, v) in [
        ("PhysicsStatic", 0),
        ("PhysicsDynamic", 1),
        ("PhysicsKinematic", 2),
    ] {
        registry.register_typed(name, vec![], Some(integer()), move |_, _, _| {
            Ok(Value::Integer(v))
        })?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "CreatePhysicsWorld",
            vec![real()],
            Some(world.clone()),
            move |_, a, s| {
                let p = num(a, 0).map_err(|e| diag(e, s))?;
                let id = r
                    .borrow_mut()
                    .physics
                    .create_world(p)
                    .map_err(|e| diag(e, s))?;
                Ok(value("PhysicsWorld", id))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "DestroyPhysicsWorld",
            vec![world.clone()],
            None,
            move |_, a, s| {
                let id = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .destroy_world(id)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetPhysicsGravity",
            vec![world.clone(), vec.clone()],
            None,
            move |_, a, s| {
                let id = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let g = vector(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_gravity(id, g)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetPhysicsGravity",
            vec![world.clone()],
            Some(vec.clone()),
            move |_, a, s| {
                let id = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                Ok(vector_value(
                    r.borrow().physics.gravity(id).map_err(|e| diag(e, s))?,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetPhysicsTimeStep",
            vec![world.clone(), real()],
            None,
            move |_, a, s| {
                let id = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let dt = num(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_timestep(id, dt)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetPhysicsSubsteps",
            vec![world.clone(), integer()],
            None,
            move |_, a, s| {
                let id = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let count = int(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_substeps(id, count)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetPhysicsEnabled",
            vec![world.clone(), boolean()],
            None,
            move |_, a, s| {
                let id = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let v = boolean_arg(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_enabled(id, v)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "IsPhysicsEnabled",
            vec![world.clone()],
            Some(boolean()),
            move |_, a, s| {
                let id = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(
                    r.borrow().physics.is_enabled(id).map_err(|e| diag(e, s))?,
                ))
            },
        )?;
    }

    {
        let r = resources.clone();
        registry.register_typed(
            "CreateBody",
            vec![world.clone(), integer(), vec.clone()],
            Some(body.clone()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let kind =
                    match int(a, 1).map_err(|e| diag(e, s))? {
                        0 => BodyType::Static,
                        1 => BodyType::Dynamic,
                        2 => BodyType::Kinematic,
                        _ => return Err(diag(
                            "body type must be PhysicsStatic, PhysicsDynamic, or PhysicsKinematic"
                                .into(),
                            s,
                        )),
                    };
                let p = vector(a, 2).map_err(|e| diag(e, s))?;
                Ok(value(
                    "PhysicsBody",
                    r.borrow_mut()
                        .physics
                        .create_body(w, kind, p)
                        .map_err(|e| diag(e, s))?,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed("DestroyBody", vec![body.clone()], None, move |_, a, s| {
            let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
            r.borrow_mut()
                .physics
                .destroy_body(b)
                .map_err(|e| diag(e, s))?;
            Ok(Value::Boolean(true))
        })?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetBodyPosition",
            vec![body.clone()],
            Some(vec.clone()),
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                Ok(vector_value(
                    r.borrow()
                        .physics
                        .body_position(b)
                        .map_err(|e| diag(e, s))?,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetBodyPosition",
            vec![body.clone(), vec.clone()],
            None,
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                let p = vector(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_body_position(b, p)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetBodyRotation",
            vec![body.clone()],
            Some(real()),
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                Ok(Value::Real(
                    r.borrow()
                        .physics
                        .body_rotation(b)
                        .map_err(|e| diag(e, s))? as f64,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetBodyRotation",
            vec![body.clone(), real()],
            None,
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                let v = num(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_body_rotation(b, v)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetBodyVelocity",
            vec![body.clone()],
            Some(vec.clone()),
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                Ok(vector_value(
                    r.borrow()
                        .physics
                        .body_velocity(b)
                        .map_err(|e| diag(e, s))?,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetBodyVelocity",
            vec![body.clone(), vec.clone()],
            None,
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                let v = vector(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_body_velocity(b, v)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetBodyAngularVelocity",
            vec![body.clone(), real()],
            None,
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                let v = num(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_body_angular_velocity(b, v)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetBodyAngularVelocity",
            vec![body.clone()],
            Some(real()),
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                Ok(Value::Real(
                    r.borrow()
                        .physics
                        .body_angular_velocity(b)
                        .map_err(|e| diag(e, s))? as f64,
                ))
            },
        )?;
    }
    for (name, impulse) in [("ApplyForce", false), ("ApplyImpulse", true)] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![body.clone(), vec.clone()],
            None,
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                let f = vector(a, 1).map_err(|e| diag(e, s))?;
                let mut r = r.borrow_mut();
                if impulse {
                    r.physics.apply_impulse(b, f)
                } else {
                    r.physics.apply_force(b, f)
                }
                .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    for (name, impulse) in [("ApplyTorque", false), ("ApplyAngularImpulse", true)] {
        let r = resources.clone();
        registry.register_typed(name, vec![body.clone(), real()], None, move |_, a, s| {
            let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
            let v = num(a, 1).map_err(|e| diag(e, s))?;
            r.borrow_mut()
                .physics
                .apply_torque(b, v, impulse)
                .map_err(|e| diag(e, s))?;
            Ok(Value::Boolean(true))
        })?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetBodyMass",
            vec![body.clone(), real()],
            None,
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                let v = num(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_body_mass(b, v)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetBodyMass",
            vec![body.clone()],
            Some(real()),
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                Ok(Value::Real(
                    r.borrow().physics.body_mass(b).map_err(|e| diag(e, s))? as f64,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetBodyGravityScale",
            vec![body.clone(), real()],
            None,
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                let v = num(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_body_gravity_scale(b, v)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    for (name, fixed) in [("SetBodyFixedRotation", true), ("SetBodyEnabled", false)] {
        let r = resources.clone();
        registry.register_typed(name, vec![body.clone(), boolean()], None, move |_, a, s| {
            let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
            let v = boolean_arg(a, 1).map_err(|e| diag(e, s))?;
            if fixed {
                r.borrow_mut().physics.set_body_fixed_rotation(b, v)
            } else {
                r.borrow_mut().physics.set_body_enabled(b, v)
            }
            .map_err(|e| diag(e, s))?;
            Ok(Value::Boolean(true))
        })?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "IsBodyEnabled",
            vec![body.clone()],
            Some(boolean()),
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(
                    r.borrow().physics.body_enabled(b).map_err(|e| diag(e, s))?,
                ))
            },
        )?;
    }

    for (name, shape) in [("CreateCircleCollider", 0), ("CreateCapsuleCollider", 1)] {
        let r = resources.clone();
        let params = if shape == 0 {
            vec![body.clone(), real()]
        } else {
            vec![body.clone(), real(), real()]
        };
        registry.register_typed(name, params, Some(collider.clone()), move |_, a, s| {
            let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
            let mut p = r.borrow_mut();
            let id = if shape == 0 {
                p.physics
                    .create_circle(b, num(a, 1).map_err(|e| diag(e, s))?)
            } else {
                p.physics.create_capsule(
                    b,
                    num(a, 1).map_err(|e| diag(e, s))?,
                    num(a, 2).map_err(|e| diag(e, s))?,
                )
            }
            .map_err(|e| diag(e, s))?;
            Ok(value("Collider", id))
        })?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "CreateBoxCollider",
            vec![body.clone(), real(), real()],
            Some(collider.clone()),
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                let size = [
                    num(a, 1).map_err(|e| diag(e, s))?,
                    num(a, 2).map_err(|e| diag(e, s))?,
                ];
                let id = r
                    .borrow_mut()
                    .physics
                    .create_box(b, size)
                    .map_err(|e| diag(e, s))?;
                Ok(value("Collider", id))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "CreatePolygonCollider",
            vec![body.clone(), string()],
            Some(collider.clone()),
            move |_, a, s| {
                let b = handle(a, 0, "PhysicsBody").map_err(|e| diag(e, s))?;
                let text = match a.get(1) {
                    Some(Value::String(v)) => v,
                    _ => return Err(diag("expected polygon points string".into(), s)),
                };
                let points = parse_points(text).map_err(|e| diag(e, s))?;
                let id = r
                    .borrow_mut()
                    .physics
                    .create_polygon(b, &points)
                    .map_err(|e| diag(e, s))?;
                Ok(value("Collider", id))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "DestroyCollider",
            vec![collider.clone()],
            None,
            move |_, a, s| {
                let id = handle(a, 0, "Collider").map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .destroy_collider(id)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    for (name, which) in [("SetColliderSensor", 0), ("SetColliderEnabled", 1)] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![collider.clone(), boolean()],
            None,
            move |_, a, s| {
                let id = handle(a, 0, "Collider").map_err(|e| diag(e, s))?;
                let v = boolean_arg(a, 1).map_err(|e| diag(e, s))?;
                if which == 0 {
                    r.borrow_mut().physics.set_collider_sensor(id, v)
                } else {
                    r.borrow_mut().physics.set_collider_enabled(id, v)
                }
                .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "IsColliderSensor",
            vec![collider.clone()],
            Some(boolean()),
            move |_, a, s| {
                let id = handle(a, 0, "Collider").map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(
                    r.borrow()
                        .physics
                        .collider_sensor(id)
                        .map_err(|e| diag(e, s))?,
                ))
            },
        )?;
    }
    for (name, which) in [
        ("SetColliderFriction", 0),
        ("SetColliderRestitution", 1),
        ("SetColliderDensity", 2),
    ] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![collider.clone(), real()],
            None,
            move |_, a, s| {
                let id = handle(a, 0, "Collider").map_err(|e| diag(e, s))?;
                let v = num(a, 1).map_err(|e| diag(e, s))?;
                let mut r = r.borrow_mut();
                match which {
                    0 => r.physics.set_collider_friction(id, v),
                    1 => r.physics.set_collider_restitution(id, v),
                    _ => r.physics.set_collider_density(id, v),
                }
                .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetColliderOffset",
            vec![collider.clone(), vec.clone()],
            None,
            move |_, a, s| {
                let id = handle(a, 0, "Collider").map_err(|e| diag(e, s))?;
                let v = vector(a, 1).map_err(|e| diag(e, s))?;
                r.borrow_mut()
                    .physics
                    .set_collider_offset(id, v)
                    .map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(true))
            },
        )?;
    }

    {
        let r = resources.clone();
        registry.register_typed(
            "IsColliding",
            vec![world.clone(), body.clone(), body.clone()],
            Some(boolean()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let aa = handle(a, 1, "PhysicsBody").map_err(|e| diag(e, s))?;
                let bb = handle(a, 2, "PhysicsBody").map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(
                    r.borrow()
                        .physics
                        .is_colliding(w, aa, bb)
                        .map_err(|e| diag(e, s))?,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetCollisionCount",
            vec![world.clone(), boolean()],
            Some(integer()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let start = boolean_arg(a, 1).map_err(|e| diag(e, s))?;
                Ok(Value::Integer(
                    r.borrow()
                        .physics
                        .collision_count(w, start)
                        .map_err(|e| diag(e, s))? as i64,
                ))
            },
        )?;
    }
    for (name, field) in [("GetCollisionBodyA", 0), ("GetCollisionBodyB", 1)] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![world.clone(), boolean(), integer()],
            Some(body.clone()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let start = boolean_arg(a, 1).map_err(|e| diag(e, s))?;
                let i = int(a, 2).map_err(|e| diag(e, s))?;
                let c = r
                    .borrow()
                    .physics
                    .collision(w, start, i)
                    .map_err(|e| diag(e, s))?;
                Ok(value(
                    "PhysicsBody",
                    if field == 0 { c.body_a } else { c.body_b },
                ))
            },
        )?;
    }
    for (name, field) in [("GetCollisionPoint", 0), ("GetCollisionNormal", 1)] {
        let r = resources.clone();
        registry.register_typed(
            name,
            vec![world.clone(), boolean(), integer()],
            Some(vec.clone()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let start = boolean_arg(a, 1).map_err(|e| diag(e, s))?;
                let i = int(a, 2).map_err(|e| diag(e, s))?;
                let c = r
                    .borrow()
                    .physics
                    .collision(w, start, i)
                    .map_err(|e| diag(e, s))?;
                Ok(vector_value(if field == 0 { c.point } else { c.normal }))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetCollisionImpulse",
            vec![world.clone(), boolean(), integer()],
            Some(real()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let start = boolean_arg(a, 1).map_err(|e| diag(e, s))?;
                let i = int(a, 2).map_err(|e| diag(e, s))?;
                Ok(Value::Real(
                    r.borrow()
                        .physics
                        .collision(w, start, i)
                        .map_err(|e| diag(e, s))?
                        .impulse as f64,
                ))
            },
        )?;
    }

    {
        let r = resources.clone();
        registry.register_typed(
            "Raycast",
            vec![world.clone(), vec.clone(), vec.clone(), real()],
            Some(boolean()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                let o = vector(a, 1).map_err(|e| diag(e, s))?;
                let d = vector(a, 2).map_err(|e| diag(e, s))?;
                let m = num(a, 3).map_err(|e| diag(e, s))?;
                Ok(Value::Boolean(
                    r.borrow_mut()
                        .physics
                        .raycast(w, o, d, m)
                        .map_err(|e| diag(e, s))?,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetRaycastBody",
            vec![world.clone()],
            Some(body.clone()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                Ok(value(
                    "PhysicsBody",
                    r.borrow().physics.ray_hit(w).map_err(|e| diag(e, s))?.body,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetRaycastCollider",
            vec![world.clone()],
            Some(collider.clone()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                Ok(value(
                    "Collider",
                    r.borrow()
                        .physics
                        .ray_hit(w)
                        .map_err(|e| diag(e, s))?
                        .collider,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetRaycastPosition",
            vec![world.clone()],
            Some(vec.clone()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                Ok(vector_value(
                    r.borrow()
                        .physics
                        .ray_hit(w)
                        .map_err(|e| diag(e, s))?
                        .position,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetRaycastNormal",
            vec![world.clone()],
            Some(vec.clone()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                Ok(vector_value(
                    r.borrow()
                        .physics
                        .ray_hit(w)
                        .map_err(|e| diag(e, s))?
                        .normal,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "GetRaycastDistance",
            vec![world.clone()],
            Some(real()),
            move |_, a, s| {
                let w = handle(a, 0, "PhysicsWorld").map_err(|e| diag(e, s))?;
                Ok(Value::Real(
                    r.borrow()
                        .physics
                        .ray_hit(w)
                        .map_err(|e| diag(e, s))?
                        .distance as f64,
                ))
            },
        )?;
    }
    {
        let r = resources.clone();
        registry.register_typed(
            "SetPhysicsDebugDraw",
            vec![boolean()],
            None,
            move |_, a, s| {
                r.borrow_mut()
                    .physics
                    .set_debug_draw(boolean_arg(a, 0).map_err(|e| diag(e, s))?);
                Ok(Value::Boolean(true))
            },
        )?;
    }
    {
        let target = scene.clone();
        registry.register_typed("DrawPhysicsDebug", vec![], None, move |_, a, s| {
            if !a.is_empty() {
                return Err(diag("DrawPhysicsDebug expects no arguments".into(), s));
            }
            let geometry = target.borrow().resources.borrow().physics.debug_geometry();
            target
                .borrow_mut()
                .push_geometry(geometry)
                .map_err(|e| diag(format!("debug draw failed: {e:?}"), s))?;
            Ok(Value::Boolean(true))
        })?;
    }
    Ok(())
}
fn parse_points(input: &str) -> Result<Vec<[f32; 2]>, String> {
    input
        .split(';')
        .map(|part| {
            let mut xy = part.split(',');
            let x = xy
                .next()
                .ok_or("missing polygon x")?
                .trim()
                .parse::<f32>()
                .map_err(|_| "invalid polygon x")?;
            let y = xy
                .next()
                .ok_or("missing polygon y")?
                .trim()
                .parse::<f32>()
                .map_err(|_| "invalid polygon y")?;
            if xy.next().is_some() || !x.is_finite() || !y.is_finite() {
                return Err("polygon points must be finite x,y pairs".into());
            }
            Ok([x, y])
        })
        .collect()
}
