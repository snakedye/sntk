use std::any::Any;

use renderer::scene::rect::{Point, Rect, Size};

use crate::widget::{Alignment, Widget};

#[derive(Clone, Copy)]
pub enum ShellType<'a, T: ?Sized> {
    Popup(&'a dyn PopupHandle<T>),
    Toplevel(&'a dyn ToplevelHandle<T>),
    Subsurface(&'a dyn SubsurfaceHandle<T>),
}

#[derive(Debug, Clone, Default)]
/// The properties of a top-level window in a GUI application.
pub struct Toplevel<'a> {
    /// Unique identifier for the application.
    pub app_id: &'a str,
    /// Title of the top-level window.
    pub title: &'a str,
    /// Minimum size constraints for the window.
    pub min_size: Option<Size<u32>>,
    /// Maximum size constraints for the window.
    pub max_size: Option<Size<u32>>,
}

#[derive(Debug, Clone, Copy, Default)]
/// The properties of a popup in a GUI application.
pub struct Popup {
    /// The offset from the anchor.
    pub offset: Point<i32>,
    /// An optional size indicating the dimensions of the popup.
    pub size: Option<Size<u32>>,
    /// The anchor rectangle relative to the top-left corner.
    pub anchor_rect: Rect<i32>,
    /// An optional value used for grab behavior (e.g., indicating a button press).
    ///
    /// Note: experimental
    pub grab: Option<u32>,
    /// The gravity inside the anchor rectangle.
    pub gravity: Point<Alignment>,
}

#[derive(Debug, Clone, Copy, Default)]
/// The properties of a subsurface in a GUI application.
pub struct Subsurface {
    /// The offset from the top-left anchor.
    pub position: Point<i32>,
    /// The dimensions of the surface.
    pub size: Size<u32>,
}

pub trait ToplevelHandle<T>: PlatformHandle<T> {
    fn maximize(&self);
    /// Minimize the window.
    fn minimize(&self);
    /// Fullscreen the window.
    fn fullscreen(&self);
    /// Display the system menu.
    fn system_menu(&self, serial: u32, point: Point<i32>);
    /// Move the window.
    fn grab(&self, serial: u32);
    /// Set the window title.
    fn set_title(&self, title: String);
}

pub trait PopupHandle<T>: PlatformHandle<T> {}

pub trait SubsurfaceHandle<T>: PlatformHandle<T> {
    fn configure(&self, configure: Subsurface);
    fn transform(&self, source: Rect<i32>, destination: Size<i32>);
    fn sync(&self);
}

/// Platform-specific window handle.
pub trait PlatformHandle<T> {
    /// Close the window.
    fn close(&self);

    /// Hide the content of the window.
    fn hide(&self);
    fn set_cursor(&self, cursor: &str);
    /// Maximize the window.
    /// Create a new window with the specified parameters and widget.
    ///
    /// # Parameters
    ///
    /// - `params`: Window parameters such as size, position, etc.
    /// - `widget`: Boxed trait object representing the main widget of the window.
    fn spawn_window(&self, params: &dyn Any, widget: Box<dyn Widget<T>>);

    fn raw_handle(&self) -> &dyn Any;
}

impl<T> PlatformHandle<T> for ShellType<'_, T> {
    fn close(&self) {
        match self {
            Self::Popup(t) => t.close(),
            Self::Toplevel(t) => t.close(),
            Self::Subsurface(t) => t.close(),
        }
    }
    fn spawn_window(&self, params: &dyn Any, widget: Box<dyn Widget<T>>) {
        match self {
            Self::Popup(t) => t.spawn_window(params, widget),
            Self::Toplevel(t) => t.spawn_window(params, widget),
            Self::Subsurface(t) => t.spawn_window(params, widget),
        }
    }

    fn hide(&self) {
        match self {
            Self::Popup(t) => t.hide(),
            Self::Toplevel(t) => t.hide(),
            Self::Subsurface(t) => t.hide(),
        }
    }

    fn set_cursor(&self, cursor: &str) {
        match self {
            Self::Popup(t) => t.set_cursor(cursor),
            Self::Toplevel(t) => t.set_cursor(cursor),
            Self::Subsurface(t) => t.set_cursor(cursor),
        }
    }

    fn raw_handle(&self) -> &dyn Any {
        match self {
            Self::Popup(t) => t.raw_handle(),
            Self::Toplevel(t) => t.raw_handle(),
            Self::Subsurface(t) => t.raw_handle(),
        }
    }
}
