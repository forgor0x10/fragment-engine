use egui_macroquad::egui;
use std::process::Command;

use crate::components::World;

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
    pub(crate) entity_list_open: bool,
    pub(crate) inspector_open: bool,
    pub(crate) selected_entity_id: Option<u32>,
}

impl EditorUi {
    pub(crate) fn new() -> Self {
        Self {
            entity_list_open: false,
            inspector_open: false,
            selected_entity_id: None,
        }
    }
}

pub(crate) fn draw(world: &mut World, editor_ui: &mut EditorUi) {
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
                                match World::load(PROJECT_PATH) {
                                    Ok(loaded_world) => *world = loaded_world,
                                    Err(error) => eprintln!("Could not load project: {error}"),
                                }
                                ui.close_menu();
                            }
                            if ui.button("Save").clicked() {
                                if let Err(error) = world.save(PROJECT_PATH) {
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
                        });
                        ui.menu_button("Tab", |ui| {
                            if ui.button("Entities").clicked() {
                                editor_ui.entity_list_open = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Close All").clicked() {
                                editor_ui.entity_list_open = false;
                                editor_ui.inspector_open = false;
                                ui.close_menu();
                            }
                        });
                    });
            });

        egui::Window::new("Entities")
            .open(&mut editor_ui.entity_list_open)
            .show(egui_ctx, |ui| {
                let mut to_remove = None;

                if world.entities.is_empty() {
                    ui.label("No entities");
                } else {
                    for (i, entity) in world.entities.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("{}.", i));
                            if ui.button(format!("Entity {}", entity)).clicked() {
                                editor_ui.selected_entity_id = Some(*entity);
                                editor_ui.inspector_open = true;
                            }
                            ui.label(world.component_summary(*entity));
                            if ui.button("-").clicked() {
                                to_remove = Some(i);
                            }
                        });
                    }
                }

                if ui.button("+").clicked() {
                    let entity = world.next_entity;
                    world.next_entity += 1;
                    world.entities.push(entity);
                    ui.close_menu();
                }

                if let Some(i) = to_remove {
                    world.entities.remove(i);
                }
            });

        egui::Window::new("Entity Properties")
            .open(&mut editor_ui.inspector_open)
            .show(egui_ctx, |ui| {
                if let Some(selected_entity_id) = editor_ui.selected_entity_id
                    && world.entities.contains(&selected_entity_id)
                {
                    egui::CollapsingHeader::new(format!(
                        "Entity {} ({})",
                        selected_entity_id,
                        world.component_summary(selected_entity_id)
                    ))
                    .default_open(true)
                    .show(ui, |ui| {
                        world.inspect(selected_entity_id, ui);
                    });
                } else {
                    ui.label("No entity could be found");
                }
            });
    });
}
