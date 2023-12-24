use super::identity::Identifiers;

/// A stylesheet provider for an [`Application`].
pub trait StyleSheet<T> {
    /// Style a [`Widget`].
    fn style(&self, idents: &Identifiers) -> Option<T>;
}

#[derive(Default)]
pub struct DefaultStyleSheet;

impl<T> StyleSheet<T> for DefaultStyleSheet {
    fn style(&self, idents: &Identifiers) -> Option<T> {
        println!("log: {:?}", idents);
        None
    }
}
