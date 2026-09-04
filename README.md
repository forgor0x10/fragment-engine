# Fragment Engine

Fragment Engine is a tiny (like teeny tiny) 2D entity editor and playtest runtime written in Rust. It uses Macroquad for rendering, egui for the editor interface, and Rhai for entity scripts.

![Editor](assets/readme/editor.png)

## Run

Start the editor with:

```sh
cargo run
```

Start directly in playtest mode with:

```sh
cargo run -- --playtest
```

Playtest mode loads the selected project from `project.json` in the current directory. The editor can save and load this scene through its project menu.

## Editor

Right-click the editor viewport to open the context menu:

- `Project > Save` writes the selected project to `project.json`.
- `Project > Load` loads the selected project from `project.json`.
- `Project > Playtest` launches a playtest window. You'll probably want to save the project before this.
- `Tab > Entities` opens the entity list.

Use the entity list to add, select, or remove entities. Selecting an entity opens its properties inspector, where its components can be edited.

Supported components (for now) include `Script`, `Transform2D`, `Visual`, `Rect2D`, `Line2D`, and `TransformSync2D`.

## Scripting

Entity scripts use Rhai. You can read more about it [here](https://rhai.rs/book/ref/index.html).

Scripts can access the entity's available components through `transform`, `visual`, `rect`, `line`, and so on.\
Some runtime examples:

```rust
fn Input::get_axis_h() -> -1.0f64..=1.0f64  // Left and Right arrow keys
fn Input::get_axis_v() -> -1.0f64..=1.0f64  // Up and Down arrow keys
fn get_time() -> f64
fn get_delta_time() -> f64
```

All persistent variables should be stored in the `state` dictionary\
`state` is mutable:

```rust
// This persists
if !state.contains("x_velocity") { state.x_velocity = 0.0; }

// This doesn't!
let speed = 100.0;
let dt = get_delta_time();

state.x_velocity += Input::get_axis_h();
state.x_velocity *= 0.9; // Lower velocity over time

transform.position.x += state.x_velocity * speed * dt;
```

All scripts are rerun each frame.

There is currently no way to save scripts externally. Everything is stored in plain text in the project json file (whoops)

Scripts can be enabled to execute in the editor with the component's `allow_in_editor` option, similar to the concept of tool scripts from Godot.
