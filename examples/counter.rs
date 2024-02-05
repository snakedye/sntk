use sntk::{
    platform::{init_client, wayland::TopLevel},
    widget::{DivStyle, Label, Progress, WidgetBuilder},
};
use sntk_core::{widget::{Application, OwnedMap, Widget}, Lens};
use vanilla::window::{manager::WindowBuilder, toplevel::TopLevelBuilder};

pub struct Count(i32);

impl Application for Count {
    type Message = ();
    type Theme = ();
}

fn button() -> impl Widget<Count> {
    DivStyle::default()
        .background((0, 0, 0, 0.4))
        .finish(
            OwnedMap::new(Label::default(), |_: &Count| "Click Me!")
                .padding([5.; 4])
                .on_left_click(|_, _, c: &mut Count| {
                    c.0 += 1;
                })
                .on_right_click(|_, _, c: &mut Count| {
                    c.0 -= 1;
                }),
        )
        .min_size()
}

fn window() -> impl Widget<Count> {
    DivStyle::default().background("#fffafafa").finish(
            OwnedMap::new(Label::default(), |c: &Count| c.0.to_string())
            .padding([10.; 4])
            .min_size()
            // .row(
            //     OwnedMap::new(Progress::new(), |c: &Count| c.0 as f32)
            //     .padding([10.; 4])
            //     .min_size()
            // )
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
