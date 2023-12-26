use sntk_core::window::WindowHandle;
use vanilla::{
    smithay_client_toolkit::reexports::calloop::channel::Sender, window::toplevel::TopLevelBuilder,
};

mod context;
mod toplevel;

pub use context::WaylandContext;
pub use toplevel::TopLevel;

/// Type alias representing a channel for sending window builders.
type WindowAdapter<T> = Sender<WindowBuilder<T>>;

/// The different types of [`vanilla::window::Window`] that can added to the [`vanilla::Client`].
pub enum WindowBuilder<T> {
    /// Top-level window builder.
    TopLevel(TopLevelBuilder<TopLevel<T>>),
}

/// A [`sntk_core::window::WindowHandle`] for Wayland.
struct WaylandWindowHandle<'a, T> {
    adapter: &'a WindowAdapter<T>,
    window: &'a vanilla::window::WindowHandle,
}

impl<'a, T> WaylandWindowHandle<'a, T> {
    pub fn new(window: &'a vanilla::window::WindowHandle, adapter: &'a WindowAdapter<T>) -> Self {
        Self { window, adapter }
    }
}

impl<'a, T> WindowHandle<T> for WaylandWindowHandle<'a, T> {
    fn close(&self) {
        self.window.close();
    }
    fn fullscreen(&self) {
        self.window.fullscreen();
    }
    fn maximize(&self) {
        self.window.maximize()
    }
    fn minimize(&self) {
        self.window.minimize()
    }
    fn set_title(&self, title: String) {
        self.window.set_title(title)
    }
    fn grab(&self, serial: u32) {
        self.window._move(serial)
    }
    fn system_menu(&self, serial: u32, point: scene::rect::Point) {
        self.window
            .system_menu(serial, (point.x as i32, point.y as i32))
    }
    fn create_window(
        &self,
        params: sntk_core::window::WindowParams,
        widget: Box<dyn sntk_core::widget::Widget<T>>,
    ) {
        match params {
            sntk_core::window::WindowParams::Toplevel(toplevel) => {
                let mut builder =
                    TopLevelBuilder::new(TopLevel::new_inner(widget)).app_id(&toplevel.app_id);
                builder.max_size = toplevel.max_size.map(|size| (size.w, size.h));
                builder.min_size = toplevel.min_size.map(|size| (size.w, size.h));
                self.adapter
                    .send(WindowBuilder::TopLevel(builder))
                    .expect("Failed to create toplevel!");
            }
            _ => {}
        }
    }
}
