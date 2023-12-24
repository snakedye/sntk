use crate::platform::wayland::WaylandContext;
use sntk_core::widget::Application;
use vanilla::{
    smithay_client_toolkit::reexports::calloop::{channel, EventLoop},
    window::manager::{GenericWindowManager, WindowBuilder},
    Client,
};

pub mod wayland;

pub type StandardClient<T> = Client<GenericWindowManager<WaylandContext<T>>>;

pub fn init_client<T>(data: T) -> (EventLoop<'static, StandardClient<T>>, StandardClient<T>)
where
    T: 'static + Application,
    T::StyleSheet: Default,
{
    let (adapter, chan) = channel::channel(); // The channel should be inserted into the event_loop.

    let (event_loop, client) = Client::new(|display, _| {
        GenericWindowManager::new(WaylandContext::new(&display.shm, adapter, data))
    });

    event_loop
        .handle()
        .insert_source(chan, move |event, _, client| {
            if let channel::Event::Msg(builder) = event {
                match builder {
                    wayland::WindowBuilder::TopLevel(toplevel) => {
                        client.create_window(toplevel.as_dyn());
                    } //_ => {}
                };
                todo!("insert the window in the Client!")
            }
        })
        .expect("Failed to insert channel!");

    (event_loop, client)
}
