use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Flags<T>(ChangeFlags, T);

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct ChangeFlags: u16 {
        const UPDATE = 0b00000001;
        const LAYOUT = 0b00000010;
        const PAINT = 0b00000100;
        const FRAME = 0b00001000;
        const STYLE = 0b00010000;
        const WIDGET_ADDED = 0b00100000;
        const POINTER_FOCUS = 0b01000000;
        const INIT = Self::UPDATE.bits() | Self::LAYOUT.bits() | Self::PAINT.bits();
        const LIFECYCLE= Self::STYLE.bits() | Self::WIDGET_ADDED.bits();
    }
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct WindowState: u16 {
        const MAXIMIZED = 1 << 0;
        const FULLSCREEN = 1 << 1;
        const RESIZING = 1 << 2;
        const ACTIVATED = 1 << 3;
        const TILED_LEFT = 1 << 4;
        const TILED_RIGHT = 1 << 5;
        const TILED_TOP = 1 << 6;
        const TILED_BOTTOM = 1 << 7;
        const SUSPENDED = 1 << 8;

        const TILED = Self::TILED_BOTTOM.bits() | Self::TILED_TOP.bits() | Self::TILED_RIGHT.bits() | Self::TILED_LEFT.bits();
    }
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct DummyFlags: u8 { }
}

impl<T: bitflags::Flags> Flags<T> {
    pub fn from_change(flags: ChangeFlags) -> Self {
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
