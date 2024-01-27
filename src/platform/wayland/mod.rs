use scene::rect::Size;
use sntk_core::{
    widget::Alignment,
    window::{WindowBuilder as WindowBuilderTrait, WindowHandle},
};
use vanilla::{
    smithay_client_toolkit::reexports::{
        calloop::channel::Sender, client::protocol::wl_surface::WlSurface,
        protocols::xdg::shell::client::xdg_surface::XdgSurface,
    },
    window::{
        popup::PopupBuilder, subsurface::SubsurfaceBuilder, toplevel::TopLevelBuilder, Anchor,
    },
};

mod context;
mod popup;
mod subsurface;
mod toplevel;

pub use context::WaylandContext;
pub use popup::Popup;
pub use subsurface::Subsurface;
pub use toplevel::TopLevel;

/// Type alias representing a channel for sending window builders.
type WindowAdapter<T> = Sender<WindowBuilder<T>>;

/// The different types of [`vanilla::window::Window`] that can added to the [`vanilla::Client`].
pub enum WindowBuilder<T> {
    /// Top-level window builder.
    TopLevel(TopLevelBuilder<TopLevel<T>>),
    /// Popup builder.
    Popup(PopupBuilder<Popup<T>>),
    /// Subsurface builder.
    Subsurface(SubsurfaceBuilder<Subsurface<T>>),
}

/// A [`sntk_core::window::WindowHandle`] for Wayland.
struct WaylandWindowHandle<'a, T> {
    pub(crate) adapter: &'a WindowAdapter<T>,
    pub(crate) handle: &'a vanilla::window::WindowHandle,
    pub(crate) xdg_surface: Option<&'a XdgSurface>,
    pub(crate) wl_surface: &'a WlSurface,
    pub(crate) size: Size<u32>,
}

fn align_to_gravity(x: Alignment, y: Alignment) -> Anchor {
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

impl<'a, T> WindowHandle for WaylandWindowHandle<'a, T> {
    fn close(&self) {
        self.handle.close();
    }
    fn fullscreen(&self) {
        self.handle.fullscreen();
    }
    fn maximize(&self) {
        self.handle.maximize()
    }
    fn minimize(&self) {
        self.handle.minimize()
    }
    fn set_title(&self, title: String) {
        self.handle.set_title(title)
    }
    fn grab(&self, serial: u32) {
        self.handle._move(serial)
    }
    fn system_menu(&self, serial: u32, point: scene::rect::Point) {
        self.handle
            .system_menu(serial, (point.x as i32, point.y as i32))
    }
}

impl<'a, T> WindowBuilderTrait<T> for WaylandWindowHandle<'a, T> {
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
                builder.parent_id = self.handle.surface();
                builder.size = popup.size.map(|size| size.into());
                builder.offset = (popup.offset.x, popup.offset.y);
                builder.parent = self.xdg_surface.cloned();
                builder.grab = popup.grab;
                builder.gravity = align_to_gravity(popup.anchor.x, popup.anchor.y).into();
                builder.parent_size = Some(self.size.into());
                self.adapter
                    .send(WindowBuilder::Popup(builder))
                    .expect("Failed to create popup!");
            }
            sntk_core::window::WindowParams::Subsurface(subsurface_state) => {
                let builder = SubsurfaceBuilder {
                    parent: self.wl_surface.clone(),
                    inner: Subsurface::new_inner(widget, subsurface_state),
                };
                self.adapter
                    .send(WindowBuilder::Subsurface(builder))
                    .expect("Failed to create subsurface!");
            }
        }
    }
    fn handle(&self) -> &dyn WindowHandle {
        self
    }
}
