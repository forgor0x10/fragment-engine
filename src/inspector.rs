use std::collections::HashMap;
use std::f32::consts::PI;

use egui_macroquad::egui;

use crate::components::{
    Color3, Line2D, Rect2D, Scene, Script, ScriptState, Transform2D, Transform2DSync, Vec2, Visual,
};

pub(crate) trait Inspectable {
    fn inspect(&mut self, ui: &mut egui::Ui);
}

impl Inspectable for Script {
    fn inspect(&mut self, ui: &mut egui::Ui) {
        ui.label("Source");
        ui.code_editor(&mut self.source);
        ui.horizontal(|ui| {
            ui.label("State");
            egui::ComboBox::from_id_salt("script_state")
                .selected_text(match self.state {
                    ScriptState::Disabled => "Disabled",
                    ScriptState::Enabled => "Enabled",
                    ScriptState::Crashed => "Crashed",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.state, ScriptState::Disabled, "Disabled");
                    ui.selectable_value(&mut self.state, ScriptState::Enabled, "Enabled");
                    ui.selectable_value(&mut self.state, ScriptState::Crashed, "Crashed");
                });
        });
        ui.checkbox(&mut self.allow_in_editor, "Allow In Editor");
    }
}

impl Inspectable for Transform2D {
    fn inspect(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Position");
            ui.add(
                egui::DragValue::new(&mut self.position.x)
                    .prefix("x: ")
                    .suffix("px"),
            );
            ui.add(
                egui::DragValue::new(&mut self.position.y)
                    .prefix("y: ")
                    .suffix("px"),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Rotation");
            let mut rotation = self.rotation.to_degrees();
            if ui
                .add(egui::DragValue::new(&mut rotation).suffix("deg."))
                .changed()
            {
                self.rotation = rotation.to_radians();

                while !(self.rotation >= 0.0 && self.rotation <= PI * 2.0) {
                    if self.rotation > PI * 2.0 {
                        self.rotation -= PI * 2.0;
                    } else if self.rotation < 0.0 {
                        self.rotation += PI * 2.0;
                    }
                }
            }
        });
    }
}

impl Inspectable for Visual {
    fn inspect(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Color");
            let mut color = [self.color.r, self.color.g, self.color.b];
            if ui.color_edit_button_srgb(&mut color).changed() {
                self.color.r = color[0];
                self.color.g = color[1];
                self.color.b = color[2];
            }
        });
    }
}

impl Inspectable for Rect2D {
    fn inspect(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Size");
            ui.add(
                egui::DragValue::new(&mut self.size.x)
                    .range(0.0..=f32::MAX)
                    .prefix("x: ")
                    .suffix("px"),
            );
            ui.add(
                egui::DragValue::new(&mut self.size.y)
                    .range(0.0..=f32::MAX)
                    .prefix("y: ")
                    .suffix("px"),
            );
        });
    }
}

impl Inspectable for Line2D {
    fn inspect(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new(format!("Points ({})", self.points.len()))
            .default_open(true)
            .show(ui, |ui| {
                let mut to_remove = None;

                for (i, point) in self.points.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("#{}", i));
                        ui.add(
                            egui::DragValue::new(&mut point.x)
                                .prefix("x: ")
                                .suffix("px"),
                        );
                        ui.add(
                            egui::DragValue::new(&mut point.y)
                                .prefix("y: ")
                                .suffix("px"),
                        );
                        if ui.button("-").clicked() {
                            to_remove = Some(i);
                        }
                    });
                }

                if let Some(i) = to_remove {
                    self.points.remove(i);
                }

                if ui.button("+").clicked() {
                    let last_point = self.points.last().unwrap_or(&Vec2 { x: 0.0, y: 0.0 });
                    self.points.push(Vec2 {
                        x: last_point.x,
                        y: last_point.y,
                    });
                }
            });

        ui.checkbox(&mut self.draw_lines, "Draw Lines");
        ui.add_enabled(
            self.draw_lines,
            egui::Checkbox::new(&mut self.line_closed, "Line Closed"),
        );
        ui.horizontal(|ui| {
            ui.label("Line Width");
            ui.add_enabled(
                self.draw_lines,
                egui::DragValue::new(&mut self.line_width)
                    .range(0.0..=f32::MAX)
                    .suffix("px"),
            );
        });

        ui.checkbox(&mut self.draw_points, "Draw Points");
        ui.horizontal(|ui| {
            ui.label("Point Radius");
            ui.add_enabled(
                self.draw_points,
                egui::DragValue::new(&mut self.point_radius)
                    .range(0.0..=f32::MAX)
                    .suffix("px"),
            );
        });
    }
}

