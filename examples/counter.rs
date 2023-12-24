use sntk::{
    platform::{TopLevel, WaylandContext},
    widget::{DivStyle, Label, WidgetBuilder},
};
use sntk_core::{
    style::DefaultStyleSheet,
    widget::{Application, Map, Widget},
};
use vanilla::{
    smithay_client_toolkit::reexports::calloop::channel,
    window::{manager::GenericWindowManager, toplevel::TopLevelBuilder},
    Client,
};

pub struct Count(i32);

bitflags::bitflags! {
    #[derive(Debug, PartialEq, Clone, Copy)]
    pub struct CountFlags: u32 {
        const UPDATE = 1;
    }
}

impl Application for Count {
    type Flags = CountFlags;
    type StyleSheet = DefaultStyleSheet;
}

fn button() -> impl Widget<Count> {
    DivStyle::default()
        .background((0, 0, 0, 0.8))
        .finish(
            Map::new(Label::default(), |_: &mut Count| "Click Me!")
                .on_left_click(|c: &mut Count| {
                    c.0 += 1;
                })
                .on_right_click(|c: &mut Count| {
                    c.0 -= 1;
                }),
        )
        .padding([10.; 4])
}

fn window() -> impl Widget<Count> {
    DivStyle::default()
        .background("#fffafafa")
        .border((0, 0, 0, 0.4))
        .border_width(2.)
        .radii([5.; 4])
        .finish(
            Map::new(Label::default(), |c: &mut Count| c.0.to_string())
                .padding([10.; 4])
                .flags(CountFlags::UPDATE)
                .row(button()),
        )
}

fn main() {
    let (adapter, chan) = channel::channel(); // The channel should be inserted into the event_loop.
    let (mut event_loop, mut client) = Client::new(|display, _| {
        GenericWindowManager::new(WaylandContext::new(&display.shm, adapter, Count(0)))
    });

    event_loop
        .handle()
        .insert_source(chan, |_, _, _| {
            panic!("We shouldn't receive any event from this channel!")
        })
        .unwrap();

    let widget = window();

    client.create_window(TopLevelBuilder::new(TopLevel::new(widget)).min_size((100, 100)));

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
