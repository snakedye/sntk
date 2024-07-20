use sntk_core::widget::{Alignment, Widget};
use vanilla::{
    shell::{
        popup::PopupBuilder, subsurface::SubsurfaceBuilder, toplevel::TopLevelBuilder, Anchor,
        CallbackQueue, CallbackQueueWeak,
    },
    smithay_client_toolkit::{
        reexports::{calloop::channel::Sender, client::protocol::wl_surface::WlSurface},
        shell::xdg::XdgSurface,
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

fn spawn_toplevel<T>(
    adapter: &WindowAdapter<T>,
    toplevel: &sntk_core::platform::Toplevel,
    widget: Box<dyn Widget<T>>,
) {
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
}

fn spawn_popup<T>(
    adapter: &WindowAdapter<T>,
    toplevel: &vanilla::shell::toplevel::TopLevelHandle,
    popup: &popup::PopupParams,
    widget: Box<dyn Widget<T>>,
) {
    let config = popup.config;
    let anchor_rect = config.anchor_rect;
    let builder = PopupBuilder {
        grab: config.grab,
        callback_queue: popup.callback_queue.clone(),
        offset: Some(config.offset.into()),
        size: config.size.map(|size| size.into()),
        parent: Some(toplevel.xdg_window.xdg_surface().clone()),
        parent_id: vanilla::surface::SurfaceId::new(toplevel.wl_surface()),
        anchor_rect: Some((anchor_rect.x, anchor_rect.y, anchor_rect.w, anchor_rect.h)),
        gravity: align_to_gravity(config.gravity.x, config.gravity.y).into(),
        inner: Popup::new_inner(widget),
    };

    adapter
        .send(WindowBuilder::Popup(builder))
        .expect("Failed to create popup!");
}

fn spawn_subsurface<T>(
    adapter: &WindowAdapter<T>,
    subsurface: &subsurface::SubsurfaceParams,
    wl_surface: &WlSurface,
    widget: Box<dyn Widget<T>>,
) {
    let builder = SubsurfaceBuilder {
        parent: wl_surface.clone(),
        z_order: subsurface.zorder.clone(),
        callback_queue: subsurface.callback_queue.clone(),
        inner: Subsurface::new_inner(widget),
    };
    adapter
        .send(WindowBuilder::Subsurface(builder))
        .expect("Failed to create subsurface!");
}
