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

pub(crate) struct DummyWindow;

impl<T> WindowHandle<T> for DummyWindow {
    fn close(&self) {}
    fn fullscreen(&self) {}
    fn grab(&self, _serial: u32) {}
    fn maximize(&self) {}
    fn minimize(&self) {}
    fn set_title(&self, _title: String) {}
    fn system_menu(&self, _serial: u32, _point: Point) {}
    fn create_window(&self, _: Window, _: Box<dyn Widget<T>>) {}
}
