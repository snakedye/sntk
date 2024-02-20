use sntk::{
    platform::{init_client, wayland::TopLevel},
    style::DefaultStyleSheet,
    widget::{DivStyle, Element, Label, Progress, Radio, Unit::Absolute, WidgetBuilder},
};
use sntk_core::{
    style::{Theme, ThemeProvider},
    widget::{Application, Widget},
    LensMut, LensRef,
};
use vanilla::{shell::toplevel::TopLevelBuilder, ShellBuilder};

pub struct Count(i32);

impl Application for Count {
    type Message = ();
    type Theme = DefaultStyleSheet;
}

impl<T> ThemeProvider<T> for Count
where
    DefaultStyleSheet: Theme<T>,
{
    type ThemeType = DefaultStyleSheet;
    fn get_theme(&self) -> Self::ThemeType {
        DefaultStyleSheet::Light
    }
}

pub struct RadioCountLens(i32);

impl LensRef<Count, bool> for RadioCountLens {
    fn with<F: FnOnce(&bool)>(&self, data: &Count, f: F) {
        f(&(data.0 == self.0))
    }
}

impl LensMut<Count, bool> for RadioCountLens {
    fn with_mut<F: FnOnce(&mut bool)>(&self, data: &mut Count, f: F) {
        let mut this = data.0 == self.0;
        f(&mut this);
        if this {
            data.0 = self.0;
        } else {
            data.0 = 0;
        }
    }
}

fn button() -> impl Widget<Count> {
    Label::new(|_: &_| "Click Me!")
        .padding([10.; 4])
        .button()
        .class("pill")
        .on_left_click(|_, _, c: &mut Count| {
            c.0 += 1;
        })
        .on_right_click(|_, _, c: &mut Count| {
            c.0 -= 1;
        })
        .min_size()
}

fn radio(value: i32) -> impl Widget<Count> {
    Radio::new(RadioCountLens(value))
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
        .min_size()
}

fn window() -> impl Widget<Count> {
    Element::new(
        DivStyle::default().finish(
            Label::new(|c: &Count| c.0.to_string())
                .padding([10.; 4])
                .min_size()
                .row(
                    Progress::new(|c: &Count| (c.0 as f32).abs() / 20.)
                        .class("")
                        .max_size()
                        .with_height(Absolute(10.))
                        .padding([10.; 4]),
                )
                .row(radio_list())
                .row(button()),
        ),
        "window",
    )
    .unwrap()
    .class("frame")
}

fn main() {
    let (mut event_loop, mut client) = init_client(Count(0));

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((100, 100))
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
