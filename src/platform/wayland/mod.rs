use scene::rect::Size;
use sntk_core::{
    platform::PlatformHandle,
    widget::{Alignment, Widget},
};
use vanilla::{
    shell::{
        popup::PopupBuilder,
        subsurface::{SubsurfaceBuilder, ZOrder},
    },
    shell::{toplevel::TopLevelBuilder, Anchor},
    smithay_client_toolkit::reexports::{
        calloop::channel::Sender, client::protocol::wl_surface::WlSurface,
        protocols::xdg::shell::client::xdg_surface::XdgSurface,
    },
};

mod context;
pub(crate) mod popup;
pub(crate) mod subsurface;
pub(crate) mod toplevel;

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

fn spawn_window<T>(
    adapter: &WindowAdapter<T>,
    wl_surface: &WlSurface,
    xdg_surface: Option<&XdgSurface>,
    size: Size<u32>,
    params: &dyn std::any::Any,
    widget: Box<dyn Widget<T>>,
) {
    if let Some(toplevel) = params.downcast_ref::<sntk_core::platform::Toplevel>() {
        let builder = TopLevelBuilder {
            app_id: toplevel.app_id.to_owned(),
            title: toplevel.title.to_owned(),
            min_size: toplevel.min_size.map(|m| m.into()),
            max_size: toplevel.max_size.map(|m| m.into()),
            inner: TopLevel::new_inner(widget),
        };
        adapter
            .send(WindowBuilder::TopLevel(builder))
            .expect("Failed to create toplevel!");
    } else if let Some(popup) = params.downcast_ref::<sntk_core::platform::Popup>() {
        let mut builder = PopupBuilder::new(Popup::new_inner(widget));
        builder.parent_id = vanilla::surface::SurfaceId::new(wl_surface);
        builder.size = popup.size.map(|size| size.into());
        builder.offset = (popup.offset.x, popup.offset.y);
        builder.parent = xdg_surface.cloned();
        builder.grab = popup.grab;
        builder.gravity = align_to_gravity(popup.anchor.x, popup.anchor.y).into();
        builder.parent_size = Some(size.into());
        adapter
            .send(WindowBuilder::Popup(builder))
            .expect("Failed to create popup!");
    } else if let Some(params) = params.downcast_ref::<subsurface::SubsurfaceParams>() {
        let builder = SubsurfaceBuilder {
            parent: wl_surface.clone(),
            z_order: params.zorder.clone(),
            callback: params.callback_queue.clone(),
            inner: Subsurface::new_inner(widget, params.callback_queue.clone()),
        };
        adapter
            .send(WindowBuilder::Subsurface(builder))
            .expect("Failed to create subsurface!");
    }
}
