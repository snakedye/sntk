use sntk::{
    platform::{init_client, wayland::TopLevel},
    widget::{DivStyle, Label, Layer, Unit::*, WidgetBuilder},
};
use sntk_core::widget::Widget;
use vanilla::{shell::toplevel::TopLevelBuilder, ShellBuilder};

fn window() -> impl Widget<u32> {
    DivStyle::default()
        .background("#ffF65275")
        .border("#ff0080FF")
        .border_width(2.)
        .finish(
            Layer::new(label())
                .max_size()
                .with_height(Absolute(50.))
                .with_width(Absolute(300.))
                .min_size()
                .row(Layer::new(minus_button()).column(Layer::new(plus_button()))),
        )
}

fn label() -> impl Widget<u32> {
    Label::new(|count: &_| format!("This is the count: {}", count)).min_size()
}

fn plus_button() -> impl Widget<u32> {
    DivStyle::default()
        .background((0, 0, 0, 0.1))
        .finish(Label::new(|_: &_| "+").padding([10.; 4]).min_size())
        .on_left_click(|count, _, _| {
            *count += 1;
        })
}

fn minus_button() -> impl Widget<u32> {
    DivStyle::default()
        .background((0, 0, 0, 0.1))
        .finish(Label::new(|_: &_| "-").padding([10.; 4]).min_size())
        .on_left_click(|count, _, _| {
            *count -= 1;
        })
}

fn main() {
    let (mut event_loop, mut client) = init_client(10);

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((100, 100))
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
