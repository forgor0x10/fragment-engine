mod components;
mod editor;
mod inspector;
mod scripting;

use std::collections::HashMap;

use macroquad::prelude as mq;

use components::Scene;
use editor::{EditorUi, draw as draw_editor, normalize_scenes};
use scripting::{EntityComponents, build_engine, run_entity_script};

use crate::components::ScriptState;

fn is_playtest() -> bool {
    std::env::args().any(|arg| arg == "--playtest")
}

fn window_conf() -> mq::Conf {
    let playtest = is_playtest();

    mq::Conf {
        window_title: if playtest {
            "fragment (Playtest)".to_owned()
        } else {
            "fragment (Editor)".to_owned()
        },
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut scenes = HashMap::<String, Scene>::new();
    scenes.insert("main".to_owned(), Scene::new());

    let mut editor_ui = EditorUi::new();

    let script_engine = build_engine();
    let mut script_scopes: HashMap<u32, rhai::Scope<'static>> = HashMap::new();

    let playtest = is_playtest();
    if playtest {
        match Scene::load("project.json") {
            Ok(loaded_scene) => {
                scenes.insert("main".to_owned(), loaded_scene);
            }
            Err(error) => {
                eprintln!("Could not load project: {error}");
            }
        }
    }

    loop {
        mq::clear_background(if playtest {
            mq::BLACK
        } else {
            mq::Color::from_hex(0x202020)
        });

        let vw_scale = (mq::screen_width() / 800.0).min(mq::screen_height() / 600.0);
        let vw_width = (800.0 * vw_scale).round() as i32;
        let vw_height = (600.0 * vw_scale).round() as i32;
        let vw_x = ((mq::screen_width() - vw_width as f32) / 2.0).round() as i32;
        let vw_y = ((mq::screen_height() - vw_height as f32) / 2.0).round() as i32;
        let mut game_camera =
            mq::Camera2D::from_display_rect(mq::Rect::new(0.0, 0.0, 800.0, 600.0));
        game_camera.zoom.y *= -1.0;
        game_camera.viewport = Some((vw_x, vw_y, vw_width, vw_height));
        mq::set_camera(&game_camera);

        mq::draw_rectangle(0.0, 0.0, 800.0, 600.0, mq::BLACK);

        normalize_scenes(&mut scenes, &mut editor_ui);
        let scene = scenes.get_mut(&editor_ui.selected_scene).unwrap();

        for entity in &scene.entities {
            if let Some(script) = scene.script.get_mut(entity)
                && (playtest || script.allow_in_editor)
                && script.state == ScriptState::Enabled
            {
                let scope = script_scopes.entry(*entity).or_default();

                run_entity_script(
                    &script_engine,
                    &script.source,
                    &mut script.state,
                    scope,
                    EntityComponents {
                        transform: scene.transform.get_mut(entity),
                        visual: scene.visual.get_mut(entity),
                        rect: scene.rect.get_mut(entity),
                        line: scene.line.get_mut(entity),
                    },
                );
            }

            let scene_transform_clone = scene.transform.clone();
            if let Some(transform) = scene.transform.get_mut(entity)
                && let Some(sync) = scene.transform_sync.get(entity)
                && let Some(source) = scene_transform_clone.get(&sync.sync_with)
            {
                transform.position.x = source.position.x + sync.position_offset.x;
                transform.position.y = source.position.y + sync.position_offset.y;
                transform.rotation = source.rotation + sync.rotation_offset;
            }

            if let (Some(entity_2d), Some(visual), Some(rect)) = (
                scene.transform.get(entity),
                scene.visual.get(entity),
                scene.rect.get(entity),
            ) {
                mq::draw_rectangle_ex(
                    entity_2d.position.x,
                    entity_2d.position.y,
                    rect.size.x,
                    rect.size.y,
                    mq::DrawRectangleParams {
                        offset: mq::Vec2::new(0.5, 0.5),
                        rotation: entity_2d.rotation,
                        color: mq::Color::from_rgba(
                            visual.color.r,
                            visual.color.g,
                            visual.color.b,
                            255,
                        ),
                    },
                );
            }

            if let (Some(visual), Some(line_2d)) =
                (scene.visual.get(entity), scene.line.get(entity))
            {
                let color =
                    mq::Color::from_rgba(visual.color.r, visual.color.g, visual.color.b, 255);

                if line_2d.draw_lines && line_2d.points.len() >= 2 {
                    for i in 0..line_2d.points.len() - 1 {
                        let points = (&line_2d.points[i], &line_2d.points[i + 1]);
                        mq::draw_line(
                            points.0.x,
                            points.0.y,
                            points.1.x,
                            points.1.y,
                            line_2d.line_width,
                            color,
                        );
                    }

                    if line_2d.line_closed && line_2d.points.len() >= 3 {
                        let points = (
                            &line_2d.points.last().unwrap(),
                            &line_2d.points.first().unwrap(),
                        );
                        mq::draw_line(
                            points.0.x,
                            points.0.y,
                            points.1.x,
                            points.1.y,
                            line_2d.line_width,
                            color,
                        );
                    }
                }
                if line_2d.draw_points {
                    for point in line_2d.points.iter() {
                        mq::draw_circle(point.x, point.y, line_2d.point_radius, color);
                    }
                }
            }
        }

        mq::set_default_camera();

        if !playtest {
            draw_editor(&mut scenes, &mut editor_ui);
            egui_macroquad::draw();
        }

        mq::next_frame().await;
    }
}
