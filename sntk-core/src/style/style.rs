use std::any::type_name;

use super::identity::Identifiers;

pub trait Theme<T> {
    /// Style a [`Widget`].
    fn get_style(&self, idents: &Identifiers) -> Option<T>;
}

pub trait ThemeProvider<T> {
    /// Associated type representing the concrete type implementing Theme<T>
    type ThemeType: Theme<T>;

    /// Get the theme for a Widget.
    fn get_theme(&self) -> Self::ThemeType;
}

/// Trait for objects that can be styled in a GUI application.
pub trait Themeable {
    /// The style of the object.
    type Style<'a>;

    /// Returns the identifier of the styleable object.
    fn id(&self) -> &'static str {
        type_name::<Self>().rsplit("::").next().unwrap_or_default()
    }

    /// Applies the specified style to the object.
    fn style<'a>(&mut self, style: Self::Style<'a>);

    /// Checks if the object is a styleable node.
    fn is_node(&self) -> bool {
        false
    }
}
