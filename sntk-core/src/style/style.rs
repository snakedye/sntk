use std::any::type_name;

use super::identity::Identifiers;

/// A stylesheet provider for an [`Application`].
pub trait StyleSheet<T> {
    /// Style a [`Widget`].
    fn style(&self, idents: &Identifiers) -> Option<T>;
}

pub trait Styleable {
    fn id(&self) -> &str {
        let name = type_name::<Self>();
        name.rsplit("::").next().unwrap_or(name)
    }
    fn is_style_node(&self) -> bool {
        false
    }
}

#[derive(Default)]
pub struct DefaultStyleSheet;

impl<T> StyleSheet<T> for DefaultStyleSheet {
    fn style(&self, idents: &Identifiers) -> Option<T> {
        println!("log: {:?}", idents);
        None
    }
}
