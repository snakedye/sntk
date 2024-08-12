mod alloc;
mod button;
mod class;
mod debug;
mod div;
mod element;
mod headerbar;
mod layer;
mod onclick;
mod popup;
mod progress;
mod radio;
mod revealer;
mod scroll;
mod selector;
mod separator;
mod size;
mod slider;
mod stack;
mod switcher;
mod table;
mod text;
mod toggle;
mod window;

pub use sntk_core::widget::*;
use sntk_core::MouseButton;

pub use {
    alloc::Alloc, button::*, class::Class, debug::*, div::*, element::Element,
    headerbar::Headerbar, layer::Layer, progress::*, radio::*, revealer::*, scroll::Scroll,
    selector::Selector, separator::*, size::*, slider::*, stack::Stack, switcher::Switcher,
    table::*, text::*, toggle::*, window::Window,
};

pub use Unit::*;

use renderer::scene::rect::{Rect, Size, Vec2D};

pub use sntk_core::shader::SntkShader;
pub use sntk_core::{context::Context, style::Themeable, LensRef};
pub use sntk_core::{style::identity::Identifiers, ChangeFlags, Event, LifeCycle};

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

    // /// Attaches custom application flags to the widget.
    // fn flags<F>(self, flags: F) -> flag::Flags<F, Self> {
    //     flag::Flags::new(self, flags)
    // }

    /// Defines behavior on a right-click event.
    fn on_right_click<F>(self, f: F) -> Pod<onclick::OnClick<F, Self>>
    where
        F: FnMut(&mut T, &mut Context<T>),
    {
        Pod::new(onclick::OnClick::right_click(self, f))
    }

    /// Defines behavior on a left-click event.
    fn on_left_click<F>(self, f: F) -> Pod<onclick::OnClick<F, Self>>
    where
        F: FnMut(&mut T, &mut Context<T>),
    {
        Pod::new(onclick::OnClick::left_click(self, f))
    }

    /// Creates a popup that appears when the widget is clicked.
    fn popup_on_click<W, F>(
        self,
        button: MouseButton,
        size: Size<i32>,
        f: F,
    ) -> Pod<popup::Popup<F, Self, W>>
    where
        W: Widget<T>,
        F: FnMut(&mut T) -> W,
    {
        Pod::new(popup::Popup::new_click(self, button, size, f))
    }

    /// Creates a popup that appears when the widget is hovered over.
    fn popup_on_hover<W, F>(self, size: Size<i32>, f: F) -> Pod<popup::Popup<F, Self, W>>
    where
        W: Widget<T>,
        F: FnMut(&mut T) -> W,
    {
        Pod::new(popup::Popup::new_hover(self, size, f))
    }

    /// Arranges widgets in a horizontal row.
    fn row<W>(self, bottom: W) -> Row<Self, W> {
        Row::new(self, bottom)
    }

    /// Arranges widgets in a horizontal row.
    fn rev_row<W>(self, bottom: W) -> RevRow<Self, W> {
        RevRow::new(self, bottom)
    }

    /// Arranges widgets in a vertical column.
    fn column<W>(self, right: W) -> Column<Self, W> {
        Column::new(self, right)
    }

    /// Arranges widgets in a vertical column.
    fn rev_column<W>(self, right: W) -> RevColumn<Self, W> {
        RevColumn::new(self, right)
    }

    /// Sets a custom class for styling purposes.
    fn class(self, class: &str) -> Class<Self> {
        Class::new(self, class.to_owned())
    }

    // /// Creates a [`Button`] from the current widget.
    fn element(self, element: &str) -> Element<Self>
    where
        Self: Themeable,
    {
        Element::new(self, element.to_owned())
    }

    /// Creates a [`Button`] from the current widget.
    fn button(self) -> Button<Self> {
        Button::new(self)
    }

    /// Creates a [`Selector`] from the current widget.
    fn selected<L>(self, lens: L) -> Selector<L, Self>
    where
        L: LensRef<T, bool>,
    {
        Selector::new(self, lens)
    }

    /// Sets the widget to have a minimum size.
    fn min_size(self) -> MinSize<Self> {
        MinSize::new(self)
    }

    /// Sets the widget to have a maximum size.
    fn max_size(self) -> MaxSize<Self> {
        MaxSize::new(self)
    }

    /// Sets the widget to have a fixed size.
    fn fixed_size(self) -> FixedSize<Self> {
        FixedSize::new(self)
    }

    /// Wrap the widget in a [`Pod`].
    fn wrap(self) -> Pod<Self> {
        Pod::new(self)
    }

    /// [`Stack`] two widgets on top of each others.
    fn stack<W>(self, above: W) -> Stack<Self, W> {
        Stack::new(self, above)
    }

    /// Logs calls to the widget for debugging purposes.
    fn log(self) -> Debug<Self> {
        Debug::new(self)
    }
}

impl<T, W> WidgetBuilder<T> for W where W: Widget<T> {}
