use renderer::shader::rectangle::Fill;
use scene::rect::{Size, Vec2D};
use sntk::{
    platform::{init_client, wayland::TopLevel},
    style::DefaultStyleSheet,
    widget::{DivStyle, Element, Label, WidgetBuilder, Window},
};
use sntk_core::widget::{Application, OwnedMap, Widget};
use vanilla::window::{manager::WindowBuilder, toplevel::TopLevelBuilder};

struct Demo;

impl Application for Demo {
    type Message = ();
    type Theme = DefaultStyleSheet;
}

fn content() -> impl Widget<Demo> {
    OwnedMap::new(Label::default(), |_| "hello my world!")
        .padding([10.; 4])
        .div(DivStyle::default())
        .element("button")
        .class("flat")
        .class("pill")
        .button()
        .on_left_click(|cx, serial, _| {
            let mut builder = sntk_core::window::Popup::default();
            builder.size = Some(Size::new(200, 200));
            builder.anchor = Vec2D::new(
                sntk_core::widget::Alignment::Center,
                sntk_core::widget::Alignment::Center,
            );
            cx.platform().builder().unwrap().create_window(
                sntk_core::window::WindowParams::Popup(builder),
                Box::new(popup()),
            )
        })
        .column(
            OwnedMap::new(Label::default(), |_| "hello my friend!")
                .class("")
                .padding([10.; 4])
                .div(DivStyle::default())
                .element("button")
                .class("success")
                .button()
                .on_left_click(|cx, _, _| {
                    cx.platform().builder().unwrap().create_window(
                        sntk_core::window::WindowParams::Toplevel(
                            sntk_core::window::Toplevel::default(),
                        ),
                        Box::new(window()),
                    )
                })
                .padding([0., 0., 0., 10.]),
        )
        .row(
            OwnedMap::new(Label::default(), |_| "goodbye my lover!")
                .padding([10.; 4])
                .div(DivStyle::default())
                .element("button")
                .class("warning")
                .class("raised")
                .padding([10., 0., 0., 0.])
                .column(
                    OwnedMap::new(Label::default(), |_| "i will go!")
                        .class("")
                        .padding([10.; 4])
                        .div(DivStyle::default())
                        .element("button")
                        .class("raised")
                        .class("error")
                        .on_left_click(|cx, _, _| cx.platform().close())
                        .padding([10., 0., 0., 10.]),
                ),
        )
        .min_size()
}

fn popup() -> impl Widget<Demo> {
    OwnedMap::new(Label::default(), |_| "Hello Popup!")
        .class("title1")
        .min_size()
        .div(DivStyle::default())
        .element("window")
        .class("frame")
}

fn header() -> impl Widget<Demo> {
    OwnedMap::new(Label::default(), |_| "Style Window")
        .padding([10.; 4])
        .max_size()
        .with_height(sntk::widget::Unit::Absolute(50.))
        .div(DivStyle::default())
        .element("headerbar")
        .row(
            separator()
                .max_size()
                .with_height(sntk::widget::Unit::Absolute(1.)),
        )
}

fn separator() -> impl Widget<Demo> {
    Element::new(Fill::default(), "separator".to_owned())
}

fn window() -> impl Widget<Demo> {
    Window::new(header(), content())
}

fn main() {
    let (mut event_loop, mut client) = init_client(Demo);

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((300, 300))
            .as_dyn(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
