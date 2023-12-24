use sntk::{
    platform::{init_client, wayland::TopLevel},
    widget::{DivStyle, Label, WidgetBuilder},
};
use sntk_core::{
    style::DefaultStyleSheet,
    widget::{Application, Map, Widget},
};
use vanilla::window::{manager::WindowBuilder, toplevel::TopLevelBuilder};

pub struct Count(i32);

bitflags::bitflags! {
    #[derive(Debug, PartialEq, Clone, Copy)]
    pub struct CountFlags: u32 {
        const UPDATE = 1;
    }
}

impl Application for Count {
    type Flags = CountFlags;
    type StyleSheet = DefaultStyleSheet;
}

fn button() -> impl Widget<Count> {
    DivStyle::default()
        .background((0, 0, 0, 0.8))
        .finish(
            Map::new(Label::default(), |_: &mut Count| "Click Me!")
                .on_left_click(|c: &mut Count| {
                    c.0 += 1;
                })
                .on_right_click(|c: &mut Count| {
                    c.0 -= 1;
                }),
        )
        .padding([10.; 4])
}

fn window() -> impl Widget<Count> {
    DivStyle::default()
        .background("#fffafafa")
        .border((0, 0, 0, 0.4))
        .border_width(2.)
        .radii([5.; 4])
        .finish(
            Map::new(Label::default(), |c: &mut Count| c.0.to_string())
                .padding([10.; 4])
                .flags(CountFlags::UPDATE)
                .row(button()),
        )
}

fn main() {
    let (mut event_loop, mut client) = init_client(Count(0));

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((100, 100))
            .as_dyn(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
