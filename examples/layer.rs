use sntk::{
    platform::{init_client, wayland::TopLevel},
    widget::{DivStyle, Label, Layer, Unit::*, WidgetBuilder},
};
use sntk_core::widget::{Map, Widget};
use vanilla::window::{manager::WindowBuilder, toplevel::TopLevelBuilder};

fn window() -> impl Widget<()> {
    DivStyle::default()
        .background("#ffF65275")
        .border("#ff0080FF")
        .border_width(2.)
        .radii([Percent(10.); 4])
        .finish(
            Layer::new(subsurface_builder)
                .max_size()
                .with_height(Absolute(50.))
                .with_width(Absolute(300.))
                .min_size(),
        )
}

fn subsurface_builder(_: &mut ()) -> Box<dyn Widget<()>> {
    Box::new(
        Map::new(Label::default(), |_| "this text is in a subsurface!")
            .wrap()
            .min_size(),
    )
}

fn main() {
    let (mut event_loop, mut client) = init_client(());

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((100, 100))
            .as_dyn(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
