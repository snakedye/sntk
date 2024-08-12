use sntk::{
    platform::{init_client, wayland::TopLevel},
    style::DefaultStyleSheet,
    widget::{
        Class, DivStyle, Headerbar, Label, RowTable, Separator, Unit::Absolute, WidgetBuilder,
        Window,
    },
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
        DefaultStyleSheet::Dark
    }
}

fn content() -> impl Widget<Demo> {
    Label::fixed("Launch popup!")
        .class("")
        .min_size()
        .button()
        .class("flat")
        .class("pill")
        .popup_on_click(
            sntk_core::MouseButton::Left,
            scene::rect::Size::new(150, 50),
            |_| popup(),
        )
        .column(
            Label::fixed("Clone window!")
                .class("")
                .min_size()
                .button()
                .class("success")
                .on_left_click(|_, cx| {
                    cx.platform().spawn_window(
                        &sntk_core::platform::Toplevel {
                            app_id: "sntk.org.Window",
                            title: "Style Window",
                            min_size: None,
                            max_size: None,
                        },
                        Box::new(window()),
                    )
                })
                .padding([0., 0., 0., 10.]),
        )
        .padding([20.; 4])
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
            Label::fixed("Close")
                .class("")
                .min_size()
                .button()
                // .class("raised")
                .class("destructive-action")
                .on_left_click(|_, cx| cx.platform().close())
                .padding([20.; 4]),
        )
        .min_size()
}

fn popup() -> impl Widget<Demo> {
    Label::fixed("Hello Popup!")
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

fn headerbar() -> impl Widget<Demo> {
    Headerbar::new(
        Label::fixed("Style Window")
            .class("bold")
            .padding([10.; 4])
            .min_size()
            .div(DivStyle::default())
            .class("headerbar"),
    )
    .fixed_size()
    .with_height(sntk::widget::Unit::Absolute(50.))
    .row(separator().max_size().with_height(Absolute(1.)))
}

fn window() -> impl Widget<Demo> {
    Window::new(headerbar().row(content()))
}

fn main() {
    let (mut event_loop, mut client) = init_client(Demo);

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((200, 200))
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
