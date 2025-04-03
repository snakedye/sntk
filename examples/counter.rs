use sntk::{
    platform::{init_client, wayland::TopLevel},
    style::DefaultStyleSheet,
    widget::{DivStyle, Label, Radio, Slider, Toggle, Unit::Absolute, WidgetBuilder},
};
use sntk_core::{
    style::{Theme, ThemeProvider},
    widget::Widget,
    LensMut, LensRef,
};
use vanilla::{shell::toplevel::TopLevelBuilder, ShellBuilder};

pub struct Count(f32);

impl<T> ThemeProvider<T> for Count
where
    DefaultStyleSheet: Theme<T>,
{
    type ThemeType = DefaultStyleSheet;
    fn get_theme(&self) -> Self::ThemeType {
        DefaultStyleSheet::Light
    }
}

pub struct RadioCountLens(f32);

pub struct SliderCountLens;

impl LensRef<Count, bool> for RadioCountLens {
    fn with<F: FnOnce(&bool)>(&self, data: &Count, f: F) {
        f(&(data.0.round() == self.0.round()))
    }
}

impl LensMut<Count, bool> for RadioCountLens {
    fn with_mut<F: FnOnce(&mut bool)>(&self, data: &mut Count, f: F) {
        let mut this = data.0 == self.0;
        f(&mut this);
        data.0 = if this { self.0 } else { 0. };
    }
}

impl LensRef<Count, f32> for SliderCountLens {
    fn with<F: FnOnce(&f32)>(&self, data: &Count, f: F) {
        f(&(data.0 as f32 / 10.))
    }
}

impl LensMut<Count, f32> for SliderCountLens {
    fn with_mut<F: FnOnce(&mut f32)>(&self, data: &mut Count, f: F) {
        let mut float = data.0 / 10.;
        f(&mut float);
        data.0 = float * 10.;
    }
}

fn button() -> impl Widget<Count> {
    Label::fixed("Click Me!")
        .class("bold")
        .padding([10.; 4])
        .button()
        .class("pill")
        .on_left_click(|c: &mut Count, _| c.0 += 1.)
        .on_right_click(|c: &mut Count, _| c.0 -= 1.)
        .min_size()
}

fn toggle() -> impl Widget<Count> {
    Toggle::new(RadioCountLens(10.)).class("destructive")
}

fn radio(value: i32) -> impl Widget<Count> {
    Radio::new(RadioCountLens(value as f32))
        .fixed_size()
        .with_width(Absolute(20.))
        .with_height(Absolute(20.))
        .padding([10.; 4])
}

fn radio_list() -> impl Widget<Count> {
    radio(0)
        .column(radio(2))
        .column(radio(4))
        .column(radio(6))
        .column(radio(8))
        .min_size()
}

fn window() -> impl Widget<Count> {
    DivStyle::default()
        .finish(
            Label::new(|c: &Count| format!("{}", c.0 as i32))
                .class("bold")
                .padding([10.; 4])
                .min_size()
                .row(
                    Slider::new(SliderCountLens)
                        .class("")
                        .max_size()
                        .with_height(Absolute(25.))
                        .padding([10.; 4]),
                )
                .row(radio_list())
                .row(
                    toggle()
                        .fixed_size()
                        .with_width(Absolute(60.))
                        .with_height(Absolute(30.))
                        .min_size(),
                )
                .row(button()),
        )
        .class("window")
        .class("frame")
}

fn main() {
    let (mut event_loop, mut client) = init_client(Count(0.));

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((400, 400))
            .title("Counter")
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
