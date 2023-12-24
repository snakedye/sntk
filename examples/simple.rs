use renderer::{shader::rectangle, FontCache};
use sntk::{
    platform::{TopLevel, WaylandContext},
    widget::{Div, DivStyle, Label, WidgetBuilder},
};
use sntk_core::widget::{Map, Widget};
use vanilla::{
    smithay_client_toolkit::reexports::calloop::channel,
    window::{manager::GenericWindowManager, toplevel::TopLevelBuilder},
    Client,
};

fn window() -> impl Widget<()> {
    DivStyle::default()
        .background("#ffF65275")
        .border("#ff0080FF")
        .border_width(2.)
        .radii([5.; 4])
        .finish(
            Map::new(Label::default(), |_| "hello world!")
                .column(rectangle::Fill::default().color("#ff66B2FF"))
                .padding([5.; 4]),
        )
}

fn main() {
    let (adapter, chan) = channel::channel(); // The channel should be inserted into the event_loop.
    let (mut event_loop, mut client) = Client::new(|display, _| {
        GenericWindowManager::new(WaylandContext::new(&display.shm, adapter, ()))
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
