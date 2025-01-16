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

        /// Indicates a change in widget style.
        const READ = 0b10000000;

        /// Indicates a change in pointer focus.
        const POINTER_FOCUS = 0b01000000;

        /// A combination of flags indicating an initial state with update, layout, and paint set.
        const INIT = Self::UPDATE.bits() | Self::LAYOUT.bits() | Self::PAINT.bits() | Self::STYLE.bits() | Self::READ.bits();

        /// A combination of flags indicating changes related to widget lifecycle and style.
        const LIFECYCLE = Self::STYLE.bits();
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
    /// A set of flags indicating changes or events in the widget system.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct LifeCycle: u16 {
        /// Send to widget when it is added to the application.
        const WIDGET_ADDED = 0b00100000;

        /// Indicates a change in widget style.
        const STYLE = 0b00010000;
    }
}

impl Default for ChangeFlags {
    fn default() -> Self {
        ChangeFlags::empty()
    }
}
