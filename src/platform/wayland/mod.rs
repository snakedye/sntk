use sntk_core::{widget::Alignment, window::WindowHandle};
use vanilla::{
    smithay_client_toolkit::reexports::{
        calloop::channel::Sender, protocols::xdg::shell::client::xdg_surface::XdgSurface,
    },
    window::{popup::PopupBuilder, toplevel::TopLevelBuilder, Anchor},
};

mod context;
mod popup;
mod toplevel;

pub use context::WaylandContext;
pub use popup::Popup;
pub use toplevel::TopLevel;

/// Type alias representing a channel for sending window builders.
type WindowAdapter<T> = Sender<WindowBuilder<T>>;

/// The different types of [`vanilla::window::Window`] that can added to the [`vanilla::Client`].
pub enum WindowBuilder<T> {
    /// Top-level window builder.
    TopLevel(TopLevelBuilder<TopLevel<T>>),
    /// Popup builder.
    Popup(PopupBuilder<Popup<T>>),
}

/// A [`sntk_core::window::WindowHandle`] for Wayland.
struct WaylandWindowHandle<'a, T> {
    adapter: &'a WindowAdapter<T>,
    window: &'a vanilla::window::WindowHandle,
    surface: Option<&'a XdgSurface>,
}

impl<'a, T> WaylandWindowHandle<'a, T> {
    pub fn new(window: &'a vanilla::window::WindowHandle, adapter: &'a WindowAdapter<T>) -> Self {
        Self {
            window,
            adapter,
            surface: None,
        }
    }
    pub fn surface(mut self, surface: &'a XdgSurface) -> Self {
        self.surface = Some(surface);
        self
    }
}

fn align_to_anchor(x: Alignment, y: Alignment) -> Anchor {
    match y {
        Alignment::Start => match x {
            Alignment::Start => Anchor::TopLeft,
            Alignment::Center => Anchor::Top,
            Alignment::End => Anchor::TopRight,
        },
        Alignment::Center => match x {
            Alignment::Start => Anchor::Left,
            Alignment::Center => Anchor::None,
            Alignment::End => Anchor::Right,
        },
        Alignment::End => match x {
            Alignment::Start => Anchor::BottomLeft,
            Alignment::Center => Anchor::Bottom,
            Alignment::End => Anchor::BottomRight,
        },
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
                builder.title = toplevel.title;
                builder.max_size = toplevel.max_size.map(|size| (size.w, size.h));
                builder.min_size = toplevel.min_size.map(|size| (size.w, size.h));
                self.adapter
                    .send(WindowBuilder::TopLevel(builder))
                    .expect("Failed to create toplevel!");
            }
            sntk_core::window::WindowParams::Popup(popup) => {
                let mut builder = PopupBuilder::new(Popup::new_inner(widget));
                builder.parent_id = self.window.surface();
                builder.size = popup.size.map(|size| size.into());
                builder.offset = (popup.offset.x, popup.offset.y);
                builder.parent = self.surface.cloned();
                let anchor = align_to_anchor(popup.anchor.x, popup.anchor.y);
                self.adapter
                    .send(WindowBuilder::Popup(builder.anchor(anchor)))
                    .expect("Failed to create popup!");
            }
            _ => {}
        }
    }
}
