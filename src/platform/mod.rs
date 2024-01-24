use crate::platform::wayland::WaylandContext;
use sntk_core::widget::Application;
use vanilla::{
    smithay_client_toolkit::reexports::calloop::{channel, EventLoop},
    window::manager::{GenericWindowManager, WindowBuilder, WindowManager},
    Client,
};

pub mod wayland;

type StandardClient<T> = Client<GenericWindowManager<WaylandContext<T>>>;

/// Initializes a Wayland client with the specified data.
///
/// # Arguments
///
/// - `data`: The application data to be used by the Wayland client.
///
/// # Returns
///
/// A tuple containing the initialized Wayland event loop and the Wayland client.
///
/// # Example
///
/// ```rust
/// let (event_loop, client) = init_client(MyApplication::new());
/// ```
pub fn init_client<T>(data: T) -> (EventLoop<'static, StandardClient<T>>, StandardClient<T>)
where
    T: 'static + Application,
    T::StyleSheet: Default,
{
    // Create a channel for communication with the event loop.
    let (adapter, chan) = channel::channel();

    // Create a Wayland event loop and client.
    let (event_loop, client) = Client::new(|display, _| {
        GenericWindowManager::new(WaylandContext::new(&display.shm, adapter, data))
    });

    // Insert the channel as a source in the event loop to handle window-related messages.
    event_loop
        .handle()
        .insert_source(chan, move |event, _, client| {
            if let channel::Event::Msg(builder) = event {
                match builder {
                    wayland::WindowBuilder::TopLevel(builder) => {
                        client.create_window(builder.as_dyn());
                    }
                    wayland::WindowBuilder::Popup(builder) => {
                        client.create_window(builder.as_dyn());
                    }
                    wayland::WindowBuilder::Subsurface(builder) => {
                        client.create_window(builder.as_dyn());
                    }
                };
                // TODO: Insert the window in the Client!
            }
        })
        .expect("Failed to insert channel!");

    (event_loop, client)
}
