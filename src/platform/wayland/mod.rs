use sntk_core::widget::{Alignment, Widget};
use vanilla::{
    shell::{popup::PopupBuilder, subsurface::SubsurfaceBuilder},
    shell::{toplevel::TopLevelBuilder, Anchor},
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
    popup: &sntk_core::platform::Popup,
    widget: Box<dyn Widget<T>>,
) {
    let mut builder = PopupBuilder::new(Popup::new_inner(widget));
    builder.parent_id = vanilla::surface::SurfaceId::new(toplevel.wl_surface());
    builder.size = popup.size.map(|size| size.into());
    builder.offset = (popup.offset.x, popup.offset.y);
    builder.parent = Some(toplevel.xdg_window.xdg_surface().clone());
    builder.grab = popup.grab;
    builder.gravity = align_to_gravity(popup.anchor.x, popup.anchor.y).into();
    // builder.parent_size = Some(size.into());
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
        callback: subsurface.callback_queue.clone(),
        inner: Subsurface::new_inner(widget),
    };
    adapter
        .send(WindowBuilder::Subsurface(builder))
        .expect("Failed to create subsurface!");
}
