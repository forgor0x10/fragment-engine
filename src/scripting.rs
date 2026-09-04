use macroquad::{input::KeyCode, prelude as mq};
use rhai::{Array, Dynamic, Engine, FuncRegistration, Module, Scope};

use crate::components::{Color3, Line2D, Rect2D, ScriptState, Transform2D, Vec2, Visual};

pub(crate) fn build_engine() -> Engine {
    let mut engine = Engine::new();

    let mut module = Module::new();

    FuncRegistration::new("get_axis_h").set_into_module(&mut module, || -> f64 {
        let mut x = 0.0;
        if mq::is_key_down(KeyCode::Left) {
            x -= 1.0;
        }
        if mq::is_key_down(KeyCode::Right) {
            x += 1.0;
        }
        x
    });

    FuncRegistration::new("get_axis_v").set_into_module(&mut module, || -> f64 {
        let mut x = 0.0;
        if mq::is_key_down(KeyCode::Up) {
            x -= 1.0;
        }
        if mq::is_key_down(KeyCode::Down) {
            x += 1.0;
        }
        x
    });

    engine.register_static_module("Input", module.into());

    engine.register_fn("get_time", || -> f64 { mq::get_time() });
    engine.register_fn("get_delta_time", || -> f64 { mq::get_frame_time() as f64 });

    engine
        .register_type_with_name::<Vec2>("Vec2")
        .register_fn("Vec2", |x: f64, y: f64| Vec2 {
            x: x as f32,
            y: y as f32,
        })
        .register_fn("+", |a: Vec2, b: Vec2| Vec2 {
            x: a.x + b.x,
            y: a.y + b.y,
        })
        .register_fn("-", |a: Vec2, b: Vec2| Vec2 {
            x: a.x - b.x,
            y: a.y - b.y,
        })
        .register_fn("*", |a: Vec2, b: Vec2| Vec2 {
            x: a.x * b.x,
            y: a.y * b.y,
        })
        .register_fn("/", |a: Vec2, b: Vec2| Vec2 {
            x: a.x / b.x,
            y: a.y / b.y,
        })
        .register_get_set(
            "x",
            |v: &mut Vec2| v.x as f64,
            |v: &mut Vec2, x: f64| v.x = x as f32,
        )
        .register_get_set(
            "y",
            |v: &mut Vec2| v.y as f64,
            |v: &mut Vec2, y: f64| v.y = y as f32,
        );

    engine
        .register_type_with_name::<Color3>("Color3")
        .register_fn("Color3", |r: i64, g: i64, b: i64| Color3 {
            r: r as u8,
            g: g as u8,
            b: b as u8,
        })
        .register_get_set(
            "r",
            |c: &mut Color3| c.r as i64,
            |c: &mut Color3, v: i64| c.r = v as u8,
        )
        .register_get_set(
            "g",
            |c: &mut Color3| c.g as i64,
            |c: &mut Color3, v: i64| c.g = v as u8,
        )
        .register_get_set(
            "b",
            |c: &mut Color3| c.b as i64,
            |c: &mut Color3, v: i64| c.b = v as u8,
        );

    engine
        .register_type_with_name::<Transform2D>("Transform2D")
        .register_get_set(
            "position",
            |t: &mut Transform2D| t.position.clone(),
            |t: &mut Transform2D, v: Vec2| t.position = v,
        )
        .register_get_set(
            "rotation",
            |t: &mut Transform2D| t.rotation as f64,
            |t: &mut Transform2D, v: f64| t.rotation = v as f32,
        );

    engine
        .register_type_with_name::<Visual>("Visual")
        .register_get_set(
            "color",
            |v: &mut Visual| v.color.clone(),
            |v: &mut Visual, c: Color3| v.color = c,
        );

    engine
        .register_type_with_name::<Rect2D>("Rect2D")
        .register_get_set(
            "size",
            |r: &mut Rect2D| r.size.clone(),
            |r: &mut Rect2D, v: Vec2| r.size = v,
        );

    engine
        .register_type_with_name::<Line2D>("Line2D")
        .register_get_set(
            "draw_lines",
            |l: &mut Line2D| l.draw_lines,
            |l: &mut Line2D, v: bool| l.draw_lines = v,
        )
        .register_get_set(
            "line_width",
            |l: &mut Line2D| l.line_width as f64,
            |l: &mut Line2D, v: f64| l.line_width = v as f32,
        )
        .register_get_set(
            "line_closed",
            |l: &mut Line2D| l.line_closed,
            |l: &mut Line2D, v: bool| l.line_closed = v,
        )
        .register_get_set(
            "draw_points",
            |l: &mut Line2D| l.draw_points,
            |l: &mut Line2D, v: bool| l.draw_points = v,
        )
        .register_get_set(
            "point_radius",
            |l: &mut Line2D| l.point_radius as f64,
            |l: &mut Line2D, v: f64| l.point_radius = v as f32,
        )
        .register_get_set(
            "points",
            |l: &mut Line2D| -> Array {
                l.points.iter().map(|p| Dynamic::from(p.clone())).collect()
            },
            |l: &mut Line2D, arr: Array| {
                l.points = arr
                    .into_iter()
                    .filter_map(|d| d.try_cast::<Vec2>())
                    .collect();
            },
        );

    engine
}

pub(crate) struct EntityComponents<'a> {
    pub transform: Option<&'a mut Transform2D>,
    pub visual: Option<&'a mut Visual>,
    pub rect: Option<&'a mut Rect2D>,
    pub line: Option<&'a mut Line2D>,
}

pub(crate) fn run_entity_script(
    engine: &Engine,
    source: &str,
    state: &mut ScriptState,
    scope: &mut Scope<'static>,
    components: EntityComponents,
) {
    if !scope.contains("state") {
        scope.push("state", rhai::Map::new());
    }

    if let Some(t) = &components.transform {
        scope.set_value("transform", (*t).clone());
    }
    if let Some(v) = &components.visual {
        scope.set_value("visual", (*v).clone());
    }
    if let Some(r) = &components.rect {
        scope.set_value("rect", (*r).clone());
    }
    if let Some(l) = &components.line {
        scope.set_value("line", (*l).clone());
    }

    if let Err(e) = engine.run_with_scope(scope, source) {
        eprintln!("script error: {e}");
        *state = ScriptState::Crashed;
        *scope = Scope::new();
        return;
    }

    if let Some(t) = components.transform
        && let Some(v) = scope.get_value::<Transform2D>("transform")
    {
        *t = v;
    }
    if let Some(v) = components.visual
        && let Some(nv) = scope.get_value::<Visual>("visual")
    {
        *v = nv;
    }
    if let Some(r) = components.rect
        && let Some(nr) = scope.get_value::<Rect2D>("rect")
    {
        *r = nr;
    }
    if let Some(l) = components.line
        && let Some(nl) = scope.get_value::<Line2D>("line")
    {
        *l = nl;
    }
}
