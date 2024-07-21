use keyframe::AnimationSequence;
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
    revealer().row(toggle().min_size())
}

fn animation_sequence() -> AnimationSequence<f32> {
    keyframe::keyframes![
        (0.0, 0., keyframe::functions::EaseIn), // <-- EaseInOut used from 0.0 to 1.0
        (1.0, 500., keyframe::functions::EaseIn)  // <-- EaseInOut used from 1.0 to 2.0
    ]
}

fn revealer() -> impl Widget<AppState> {
    // Layer::new(
    Revealer::y_axis(
        |state: &AppState| state.0,
        animation_sequence(),
        Revealer::x_axis(
            |state: &AppState| state.0,
            animation_sequence(),
            Label::new(|state: &AppState| format!("{:?}", state.0))
                .min_size()
                .div(
                    DivStyle::default()
                        .background("#D0D9EB")
                        .border(" #169873")
                        .border_width(2.),
                ),
        ),
    )
    .max_size()
    // .align(sntk::widget::Alignment::Start)
    .with_height(Absolute(100.))
}

fn toggle() -> impl Widget<AppState> {
    Toggle::new(ToggleLens)
        .fixed_size()
        .with_width(Absolute(60.))
        .with_height(Absolute(30.))
}

fn separator() -> impl Widget<AppState> {
    Class::new(Separator::new(), "headerbar")
}

fn header() -> impl Widget<AppState> {
    Headerbar::new(
        Label::new(|_: &_| "Revealer Window")
            .class("bold")
            .padding([10.; 4])
            .fixed_size()
            .with_height(sntk::widget::Unit::Absolute(50.))
            .div(DivStyle::default())
            .class("headerbar")
            .row(separator().max_size().with_height(Absolute(1.))),
    )
}

fn window() -> impl Widget<AppState> {
    Window::new(header().row(content()))
}

fn main() {
    let (mut event_loop, mut client) = init_client(AppState(RevealerState::Hidden));

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((400, 400))
            .title("Revealer")
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
