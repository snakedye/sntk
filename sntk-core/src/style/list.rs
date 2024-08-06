use std::fmt::Debug;

/// A zero-cost stack based linked list.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum List<'a, T> {
    Root,
    Parent(T, &'a List<'a, T>),
}

impl<'a, T> List<'a, T> {
    /// Create a new list.
    pub fn new() -> List<'a, T> {
        List::Root
    }
    /// Push a new item at the top of the list.
    pub fn push(&self, data: T) -> List<T> {
        List::Parent(data, self)
    }
    /// Get the item at the top of the stack.
    pub fn get(&self) -> Option<&T> {
        match self {
            Self::Root => None,
            Self::Parent(data, _) => Some(data),
        }
    }
    /// Replace the last item of the list.
    pub fn replace(&self, data: T) -> List<T> {
        match self {
            Self::Root => List::Parent(data, self),
            Self::Parent(_, parent) => List::Parent(data, *parent),
        }
    }
    /// Pop the item at the top of the stack.
    pub fn pop(self) -> Option<(T, &'a Self)> {
        match self {
            Self::Root => None,
            Self::Parent(data, parent) => Some((data, parent)),
        }
    }
    pub fn chain<F, U>(&'a self, mut items: impl Iterator<Item = T>, f: F) -> U
    where
        F: FnOnce(&List<T>) -> U,
    {
        match items.next() {
            Some(item) => self.push(item).chain(items, f),
            None => f(self),
        }
    }
    /// Create a [`ListIter`].
    pub fn iter(&'a self) -> ListIter<'a, T> {
        ListIter(self)
    }
}

impl<'a, T: Debug> Debug for List<'a, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// A [`List`] iterator.
///
/// It iterates from the top to the bottom of the stack.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ListIter<'a, T>(&'a List<'a, T>);

impl<T> ListIter<'_, T> {
    pub fn list(&self) -> &List<T> {
        self.0
    }
}

impl<'a, T> IntoIterator for &'a List<'a, T> {
    type IntoIter = ListIter<'a, T>;
    type Item = &'a T;

    fn into_iter(self) -> Self::IntoIter {
        ListIter(self)
    }
}

impl<'a, T> Iterator for ListIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        match self.0 {
            List::Root => None,
            List::Parent(data, next) => {
                self.0 = *next;
                Some(data)
            }
        }
    }
}
