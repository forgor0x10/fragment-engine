use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Vec2 {
    pub(crate) x: f32,
    pub(crate) y: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Color3 {
    pub(crate) r: u8,
    pub(crate) g: u8,
    pub(crate) b: u8,
}

#[derive(Clone, Deserialize, PartialEq, Serialize)]
pub(crate) enum ScriptState {
    Disabled,
    Enabled,
    Crashed,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Script {
    pub(crate) source: String,
    pub(crate) state: ScriptState,
    pub(crate) allow_in_editor: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Transform2D {
    pub(crate) position: Vec2,
    pub(crate) rotation: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Visual {
    pub(crate) color: Color3,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Rect2D {
    pub(crate) size: Vec2,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Line2D {
    pub(crate) points: Vec<Vec2>,
    pub(crate) draw_lines: bool,
    pub(crate) line_width: f32,
    pub(crate) line_closed: bool,
    pub(crate) draw_points: bool,
    pub(crate) point_radius: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Transform2DSync {
    pub(crate) sync_with: u32,
    pub(crate) position_offset: Vec2,
    pub(crate) rotation_offset: f32,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Scene {
    pub(crate) next_entity: u32,
    pub(crate) entities: Vec<u32>,
    pub(crate) script: HashMap<u32, Script>,
    pub(crate) transform: HashMap<u32, Transform2D>,
    pub(crate) visual: HashMap<u32, Visual>,
    pub(crate) rect: HashMap<u32, Rect2D>,
    pub(crate) line: HashMap<u32, Line2D>,
    pub(crate) transform_sync: HashMap<u32, Transform2DSync>,
}

impl Scene {
    pub(crate) fn new() -> Self {
        Self {
            next_entity: 0,
            entities: Vec::new(),
            script: HashMap::new(),
            transform: HashMap::new(),
            visual: HashMap::new(),
            line: HashMap::new(),
            rect: HashMap::new(),
            transform_sync: HashMap::new(),
        }
    }

    pub(crate) fn component_summary(&self, entity: u32) -> String {
        let mut names = Vec::new();

        if self.script.contains_key(&entity) {
            names.push("Script");
        }
        if self.transform.contains_key(&entity) {
            names.push("Transform2D");
        }
        if self.visual.contains_key(&entity) {
            names.push("Visual");
        }
        if self.rect.contains_key(&entity) {
            names.push("Rect2D");
        }
        if self.line.contains_key(&entity) {
            names.push("Line2D");
        }
        if self.transform_sync.contains_key(&entity) {
            names.push("Transform2DSync")
        }

        if names.is_empty() {
            String::from("Dummy")
        } else {
            names.join(" + ")
        }
    }

    pub(crate) fn create_entity(&mut self) -> u32 {
        let entity = self.next_entity;
        self.next_entity += 1;
        self.entities.push(entity);
        entity
    }

    pub(crate) fn remove_entity(&mut self, entity: u32) {
        self.entities.retain(|&e| e != entity);

        self.script.remove(&entity);
        self.transform.remove(&entity);
        self.visual.remove(&entity);
        self.rect.remove(&entity);
        self.line.remove(&entity);
        self.transform_sync.remove(&entity);
    }
}

pub(crate) fn save_world(
    scenes: &HashMap<String, Scene>,
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let world = serde_json::to_string(scenes)?;
    std::fs::write(path, world)?;
    Ok(())
}

pub(crate) fn load_world(path: &str) -> Result<HashMap<String, Scene>, Box<dyn std::error::Error>> {
    let world = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&world)?)
}