impl Inspectable for Transform2DSync {
    fn inspect(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Sync With");
            ui.add(
                egui::DragValue::new(&mut self.sync_with)
                    .range(0..=i32::MAX)
                    .prefix("Entity "),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Position Offset");
            ui.add(
                egui::DragValue::new(&mut self.position_offset.x)
                    .prefix("x: ")
                    .suffix("px"),
            );
            ui.add(
                egui::DragValue::new(&mut self.position_offset.y)
                    .prefix("y: ")
                    .suffix("px"),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Rotation Offset");
            let mut rotation = self.rotation_offset.to_degrees();
            if ui
                .add(egui::DragValue::new(&mut rotation).suffix("deg."))
                .changed()
            {
                self.rotation_offset = rotation.to_radians();

                while !(self.rotation_offset >= 0.0 && self.rotation_offset <= PI * 2.0) {
                    if self.rotation_offset > PI * 2.0 {
                        self.rotation_offset -= PI * 2.0;
                    } else if self.rotation_offset < 0.0 {
                        self.rotation_offset += PI * 2.0;
                    }
                }
            }
        });
    }
}

impl Scene {
    pub(crate) fn inspect(&mut self, entity: u32, ui: &mut egui::Ui) {
        inspect_component(entity, ui, &mut self.script, "Script", || Script {
            source: String::from("// Rhai source code goes here"),
            state: ScriptState::Enabled,
            allow_in_editor: true,
        });

        inspect_component(entity, ui, &mut self.transform, "Transform2D", || {
            Transform2D {
                position: Vec2 { x: 0.0, y: 0.0 },
                rotation: 0.0,
            }
        });

        inspect_component(entity, ui, &mut self.visual, "Visual", || Visual {
            color: Color3 {
                r: 255,
                g: 255,
                b: 255,
            },
        });

        inspect_component(entity, ui, &mut self.rect, "Rect2D", || Rect2D {
            size: Vec2 { x: 64.0, y: 64.0 },
        });

        inspect_component(entity, ui, &mut self.line, "Line2D", || Line2D {
            points: Vec::new(),
            draw_lines: true,
            line_width: 1.0,
            line_closed: false,
            draw_points: true,
            point_radius: 2.0,
        });

        inspect_component(
            entity,
            ui,
            &mut self.transform_sync,
            "TransformSync2D",
            || Transform2DSync {
                sync_with: 0,
                position_offset: Vec2 { x: 0.0, y: 0.0 },
                rotation_offset: 0.0,
            },
        );
    }
}

fn inspect_component<T>(
    entity: u32,
    ui: &mut egui::Ui,
    components: &mut HashMap<u32, T>,
    checkbox_label: &str,
    default: impl FnOnce() -> T,
) where
    T: Inspectable,
{
    let mut enabled = components.contains_key(&entity);

    if ui.checkbox(&mut enabled, checkbox_label).changed() {
        if enabled {
            components.insert(entity, default());
        } else {
            components.remove(&entity);
        }
    }

    if let Some(component) = components.get_mut(&entity) {
        egui::CollapsingHeader::new(checkbox_label)
            .default_open(true)
            .show(ui, |ui| component.inspect(ui));
    }
}
