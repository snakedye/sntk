use std::{cell::RefCell, rc::Rc};

use renderer::scene::rect::{Point, Size};

use crate::widget::{Alignment, Widget};

#[derive(Debug, Clone)]
/// Parameters for creating a new window.
pub enum WindowParams {
    Toplevel(Toplevel),
    Popup(Popup),
    Subsurface(Rc<RefCell<Subsurface>>),
}

#[derive(Debug, Clone, Default)]
/// The properties of a top-level window in a GUI application.
pub struct Toplevel {
    /// Unique identifier for the application.
    pub app_id: String,
    /// Title of the top-level window.
    pub title: String,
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
    /// An optional value used for grab behavior (e.g., indicating a button press).
    ///
    /// Note: experimental
    pub grab: Option<u32>,
    /// The anchor alignment.
    pub anchor: Point<Alignment>,
}

#[derive(Debug, Clone, Copy, Default)]
/// The properties of a subsurface in a GUI application.
pub struct Subsurface {
    /// The offset from the top-left anchor.
    pub position: Point<i32>,
    /// The dimensions of the surface.
    pub size: Size<u32>,
}

/// Platform-specific window handle.
pub trait WindowHandle<T> {
    /// Close the window.
    fn close(&self);
    /// Maximize the window.
    fn maximize(&self);
    /// Minimize the window.
    fn minimize(&self);
    /// Fullscreen the window.
    fn fullscreen(&self);
    /// Display the system menu.
    fn system_menu(&self, serial: u32, point: Point);
    /// Move the window.
    fn grab(&self, serial: u32);
    /// Set the window title.
    fn set_title(&self, title: String);
    /// Create a new window with the specified parameters.
    fn create_window(&self, params: WindowParams, widget: Box<dyn Widget<T>>);
}

#[derive(Debug)]
pub(crate) struct DummyWindow;

impl<T> WindowHandle<T> for DummyWindow {
    fn close(&self) {
        eprintln!("{:?}: failed to close!", self)
    }
    fn fullscreen(&self) {
        eprintln!("{:?}: failed to toggle fullscreen!", self)
    }
    fn grab(&self, _serial: u32) {
        eprintln!("{:?}: failed to grab!", self)
    }
    fn maximize(&self) {
        eprintln!("{:?}: failed to toggle maximize!", self)
    }
    fn minimize(&self) {
        eprintln!("{:?}: failed to toggle minimize!", self)
    }
    fn set_title(&self, _title: String) {
        eprintln!("{:?}: failed to set the title!", self)
    }
    fn system_menu(&self, _serial: u32, _point: Point) {
        eprintln!("{:?}: failed to launch the system menu!", self)
    }
    fn create_window(&self, _: WindowParams, _: Box<dyn Widget<T>>) {
        eprintln!("{:?}: failed to create the window!", self)
    }
}
