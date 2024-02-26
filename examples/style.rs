use renderer::shader::rectangle::Fill;
use scene::rect::{Size, Vec2D};
use sntk::{
    platform::{init_client, wayland::TopLevel},
    style::DefaultStyleSheet,
    widget::{Class, DivStyle, Element, Label, List, Separator, WidgetBuilder, Window},
};
use sntk_core::{
    style::{Theme, ThemeProvider},
    widget::Widget,
};
use vanilla::{shell::toplevel::TopLevelBuilder, ShellBuilder};

struct Demo;

impl<T> ThemeProvider<T> for Demo
where
    DefaultStyleSheet: Theme<T>,
{
    type ThemeType = DefaultStyleSheet;
    fn get_theme(&self) -> Self::ThemeType {
        DefaultStyleSheet::Light
    }
}

fn content() -> impl Widget<Demo> {
    Label::new(|_: &_| "hello my world!")
        .padding([10.; 4])
        .button()
        .class("flat")
        .class("pill")
        .on_left_click(|cx, serial, _| {
            let mut builder = sntk_core::platform::Popup::default();
            // builder.grab = Some(serial);
            builder.size = Some(Size::new(200, 200));
            builder.anchor = Vec2D::new(
                sntk_core::widget::Alignment::Center,
                sntk_core::widget::Alignment::Center,
            );
            cx.platform().spawn_window(&builder, Box::new(popup()))
        })
        .column(
            Label::new(|_: &_| "hello my friend!")
                .class("")
                .padding([10.; 4])
                .button()
                .class("success")
                .on_left_click(|cx, _, _| {
                    cx.platform().spawn_window(
                        &sntk_core::platform::Toplevel::default(),
                        Box::new(window()),
                    )
                })
                .padding([0., 0., 0., 10.]),
        )
        .row(
            column_items().row(
                Label::new(|_: &_| "i will go!")
                    .class("")
                    .padding([10.; 4])
                    .button()
                    .class("raised")
                    .class("error")
                    .on_left_click(|cx, _, _| cx.platform().close())
                    .padding([10., 0., 0., 10.]),
            ),
        )
        .min_size()
}

fn popup() -> impl Widget<Demo> {
    Element::new(
        Label::new(|_: &_| "Hello Popup!")
            .class("title1")
            .min_size()
            .div(DivStyle::default()),
        "popover",
    )
    .unwrap()
    .class("frame")
}

fn separator() -> impl Widget<Demo> {
    Class::new(Separator::line(), "")
}

fn list_item(text: &'static str) -> impl Widget<Demo> {
    Label::new(move |_: &_| text)
        .padding([10.; 4])
        .button()
        .class("list")
}

fn column_items() -> impl Widget<Demo> {
    List::new(
        list_item("1st Item")
            .column(list_item("2nd Item"))
            .column(list_item("3rd Item")),
    )
    .padding([10.; 4])
}

fn header() -> impl Widget<Demo> {
    Element::new(
        Label::new(|_: &_| "Style Window")
            .padding([10.; 4])
            .max_size()
            .with_height(sntk::widget::Unit::Absolute(50.))
            .div(DivStyle::default()),
        "headerbar",
    )
    .unwrap()
    .row(
        separator()
            .max_size()
            .with_height(sntk::widget::Unit::Absolute(1.)),
    )
}

fn window() -> impl Widget<Demo> {
    Window::new(header(), content())
}

fn main() {
    let (mut event_loop, mut client) = init_client(Demo);

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((300, 300))
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
