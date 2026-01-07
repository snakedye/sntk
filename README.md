# sntk

`sntk` is a Rust-based UI toolkit designed with a modular architecture, featuring a declarative widget system and a damage-aware rendering pipeline. It utilizes a workspace-based structure to separate core logic, scene management, and platform-specific rendering.

## Features

* **Declarative Widget Builder**: Compose complex user interfaces using a fluent builder API.
* **Modular Architecture**: Separated into dedicated crates for core logic (`sntk-core`), scene description (`scene`), and rendering (`renderer`).
* **Flexible Layout Engine**: Features a Flutter-inspired box constraint model supporting alignments like Start, Center, and End.
* **Damage-Aware Rendering**: Optimized drawing backend that only repaints modified areas of the scene.
* **Wayland Support**: Built-in support for Wayland surfaces and top-level windows.
* **Rich Widget Set**: Includes standard components such as `Button`, `Label`, `Scroll`, `Stack`, `Slider`, and more.

## Project Structure

The project is organized into the following workspace members:

* **`sntk-core`**: Defines the foundational `Widget` trait, event handling, lifecycle management, and basic layout constraints.
* **`scene`**: Manages the scene graph, rect-based allocations, and shader abstractions.
* **`renderer`**: The drawing engine powered by `tiny-skia` for 2D graphics and `cosmic-text` for advanced text shaping and rendering.
* **`sntk`**: The high-level crate providing the public widget API and platform-specific implementations (e.g., Wayland).


## Dependencies

Key dependencies used across the project include:

* `tiny-skia`: For high-performance 2D vector graphics.
* `cosmic-text`: For text shaping and layout.
* `bitflags`: For efficient flag management.
* `vanilla`: Shell integration for Wayland.

## Example Usage

The following example demonstrates how to create a simple window with a styled label and a background:

```rust
use renderer::shader::rectangle;
use sntk::{
    platform::{init_client, wayland::TopLevel},
    widget::{DivStyle, Label, Unit::*, WidgetBuilder},
};
use sntk_core::widget::Widget;
use vanilla::{shell::toplevel::TopLevelBuilder, ShellBuilder};

fn window() -> impl Widget<()> {
    DivStyle::default()
        .background("#ffF65275")
        .border("#ff0080FF")
        .border_width(2.)
        .radii([Percent(10.); 4])
        .finish(
            Label::fixed("hello my world!")
                .column(rectangle::Fill::default().color("#ff66B2FF"))
                .padding([5.; 4]),
        )
}

fn main() {
    let (mut event_loop, mut client) = init_client(());

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((100, 100))
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}

```
