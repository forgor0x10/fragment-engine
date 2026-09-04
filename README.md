# Fragment Engine

Fragment Engine is a tiny (like teeny tiny) 2D entity editor and playtest runtime written in Rust. It uses Macroquad for rendering, egui for the editor interface, and Rhai for entity scripts.

![Editor](assets/readme/editor.png)

## Requirements

- Rust and Cargo

## Run

Start the editor with:

```sh
cargo run
```

Start directly in playtest mode with:

```sh
cargo run -- --playtest
```

Playtest mode loads the selected scene from `project.json` in the current directory. The editor can save and load this scene through its project menu.

## Editor

Right-click the editor viewport to open the context menu:

- `Project > Save` writes the selected scene to `project.json`.
- `Project > Load` loads the selected scene from `project.json`.
- `Project > Playtest` launches a playtest window. You'll probably want to save the project before this.
- `Tab > Entities` opens the entity list.

Use the entity list to add, select, or remove entities. Selecting an entity opens its properties inspector, where its components can be edited.

Supported components (for now) include `Script`, `Transform2D`, `Visual`, `Rect2D`, `Line2D`, and `Transform2DSync`.

## Scripting

Entity scripts use Rhai. Scripts can access the entity's available components through `transform`, `visual`, `rect`, and `line`. At the moment the runtime also only provides:

```rust
Input::get_axis_h()  // Left and Right arrow keys
Input::get_axis_v()  // Up and Down arrow keys
get_time() /* and */ get_delta_time()
```

There is currently no way to save scripts externally. Everything is stored in plain text (whoops)

Scripts can be enabled to execute in the editor with the component's `allow_in_editor` option, similar to the concept of tool scripts from Godot.
