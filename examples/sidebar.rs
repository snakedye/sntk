use sntk::{
    platform::{init_client, wayland::TopLevel},
    style::DefaultStyleSheet,
    widget::{
        Class, DivStyle, Headerbar, Label, Revealer, RevealerState, Separator, Toggle, Unit::*,
        WidgetBuilder, Window,
    },
};
use sntk_core::{
    style::{Theme, ThemeProvider},
    widget::Widget,
    LensMut, LensRef,
};
use vanilla::{shell::toplevel::TopLevelBuilder, ShellBuilder};

#[derive(Debug)]
struct AppState(RevealerState);

impl<T> ThemeProvider<T> for AppState
where
    DefaultStyleSheet: Theme<T>,
{
    type ThemeType = DefaultStyleSheet;
    fn get_theme(&self) -> Self::ThemeType {
        DefaultStyleSheet::Light
    }
}

struct ToggleLens;

impl LensRef<AppState, bool> for ToggleLens {
    fn with<F: FnOnce(&bool)>(&self, data: &AppState, f: F) {
        f(&(data.0 == RevealerState::Hidden))
    }
}

impl LensMut<AppState, bool> for ToggleLens {
    fn with_mut<F: FnOnce(&mut bool)>(&self, data: &mut AppState, f: F) {
        let mut t = data.0 == RevealerState::Hidden;
        f(&mut t);
        if t {
            data.0 = RevealerState::Hidden
        } else {
            data.0 = RevealerState::Revealed
        }
    }
}

fn content() -> impl Widget<AppState> {
    // revealer().row(toggle().min_size())
}

// fn revealer() -> impl Widget<AppState> {
//     Revealer::horizontal(
//         |state: &AppState| state.0,
//         sidebar()
//     )
//     // .fixed_size()
//     // .align(sntk::widget::Alignment::Start)
//     // .with_width(Percent(30.))
// }

fn toggle() -> impl Widget<AppState> {
    Toggle::new(ToggleLens)
        .fixed_size()
        .with_width(Absolute(60.))
        .with_height(Absolute(30.))
}

fn separator() -> impl Widget<AppState> {
    Class::new(Separator::bar(), "")
}

fn button_list(title: &'static str) -> impl Widget<AppState> {
    Label::new(move |_: &_| title)
        .padding([10.; 4])
        .min_size()
        .max_size()
        .with_height(Absolute(50.))
        .button()
        .class("flat")
}

fn sidebar() -> impl Widget<AppState> {
    Revealer::horizontal(
        |state: &AppState| state.0,
        button_list("terminal_1")
            .row(button_list("terminal_2"))
            .row(button_list("terminal_3"))
            .row(button_list("terminal_4"))
            .padding([10.; 4])
            .min_size()
            .with_width(Percent(199.))
            .align(sntk::widget::Alignment::Start)
            .div(DivStyle::default())
            .class("sidebar")
            // .class("frame")
            .element("left")
            .column(separator()),
    )
    // .column(separator())
    .max_size()
    .align(sntk::widget::Alignment::Start)
}

fn window() -> impl Widget<AppState> {
    Window::new(sidebar().column(toggle().min_size()))
}

fn main() {
    let (mut event_loop, mut client) = init_client(AppState(RevealerState::Hidden));

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((500, 500))
            .title("Sidebar")
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
