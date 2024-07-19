use scene::rect::{Size, Vec2D};
use sntk::{
    platform::{init_client, wayland::TopLevel},
    style::DefaultStyleSheet,
    widget::{Class, DivStyle, Headerbar, Label, Separator, Unit::Absolute, WidgetBuilder, Window},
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
    Label::new(|_: &_| "Launch popup!")
        .class("")
        .padding([10.; 4])
        .button()
        .class("flat")
        .class("pill")
        .on_left_click(|_, cx, serial| {
            let mut builder = sntk_core::platform::Popup::default();
            builder.grab = Some(serial);
            builder.size = Some(Size::new(200, 200));
            builder.anchor = Vec2D::new(
                sntk_core::widget::Alignment::Center,
                sntk_core::widget::Alignment::Center,
            );
            cx.platform().spawn_window(&builder, Box::new(popup()))
        })
        .column(
            Label::new(|_: &_| "Clone window!")
                .class("")
                .padding([10.; 4])
                .button()
                .class("success")
                .on_left_click(|_, cx, _| {
                    cx.platform().spawn_window(
                        &sntk_core::platform::Toplevel::default(),
                        Box::new(window()),
                    )
                })
                .padding([0., 0., 0., 10.]),
        )
        .min_size()
        .max_size()
        .with_height(Absolute(100.))
        .row(
            column_items()
                .min_size()
                .max_size()
                .with_height(Absolute(100.)),
        )
        .row(row_items().column(row_items()))
        .row(
            Label::new(|_: &_| "Close")
                .class("")
                .padding([20.; 4])
                .button()
                // .class("raised")
                .class("destructive-action")
                .on_left_click(|_, cx, _| cx.platform().close())
                .min_size(),
        )
        .min_size()
}

fn popup() -> impl Widget<Demo> {
    Label::new(|_: &_| "Hello Popup!")
        .class("bold")
        .min_size()
        .div(DivStyle::default())
        .class("popover")
        .class("frame")
}

fn separator() -> impl Widget<Demo> {
    Class::new(Separator::new(), "headerbar")
}

fn list_item(text: &'static str) -> impl Widget<Demo> {
    Label::new(move |_: &_| text)
        .class("")
        .min_size()
        .button()
        .class("list")
}

fn column_items() -> impl Widget<Demo> {
    list_item("1st Item")
        .column(list_item("2nd Item"))
        .column(list_item("3rd Item"))
        .column(list_item("4th Item"))
        .padding([10.; 4])
}

fn row_items() -> impl Widget<Demo> {
    list_item("1st Item")
        .row(list_item("2nd Item"))
        .row(list_item("3rd Item"))
        .row(list_item("4th Item"))
        .padding([10.; 4])
}

fn header() -> impl Widget<Demo> {
    Headerbar::new(
        Label::new(|_: &_| "Style Window")
            .class("bold")
            .padding([10.; 4])
            .fixed_size()
            .with_height(sntk::widget::Unit::Absolute(50.))
            .div(DivStyle::default())
            .class("headerbar")
            .row(separator().max_size().with_height(Absolute(1.))),
    )
}

fn window() -> impl Widget<Demo> {
    Window::new(header().row(content()))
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
