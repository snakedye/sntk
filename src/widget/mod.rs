mod button;
mod class;
mod debug;
mod div;
mod element;
mod flag;
mod layer;
mod onclick;
mod size;
mod text;
mod window;

pub use sntk_core::widget::*;

pub use {debug::*, div::*, layer::Layer, size::*, text::*, window::Window};

pub use Unit::*;

use renderer::scene::rect::{Rect, Size, Vec2D};

use sntk_core::context::Context;
use sntk_core::{style::identity::Identifiers, Event, Flags, LifeCycle};

use self::button::Button;
use self::class::Class;
use self::element::Element;

/// Represents a value that can be either a percentage or an absolute value.
#[derive(Debug, Clone, Copy)]
pub enum Unit {
    /// Length specified as a percentage.
    Percent(f32),
    /// Absolute value.
    Absolute(f32),
}

impl Default for Unit {
    fn default() -> Self {
        Self::Absolute(0.)
    }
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

/// A trait implemented on all widgets providing builder methods for widget composition.
///
/// The `WidgetBuilder` trait defines methods that enable the construction and customization
/// of widgets within a user interface. These methods allow users to chain various operations
/// to create more complex widget structures with specific behaviors and styles.
///
/// # Examples
///
/// ```
/// // Create a custom widget by chaining builder methods.
/// let custom_widget = MyWidget::new()
///     .div(DivStyle::default())               // Set the widget's div style.
///     .padding([8.0, 12.0, 8.0, 12.0])        // Add padding to the widget.
///     .flags(AppFlags::CUSTOM_FLAG)           // Attach custom application flags.
///     .on_right_click(|cx, data| {
///         // Handle right-click event.
///     })                                     // Define behavior on right-click.
///     .min_size()                             // Set the widget to have a minimum size.
///     .log();                                 // Log calls to the widget for debugging.
/// ```
pub trait WidgetBuilder<T>: Sized {
    /// Sets the div style for the widget.
    fn div(self, div: DivStyle) -> Div<Self> {
        div.finish(self)
    }

    /// Adds padding to the widget.
    fn padding(self, padding: [f32; 4]) -> Padding<Self> {
        Padding::new(self).padding(padding)
    }

    /// Attaches custom application flags to the widget.
    fn flags<F>(self, flags: F) -> flag::Flags<F, Self> {
        flag::Flags::new(self, flags)
    }

    /// Defines behavior on a right-click event.
    fn on_right_click<F>(self, f: F) -> Pod<T::Flags, onclick::OnClick<F, Self>>
    where
        T: Application,
        F: FnMut(&mut Context<T>, u32, &mut T),
    {
        Pod::new(onclick::OnClick::right_click(self, f))
    }

    /// Defines behavior on a left-click event.
    fn on_left_click<F>(self, f: F) -> Pod<T::Flags, onclick::OnClick<F, Self>>
    where
        T: Application,
        F: FnMut(&mut Context<T>, u32, &mut T),
    {
        Pod::new(onclick::OnClick::left_click(self, f))
    }

    /// Arranges widgets in a horizontal row.
    fn row<W>(self, bottom: W) -> Row<Pod<T::Flags, Self>, Pod<T::Flags, W>>
    where
        T: Application,
    {
        Row::new(self, bottom)
    }

    /// Arranges widgets in a vertical column.
    fn column<W>(self, right: W) -> Column<Pod<T::Flags, Self>, Pod<T::Flags, W>>
    where
        T: Application,
    {
        Column::new(self, right)
    }

    /// Sets a custom class for styling purposes.
    fn class(self, class: &str) -> Class<Self> {
        Class::new(self, class.to_owned())
    }

    /// Creates a [`Button`] from the current widget.
    fn element(self, element: &str) -> Element<Self> {
        Element::new(self, element.to_owned())
    }

    /// Sets a custom element for styling purposes.
    // Should be wrapped by a Pod. See refactor.
    fn button(self) -> Pod<T::Flags, Button<Self>>
    where
        T: Application,
    {
        Pod::new(Button::new(self))
    }

    /// Sets the widget to have a minimum size.
    fn min_size(self) -> MinSize<Pod<T::Flags, Self>>
    where
        T: Application,
    {
        MinSize::new(Pod::new(self))
    }

    /// Sets the widget to have a maximum size.
    fn max_size(self) -> MaxSize<Pod<T::Flags, Self>>
    where
        T: Application,
    {
        MaxSize::new(Pod::new(self))
    }

    /// Sets the widget to have a fixed size.
    fn fixed_size(self) -> FixedSize<Pod<T::Flags, Self>>
    where
        T: Application,
    {
        FixedSize::new(Pod::new(self))
    }

    /// Wrap the widget in a [`Pod`].
    fn wrap(self) -> Pod<T::Flags, Self>
    where
        T: Application,
    {
        Pod::new(self)
    }

    /// Logs calls to the widget for debugging purposes.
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
