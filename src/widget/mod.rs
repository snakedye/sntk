mod constraints;
mod debug;
mod div;
mod flag;
mod onclick;
mod text;

pub use sntk_core::widget::*;

pub use {constraints::*, debug::*, div::*, text::*};

use renderer::scene::rect::{Rect, Size, Vec2D};

use sntk_core::context::Context;
use sntk_core::{style::identity::Identifiers, Event, Flags, LifeCycle};

/// Represents a value that can be either a percentage or an absolute value.
#[derive(Debug, Clone, Copy)]
pub enum Unit {
    /// Length specified as a percentage.
    Percent(f32),
    /// Absolute value.
    Absolute(f32),
}

impl Unit {
    /// Converts the length value to an absolute value based on the provided reference value.
    ///
    /// # Arguments
    ///
    /// * `reference`: The reference value used for the conversion.
    ///
    /// # Returns
    ///
    /// The absolute length value.
    pub fn to_absolute(&self, reference: f32) -> f32 {
        match *self {
            Unit::Percent(percent) => reference * percent / 100.0,
            Unit::Absolute(value) => value,
        }
    }
}

pub trait WidgetBuilder<T>: Sized {
    fn div(self, div: DivStyle) -> Div<Self> {
        div.finish(self)
    }
    fn padding(self, padding: [f32; 4]) -> Padding<Self> {
        Padding::new(self).padding(padding)
    }
    fn flags<F>(self, flags: F) -> flag::Flags<F, Self> {
        flag::Flags::new(self, flags)
    }
    fn on_right_click<F>(self, f: F) -> Pod<T, onclick::OnClick<F, Self>>
    where
        T: Application,
        F: FnMut(&mut T),
        Self: Widget<T>,
    {
        Pod::new(onclick::OnClick::right_click(self, f))
    }
    fn on_left_click<F>(self, f: F) -> Pod<T, onclick::OnClick<F, Self>>
    where
        T: Application,
        F: FnMut(&mut T),
        Self: Widget<T>,
    {
        Pod::new(onclick::OnClick::left_click(self, f))
    }
    fn row<W>(self, bottom: W) -> Row<Pod<T, Self>, Pod<T, W>>
    where
        T: Application,
        W: Widget<T>,
        Self: Widget<T>,
    {
        Row::new(self, bottom)
    }
    fn column<W>(self, right: W) -> Column<Pod<T, Self>, Pod<T, W>>
    where
        T: Application,
        W: Widget<T>,
        Self: Widget<T>,
    {
        Column::new(self, right)
    }
    fn log(self) -> Debug<Self> {
        Debug::new(self)
    }
}

impl<T, W> WidgetBuilder<T> for W
where
    W: Widget<T>,
    T: Application,
{
}
