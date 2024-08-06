use super::list::{List, ListIter};

use std::fmt::Debug;

/// A list of identifying elements.
pub type Identifiers<'a> = List<'a, Ident<'a>>;

impl<'a> Identifiers<'a> {
    /// Push an Ident::Id at the top of the stack.
    pub fn push_id<'s>(&'a self, id: &'s str) -> Identifiers<'s>
    where
        'a: 's,
    {
        self.push(Ident::Id(id))
    }
    /// Push an Ident::Class at the top of the stack.
    pub fn push_class<'s>(&'a self, class: &'s str) -> Identifiers<'s>
    where
        'a: 's,
    {
        self.push(Ident::Class(class))
    }
    /// Push an Ident::Element at the top of the stack.
    pub fn push_element<'s>(&'a self, element: &'s str) -> Identifiers<'s>
    where
        'a: 's,
    {
        self.push(Ident::Element(element))
    }
    /// Push an Ident::Quote at the top of the stack.
    ///
    /// Marks the end of an [`Identity`].
    pub fn quote(&self) -> Identifiers {
        self.push(Ident::Quote)
    }
}

/// An ownable version of [`Ident`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum OwnedIdent {
    Class(String),
    Id(String),
    Element(String),
    Quote,
}

impl OwnedIdent {
    pub fn borrow(&self) -> Ident {
        match self {
            OwnedIdent::Class(class) => Ident::Class(class),
            OwnedIdent::Id(id) => Ident::Id(id),
            OwnedIdent::Element(element) => Ident::Element(element),
            OwnedIdent::Quote => Ident::Quote,
        }
    }
}

/// Idenfying element.
///
/// Individual identifiers can be aggregated in an [`Identity`] by the [`IdentityIter`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ident<'a> {
    /// An end quote.
    ///
    /// Marks the end of a sequence of [`Ident`].
    Quote,
    /// A class.
    Class(&'a str),
    /// An id.
    Id(&'a str),
    /// An element.
    Element(&'a str),
}

impl<'a> Ident<'a> {
    pub fn class(&self) -> Option<&str> {
        if let Ident::Class(class) = self {
            return Some(class);
        }
        None
    }
    pub fn element(&self) -> Option<&str> {
        if let Ident::Element(element) = self {
            return Some(element);
        }
        None
    }
    pub fn id(&self) -> Option<&str> {
        if let Ident::Id(id) = self {
            return Some(id);
        }
        None
    }

    pub fn to_owned(&self) -> OwnedIdent {
        match self {
            Ident::Class(class) => OwnedIdent::Class(class.to_string()),
            Ident::Id(id) => OwnedIdent::Id(id.to_string()),
            Ident::Element(element) => OwnedIdent::Element(element.to_string()),
            Ident::Quote => OwnedIdent::Quote,
        }
    }
}

/// An [`Iterator`] over an [`Identity`] classes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ClassIter<'a>(ListIter<'a, Ident<'a>>);

impl<'a> ClassIter<'a> {
    pub fn matches(&self, classes: &[&str]) -> bool {
        self.clone().any(|class| classes.contains(&class))
    }
    /// Check if the class is contained in the [`Identity`].
    ///
    /// NOTE: The class name is not case sensitive.
    pub fn contains(&self, class: &str) -> bool {
        self.clone()
            .any(|t_class| t_class.eq_ignore_ascii_case(class))
    }
}

impl<'a> std::fmt::Debug for ClassIter<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(*self).finish()
    }
}

impl<'a> Iterator for ClassIter<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        match self.0.next() {
            Some(Ident::Class(class)) => Some(class),
            Some(Ident::Quote) | None => None,
            _ => self.next(),
        }
    }
}

/// Idenfiable metadata.
#[derive(Clone, PartialEq, Copy)]
pub struct Identity<'a> {
    id: &'a str,
    element: &'a str,
    classes: ClassIter<'a>,
}

impl Identity<'_> {
    pub fn id(&self) -> &str {
        self.id
    }
    pub fn element(&self) -> &str {
        self.element
    }
    pub fn classes(&self) -> ClassIter {
        self.classes
    }
}

impl<'a> Debug for Identity<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Identity")
            .field("id", &self.id)
            .field("element", &self.element)
            .field("classes", &self.classes)
            .finish()
    }
}

/// An [`Identity`] iterator.
///
/// It generates [`Identity`] from [`Identifiers`].
pub struct IdentityIter<'a>(ListIter<'a, Ident<'a>>);

impl<'a> Iterator for IdentityIter<'a> {
    type Item = Identity<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.0.list() {
            List::Root => None,
            _ => {
                let mut id = None;
                let mut element = None;
                let classes = self.0;
                for ident in &mut self.0 {
                    match ident {
                        Ident::Element(t_element) => {
                            if element.is_none() {
                                element = Some(*t_element)
                            }
                        }
                        Ident::Id(t_id) => {
                            if element.is_none() {
                                id = Some(*t_id)
                            }
                        }
                        Ident::Quote => break,
                        _ => {}
                    }
                }
                Some(Identity {
                    id: id.unwrap_or_default(),
                    element: element.unwrap_or_default(),
                    classes: ClassIter(classes),
                })
            }
        }
    }
}

impl Identifiers<'_> {
    /// Create an [`IdentityIter`].
    pub fn identities(&self) -> IdentityIter {
        IdentityIter(self.iter())
    }
    /// Create a [`ClassIter`].
    pub fn classes(&self) -> ClassIter {
        ClassIter(self.iter())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const ID: &str = "TEST";
    const CLASS1: &str = "class1";
    const CLASS2: &str = "class2";
    const ELEMENT: &str = "element";

    macro_rules! identity {
        () => {
            List::new()
                .push(Ident::Id(ID))
                .push(Ident::Class(CLASS2))
                .push(Ident::Class(CLASS1))
                .push(Ident::Element(ELEMENT))
                .identities()
                .next()
                .unwrap()
        };
    }

    macro_rules! identities {
        () => {
            List::new()
                .push(Ident::Id(ID))
                .push(Ident::Class(CLASS2))
                .push(Ident::Class(CLASS1))
                .push(Ident::Quote)
                .push(Ident::Id(ID))
                .push(Ident::Class(CLASS2))
                .push(Ident::Class(CLASS1))
                .identities()
        };
    }

    #[test]
    fn test_identity() {
        assert_eq!(identity!().id(), ID);
        assert_eq!(identity!().element(), ELEMENT);
        assert_eq!(identity!().classes().nth(0).unwrap(), CLASS1);
        assert_eq!(identity!().classes().nth(1).unwrap(), CLASS2);
    }

    #[test]
    fn test_identities() {
        assert_eq!(identities!().count(), 2);
        for identity in identities!() {
            assert_eq!(identity.id(), ID);
            assert_eq!(identity.classes().nth(0).unwrap(), CLASS1);
            assert_eq!(identity.classes().nth(1).unwrap(), CLASS2);
        }
    }
}
