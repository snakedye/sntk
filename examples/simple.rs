use renderer::shader::rectangle;
use sntk::{
    platform::{init_client, wayland::TopLevel},
    widget::{DivStyle, Label, Unit::*, WidgetBuilder},
};
use sntk_core::widget::{Map, OwnedMap, Widget};
use vanilla::window::{manager::WindowBuilder, toplevel::TopLevelBuilder};

fn window() -> impl Widget<()> {
    DivStyle::default()
        .background("#ffF65275")
        .border("#ff0080FF")
        .border_width(2.)
        .radii([Percent(10.); 4])
        .finish(
            OwnedMap::new(Label::default(), |_| "hello my world! hello my friend")
                .column(rectangle::Fill::default().color("#ff66B2FF"))
                .padding([5.; 4]),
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
