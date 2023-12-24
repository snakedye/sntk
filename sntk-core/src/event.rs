use renderer::scene::rect::Point;

use crate::WindowState;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Configure(WindowState),
    Pointer(Point, Pointer),
}

impl Event {
    pub fn pointer(&self) -> Option<(Point, Pointer)> {
        if let Self::Pointer(point, pointer) = self {
            Some((*point, *pointer))
        } else {
            None
        }
    }
    pub fn configure(self) -> Option<WindowState> {
        if let Self::Configure(state) = self {
            Some(state)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pointer {
    Move,
    Press { serial: u32, button: MouseButton },
    Release { serial: u32, button: MouseButton },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Middle,
    Right,
    Extra(u32),
}
