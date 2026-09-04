use egui_macroquad::egui;
use std::{collections::HashMap, process::Command};

use crate::components::{Scene, load_world, save_world};

const PROJECT_PATH: &str = "project.json";

fn launch_playtest() -> Result<(), Box<dyn std::error::Error>> {
    let executable = std::env::current_exe()?;
    let working_directory = std::env::current_dir()?;

    Command::new(executable)
        .current_dir(working_directory)
        .arg("--playtest")
        .spawn()?;

    Ok(())
}

pub(crate) struct EditorUi {
    pub(crate) scene_list_open: bool,
    pub(crate) entity_list_open: bool,
    pub(crate) inspector_open: bool,
    pub(crate) selected_entity_id: Option<u32>,
    pub(crate) selected_scene: String,
    pub(crate) new_scene_name: String,
}

impl EditorUi {
    pub(crate) fn new() -> Self {
        Self {
            scene_list_open: false,
            entity_list_open: false,
            inspector_open: false,
            selected_entity_id: None,
            selected_scene: "main".to_owned(),
            new_scene_name: String::new(),
        }
    }
}

pub(crate) fn normalize_scenes(scenes: &mut HashMap<String, Scene>, editor_ui: &mut EditorUi) {
    scenes.entry("main".to_owned()).or_insert_with(Scene::new);

    if !scenes.contains_key(&editor_ui.selected_scene) {
        editor_ui.selected_scene = "main".to_owned();
        editor_ui.selected_entity_id = None;
    }
}

pub(crate) fn draw(scenes: &mut HashMap<String, Scene>, editor_ui: &mut EditorUi) {
    normalize_scenes(scenes, editor_ui);

    egui_macroquad::ui(|egui_ctx| {
        egui_ctx.style_mut(|style| {
            style.visuals.window_shadow = egui::Shadow::NONE;
        });

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::TRANSPARENT))
            .show(egui_ctx, |ui| {
                ui.allocate_rect(ui.max_rect(), egui::Sense::click())
                    .context_menu(|ui| {
                        ui.menu_button("Project", |ui| {
                            if ui.button("Load").clicked() {
                                match load_world(PROJECT_PATH) {
                                    Ok(loaded_scenes) => {
                                        *scenes = loaded_scenes;
                                        editor_ui.selected_entity_id = None;
                                    }
                                    Err(error) => eprintln!("Could not load project: {error}"),
                                }
                                ui.close_menu();
                            }
                            if ui.button("Save").clicked() {
                                if let Err(error) = save_world(scenes, PROJECT_PATH) {
                                    eprintln!("Could not save project: {error}");
                                }
                                ui.close_menu();
                            }
                            if ui.button("Playtest").clicked() {
                                if let Err(error) = launch_playtest() {
                                    eprintln!("Could not launch playtest: {error}");
                                }
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Quit").clicked() {
                                std::process::exit(0);
                            }
                            if ui.button("Save & Quit").clicked() {
                                if let Err(error) = save_world(scenes, PROJECT_PATH) {
                                    eprintln!("Could not save project: {error}");
                                } else {
                                    std::process::exit(0);
                                }
                            }
                        });
                        ui.menu_button("Tab", |ui| {
                            if ui.button("Scenes").clicked() {
                                editor_ui.scene_list_open = true;
                                ui.close_menu();
                            }
                            if ui.button("Entities").clicked() {
                                editor_ui.entity_list_open = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Close All").clicked() {
                                editor_ui.scene_list_open = false;
                                editor_ui.entity_list_open = false;
                                editor_ui.inspector_open = false;
                                ui.close_menu();
                            }
                        });
                    });
            });

        let mut to_remove = Option::<String>::None;

        egui::Window::new("Scenes")
            .open(&mut editor_ui.scene_list_open)
            .show(egui_ctx, |ui| {
                if scenes.is_empty() {
                    ui.label("No scenes");
                } else {
                    for (i, (scene_name, _)) in scenes.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("{}.", i + 1));
                            if ui.button(scene_name).clicked() {
                                editor_ui.selected_scene = scene_name.to_owned();
                            }
                            if ui.button("-").clicked() {
                                to_remove = Some(scene_name.to_owned());
                            }
                        });
                    }
                }

                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut editor_ui.new_scene_name);
                    if ui.button("+").clicked() {
                        let new_scene_name = editor_ui.new_scene_name.to_owned();
                        scenes.insert(new_scene_name.to_owned(), Scene::new());
                        editor_ui.selected_scene = new_scene_name.to_owned();
                        editor_ui.new_scene_name.clear();
                        ui.close_menu();
                    }
                });
            });

        if let Some(scene_name) = to_remove {
            scenes.remove(&scene_name);
            normalize_scenes(scenes, editor_ui);
        }

        let scene = scenes
            .get_mut(&editor_ui.selected_scene)
            .expect("scene selection should be normalized");

        egui::Window::new("Entities")
            .open(&mut editor_ui.entity_list_open)
            .show(egui_ctx, |ui| {
                ui.label(format!("Scene: {}", editor_ui.selected_scene));

                let mut to_remove = Option::<u32>::None;
                if scene.entities.is_empty() {
                    ui.label("No entities");
                } else {
                    for (i, entity) in scene.entities.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("{}.", i));
                            if ui.button(format!("Entity {}", entity)).clicked() {
                                editor_ui.selected_entity_id = Some(*entity);
                                editor_ui.inspector_open = true;
                            }
                            ui.label(scene.component_summary(*entity));
                            if ui.button("-").clicked() {
                                to_remove = Some(*entity);
                            }
                        });
                    }
                }

                if ui.button("+").clicked() {
                    scene.create_entity();
                    ui.close_menu();
                }

                if let Some(i) = to_remove {
                    scene.remove_entity(i);
                }
            });

        egui::Window::new("Entity Properties")
            .open(&mut editor_ui.inspector_open)
            .show(egui_ctx, |ui| {
                if let Some(selected_entity_id) = editor_ui.selected_entity_id
                    && scene.entities.contains(&selected_entity_id)
                {
                    egui::CollapsingHeader::new(format!(
                        "Entity {} ({})",
                        selected_entity_id,
                        scene.component_summary(selected_entity_id)
                    ))
                    .default_open(true)
                    .show(ui, |ui| {
                        scene.inspect(selected_entity_id, ui);
                    });
                } else {
                    ui.label("No entity could be found");
                }
            });
    });
}
