use std::any::type_name;

use super::identity::Identifiers;

/// A stylesheet provider for an [`Application`].
pub trait StyleSheet<T> {
    /// Style a [`Widget`].
    fn style(&self, idents: &Identifiers) -> Option<T>;
}

/// Trait for objects that can be styled in a GUI application.
pub trait Styleable {
    /// The style of the object.
    type Style<'a>;

    /// Returns the identifier of the styleable object.
    fn id(&self) -> &'static str {
        let name = type_name::<Self>();
        name.rsplit("::")
            .next()
            .unwrap_or(name)
            .split('>')
            .next()
            .unwrap_or(name)
    }

    /// Applies the specified style to the object.
    fn style<'a>(&mut self, style: Self::Style<'a>);

    /// Checks if the object is a styleable node.
    fn is_node(&self) -> bool {
        false
    }
}
