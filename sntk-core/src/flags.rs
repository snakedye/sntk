use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Flags<T>(ChangeFlags, T);

bitflags::bitflags! {
    /// A set of flags indicating changes or events in the widget system.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct ChangeFlags: u16 {
        /// Indicates an update in widget data.
        const UPDATE = 0b00000001;

        /// Indicates a change in layout.
        const LAYOUT = 0b00000010;

        /// Indicates a request for repainting.
        const PAINT = 0b00000100;

        /// Indicates a change in frame-related attributes.
        const ANIMATE = 0b00001000;

        /// Indicates a change in widget style.
        const STYLE = 0b00010000;

        /// Indicates the addition of a new widget.
        const WIDGET_ADDED = 0b00100000;

        /// Indicates a change in pointer focus.
        const POINTER_FOCUS = 0b01000000;

        /// A combination of flags indicating an initial state with update, layout, and paint set.
        const INIT = Self::UPDATE.bits() | Self::LAYOUT.bits() | Self::PAINT.bits();

        /// A combination of flags indicating changes related to widget lifecycle and style.
        const LIFECYCLE = Self::STYLE.bits() | Self::WIDGET_ADDED.bits();
    }
}

bitflags::bitflags! {
    /// Represents the state of a window.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct WindowState: u16 {
        /// The window is maximized.
        const MAXIMIZED = 1 << 0;

        /// The window is in fullscreen mode.
        const FULLSCREEN = 1 << 1;

        /// The window is being resized.
        const RESIZING = 1 << 2;

        /// The window is activated or in focus.
        const ACTIVATED = 1 << 3;

        /// The window is tiled to the left.
        const TILED_LEFT = 1 << 4;

        /// The window is tiled to the right.
        const TILED_RIGHT = 1 << 5;

        /// The window is tiled to the top.
        const TILED_TOP = 1 << 6;

        /// The window is tiled to the bottom.
        const TILED_BOTTOM = 1 << 7;

        /// The window is in a suspended state.
        const SUSPENDED = 1 << 8;

        /// A combination of flags indicating any tiled state (left, right, top, or bottom).
        const TILED = Self::TILED_BOTTOM.bits() | Self::TILED_TOP.bits() | Self::TILED_RIGHT.bits() | Self::TILED_LEFT.bits();
    }
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct DummyFlags: u8 { }
}

impl<T: bitflags::Flags> Flags<T> {
    pub fn new(flags: ChangeFlags) -> Self {
        Self(flags, T::empty())
    }
    pub fn change(self) -> ChangeFlags {
        self.0
    }
    pub fn other(self) -> T {
        self.1
    }
}

impl<T: bitflags::Flags> BitAnd for Flags<T> {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self::Output {
        Flags(
            self.0 & rhs.0,
            T::from_bits_retain(self.1.bits() & rhs.1.bits()),
        )
    }
}

impl<T: bitflags::Flags + Copy> BitAndAssign for Flags<T> {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = *self & rhs;
    }
}

impl<T: bitflags::Flags> BitOr for Flags<T> {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Flags(
            self.0 | rhs.0,
            T::from_bits_retain(self.1.bits() | rhs.1.bits()),
        )
    }
}

impl<T: bitflags::Flags + Copy> BitOrAssign for Flags<T> {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = *self | rhs;
    }
}

impl<T: bitflags::Flags> Default for Flags<T> {
    fn default() -> Self {
        T::empty().into()
    }
}

impl<T: bitflags::Flags> From<T> for Flags<T> {
    fn from(flags: T) -> Self {
        Flags(ChangeFlags::empty(), flags)
    }
}
