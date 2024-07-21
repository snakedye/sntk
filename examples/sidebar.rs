use keyframe::AnimationSequence;
use sntk::{
    platform::{init_client, wayland::TopLevel},
    style::DefaultStyleSheet,
    widget::{
        Class, DivStyle, Headerbar, Label, Revealer, RevealerState, Scroll, Separator, Toggle,
        Unit::*, WidgetBuilder, Window,
    },
};
use sntk_core::{
    style::{Theme, ThemeProvider},
    widget::{Alignment, Widget},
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

fn toggle() -> impl Widget<AppState> {
    Toggle::new(ToggleLens)
        .fixed_size()
        .with_width(Absolute(60.))
        .with_height(Absolute(30.))
}

fn separator() -> impl Widget<AppState> {
    Class::new(Separator::new(), "sidebar")
}

fn button_list(title: &'static str) -> impl Widget<AppState> {
    Label::new(move |_: &_| title)
        .class("normal")
        .padding([10.; 4])
        .min_size()
        .x_align(Alignment::Start)
        .max_size()
        .with_height(Absolute(50.))
        .button()
        .class("flat")
}

fn sidebar() -> impl Widget<AppState> {
    Revealer::x_axis(
        |state: &AppState| state.0,
        keyframe::keyframes![
            (0.0, 0., keyframe::functions::EaseIn), // <-- EaseInOut used from 0.0 to 1.0
            (1.0, 500., keyframe::functions::EaseIn)  // <-- EaseInOut used from 1.0 to 2.0
        ],
        Scroll::new(
            button_list("terminal_1")
                .row(button_list("terminal_2"))
                .row(button_list("terminal_3"))
                .row(button_list("terminal_4"))
                .padding([10.; 4])
                .min_size()
                .y_align(Alignment::Start),
        )
        .min_size()
        .y_align(Alignment::Start)
        .div(DivStyle::default())
        .class("sidebar")
        // .class("frame")
        .element("left")
        .rev_column(separator().fixed_size().with_width(Absolute(1.))),
    )
    .max_size()
    .with_width(Absolute(250.))
}

fn content() -> impl Widget<AppState> {
    Headerbar::new(
        Label::new(|_: &_| "Sidebar")
            .class("bold")
            .fixed_size()
            .with_height(Absolute(50.)),
    )
    .row(separator().fixed_size().with_height(Absolute(1.)))
    .row(toggle().min_size())
    .row(
        Label::new(|_: &_| "Toggle Sidebar")
            .class("normal")
            .padding([10.; 4])
            .button()
            .selected(|state: &AppState| state.0 == RevealerState::Revealed)
            .on_left_click(|data, _| data.0 = !data.0)
            .min_size(),
    )
}

fn window() -> impl Widget<AppState> {
    Window::new(sidebar().column(content()))
}

fn main() {
    let (mut event_loop, mut client) = init_client(AppState(RevealerState::Revealed));

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((300, 300))
            .title("Sidebar")
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
