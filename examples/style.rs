use sntk::{
    platform::{init_client, wayland::TopLevel},
    style::DefaultStyleSheet,
    widget::{DivStyle, Label, WidgetBuilder},
};
use sntk_core::{
    widget::{Application, Map, Widget},
    DummyFlags,
};
use vanilla::window::{manager::WindowBuilder, toplevel::TopLevelBuilder};

struct Demo;

impl Application for Demo {
    type Flags = DummyFlags;
    type StyleSheet = DefaultStyleSheet;
}

fn window() -> impl Widget<Demo> {
    Map::new(Label::default(), |_| "hello my world!")
        .padding([10.; 4])
        .div(DivStyle::default())
        .element("button")
        .class("flat")
        .class("pill")
        .button()
        .column(
            Map::new(Label::default(), |_| "hello my friend!")
                .padding([10.; 4])
                .div(DivStyle::default())
                .element("button")
                .class("success")
                .button()
                .on_left_click(|cx, _| {
                    cx.platform().create_window(
                        sntk_core::window::WindowParams::Toplevel(
                            sntk_core::window::Toplevel::default(),
                        ),
                        Box::new(window()),
                    )
                })
                .padding([0., 0., 0., 10.]),
        )
        .row(
            Map::new(Label::default(), |_| "goodbye my lover!")
                .padding([10.; 4])
                .div(DivStyle::default())
                .element("button")
                .class("warning")
                .class("raised")
                .padding([10., 0., 0., 0.])
                .column(
                    Map::new(Label::default(), |_| "i will go!")
                        .padding([10.; 4])
                        .div(DivStyle::default())
                        .element("button")
                        .class("raised")
                        .class("error")
                        .on_left_click(|cx, _| cx.platform().close())
                        .padding([10., 0., 0., 10.]),
                ),
        )
        .min_size()
        .div(DivStyle::default())
        .element("window")
}

fn main() {
    let (mut event_loop, mut client) = init_client(Demo);

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((100, 100))
            .as_dyn(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
