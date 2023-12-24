use renderer::scene::rect::{Point, Size};

use crate::widget::Widget;

#[derive(Debug, Clone)]
pub enum Window {
    Toplevel(Toplevel),
    Popup(Popup),
}

#[derive(Debug, Clone)]
pub struct Toplevel {
    pub app_id: String,
    pub title: String,
    pub min_size: Option<Size<u32>>,
    pub max_size: Option<Size<u32>>,
}

#[derive(Debug, Clone, Copy)]
pub struct Popup {}

/// A handle to the platform window.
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
    // Create a new [`Window`].
    fn create_window(&self, window: Window, widget: Box<dyn Widget<T>>);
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
    fn create_window(&self, _: Window, _: Box<dyn Widget<T>>) {
        eprintln!("{:?}: failed to create the window!", self)
    }
}
