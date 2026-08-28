use std::f32::consts::PI;

use egui_macroquad::egui;

use crate::components::{
    Color3, Line2D, Rect2D, Script, ScriptState, Transform2D, Transform2DSync, Vec2, Visual, World,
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

impl World {
    pub(crate) fn inspect(&mut self, entity: u32, ui: &mut egui::Ui) {
        let mut has_script = self.script.contains_key(&entity);
        if ui.checkbox(&mut has_script, "Script").changed() {
            if has_script {
                self.script.insert(
                    entity,
                    Script {
                        source: String::from("// Rhai source code goes here"),
                        state: ScriptState::Enabled,
                        allow_in_editor: true,
                    },
                );
            } else {
                self.script.remove(&entity);
            }
        }

        if let Some(script) = self.script.get_mut(&entity) {
            egui::CollapsingHeader::new("Script")
                .default_open(true)
                .show(ui, |ui| script.inspect(ui));
        }

        let mut has_transform = self.transform.contains_key(&entity);
        if ui.checkbox(&mut has_transform, "Transform2D").changed() {
            if has_transform {
                self.transform.insert(
                    entity,
                    Transform2D {
                        position: Vec2 { x: 0.0, y: 0.0 },
                        rotation: 0.0,
                    },
                );
            } else {
                self.transform.remove(&entity);
            }
        }

        if let Some(transform) = self.transform.get_mut(&entity) {
            egui::CollapsingHeader::new("Transform2D")
                .default_open(true)
                .show(ui, |ui| transform.inspect(ui));
        }

        let mut has_visual = self.visual.contains_key(&entity);
        if ui.checkbox(&mut has_visual, "Visual").changed() {
            if has_visual {
                self.visual.insert(
                    entity,
                    Visual {
                        color: Color3 {
                            r: 255,
                            g: 255,
                            b: 255,
                        },
                    },
                );
            } else {
                self.visual.remove(&entity);
            }
        }

        if let Some(visual) = self.visual.get_mut(&entity) {
            egui::CollapsingHeader::new("Visual")
                .default_open(true)
                .show(ui, |ui| visual.inspect(ui));
        }

        let mut has_rect = self.rect.contains_key(&entity);
        if ui.checkbox(&mut has_rect, "Rect2D").changed() {
            if has_rect {
                self.rect.insert(
                    entity,
                    Rect2D {
                        size: Vec2 { x: 64.0, y: 64.0 },
                    },
                );
            } else {
                self.rect.remove(&entity);
            }
        }

        if let Some(rect) = self.rect.get_mut(&entity) {
            egui::CollapsingHeader::new("Rect2D")
                .default_open(true)
                .show(ui, |ui| rect.inspect(ui));
        }

        let mut has_line = self.line.contains_key(&entity);
        if ui.checkbox(&mut has_line, "Line2D").changed() {
            if has_line {
                self.line.insert(
                    entity,
                    Line2D {
                        points: Vec::new(),
                        draw_lines: true,
                        line_width: 1.0,
                        line_closed: false,
                        draw_points: true,
                        point_radius: 2.0,
                    },
                );
            } else {
                self.line.remove(&entity);
            }
        }

        if let Some(line) = self.line.get_mut(&entity) {
            egui::CollapsingHeader::new("Line2D")
                .default_open(true)
                .show(ui, |ui| line.inspect(ui));
        }

        let mut has_transform_sync = self.transform_sync.contains_key(&entity);
        if ui
            .checkbox(&mut has_transform_sync, "TransformSync2D")
            .changed()
        {
            if has_transform_sync {
                self.transform_sync.insert(
                    entity,
                    Transform2DSync {
                        sync_with: 0,
                        position_offset: Vec2 { x: 0.0, y: 0.0 },
                        rotation_offset: 0.0,
                    },
                );
            } else {
                self.transform_sync.remove(&entity);
            }
        }

        if let Some(transform_sync) = self.transform_sync.get_mut(&entity) {
            egui::CollapsingHeader::new("Transform2DSync")
                .default_open(true)
                .show(ui, |ui| transform_sync.inspect(ui));
        }
    }
}
