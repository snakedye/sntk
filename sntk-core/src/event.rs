use renderer::scene::rect::Point;

use crate::WindowState;

/// Represents different types of events that can occur in a GUI application.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// Configuration event, indicating a change in the window state.
    Configure(WindowState),
    /// Pointer event, providing information about pointer movement and actions.
    Pointer(Point, Pointer),
    Animate {
        delay: u32,
    },
}

impl Event {
    /// Extracts the pointer information from the event if it is a `Pointer` variant.
    pub fn pointer(&self) -> Option<(Point, Pointer)> {
        if let Self::Pointer(point, pointer) = self {
            Some((*point, *pointer))
        } else {
            None
        }
    }

    /// Extracts the window state from the event if it is a `Configure` variant.
    pub fn configure(self) -> Option<WindowState> {
        if let Self::Configure(state) = self {
            Some(state)
        } else {
            None
        }
    }

    /// Extracts the animation delay from the event if it is a `Animate` variant.
    pub fn animation_delay(self) -> Option<u32> {
        if let Self::Animate { delay } = self {
            Some(delay)
        } else {
            None
        }
    }
}

/// Represents different types of pointer actions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pointer {
    /// Indicates pointer movement.
    Move,
    /// Indicates a button press event with the associated serial and button.
    Press {
        serial: u32,
        button: MouseButton,
    },
    /// Indicates a button release event with the associated serial and button.
    Release {
        serial: u32,
        button: MouseButton,
    },
    XAxisScroll {
        absolute: f32,
        discrete: i32,
    },
    YAxisScroll {
        absolute: f32,
        discrete: i32,
    },
    /// Indicates that the pointer left the bounds.
    Leave,
}

/// Represents different types of mouse buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    /// Left mouse button.
    Left,
    /// Middle mouse button.
    Middle,
    /// Right mouse button.
    Right,
    /// Extra mouse button.
    Extra(u32),
}
