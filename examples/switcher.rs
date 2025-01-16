// Completely broken example, needs to be fixed

use sntk::{
    platform::{init_client, wayland::TopLevel},
    widget::{DivStyle, Label, Switcher, WidgetBuilder},
};
use sntk_core::{widget::Widget, LensRef};
use vanilla::{shell::toplevel::TopLevelBuilder, ShellBuilder};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum View {
    #[default]
    Main,
    Second,
    Third,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct ViewManager(View);

impl LensRef<ViewManager, bool> for View {
    fn with<F: FnOnce(&bool)>(&self, data: &ViewManager, f: F) {
        f(&data.0.eq(self))
    }
}

fn window() -> impl Widget<ViewManager> {
    DivStyle::default()
        .background("#ffF65275")
        .border("#ff0080FF")
        .border_width(2.)
        .finish(
            Switcher::new(View::Main, main_view())
                .stack(Switcher::new(View::Second, second_view()))
                .stack(Switcher::new(View::Third, third_view()))
                .min_size()
                .row(
                    button(View::Main)
                        .column(button(View::Second))
                        .column(button(View::Third)),
                ),
        )
}

fn main_view() -> impl Widget<ViewManager> {
    Label::fixed("View A")
        .padding([5.; 4])
        .min_size()
        .div(DivStyle::default().background("#E6F8F3"))
}

fn second_view() -> impl Widget<ViewManager> {
    Label::fixed("View B")
        .padding([5.; 4])
        .min_size()
        .div(DivStyle::default().background("#EAABB5"))
}

fn third_view() -> impl Widget<ViewManager> {
    Label::fixed("View C")
        .padding([5.; 4])
        .min_size()
        .div(DivStyle::default().background("#E0D89A"))
}

fn button(view: View) -> impl Widget<ViewManager> {
    Label::new(move |_: &_| format!("{:?}", view))
        .padding([5.; 4])
        .min_size()
        .div(DivStyle::default().background((0, 0, 0, 0.1)))
        .on_left_click(move |man: &mut ViewManager, _| {
            man.0 = view;
        })
}

fn main() {
    let (mut event_loop, mut client) = init_client(ViewManager::default());

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((100, 100))
            .title("Switcher")
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
