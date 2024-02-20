use crate::{id::Id, rect::Rect};

#[derive(Debug, Clone, Copy)]
pub struct Item<T> {
    parent: Id,
    shader: T,
    rect: Rect,
    pub(crate) group: bool,
}

impl<T> PartialEq for Item<T>
where
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.parent.eq(&other.parent) && self.shader.eq(&other.shader) && self.rect.eq(&other.rect)
    }
}

impl<T> AsRef<T> for Item<T> {
    fn as_ref(&self) -> &T {
        &self.shader
    }
}

impl<T> Item<T> {
    pub(crate) fn new(parent: Id, rect: Rect, shader: T) -> Self {
        Self {
            parent,
            shader,
            rect,
            group: false,
        }
    }
    pub(crate) fn shader(&self) -> &T {
        &self.shader
    }
    pub fn rect(&self) -> Rect {
        self.rect
    }
    pub fn parent(&self) -> Id {
        self.parent
    }
    pub(crate) fn map<U>(self, f: impl FnOnce(T) -> U) -> Item<U> {
        Item::new(self.parent, self.rect, f(self.shader))
    }
}

#[derive(Debug, Clone)]
pub struct Alloc<T> {
    alloc: Vec<Item<T>>,
}

impl<T> Alloc<T> {
    /// Create a new [`Alloc`].
    pub fn new() -> Self {
        Self { alloc: Vec::new() }
    }
    /// Create a new [`Alloc`] with capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            alloc: Vec::with_capacity(capacity),
        }
    }
    pub fn len(&self) -> usize {
        self.alloc.len()
    }
    pub fn is_empty(&self) -> bool {
        self.alloc.is_empty()
    }
    /// Push a new [`Element`] at the end of the list.
    pub fn push(&mut self, element: Item<T>) -> Id {
        self.alloc.push(element);
        Id::new(self.alloc.len() - 1)
    }
    /// Replace an [`Element`] with another.
    pub fn insert(&mut self, id: Id, element: Item<T>) {
        self.alloc[id.raw()] = element;
    }
    /// Get an [`Element`].
    pub fn get(&self, id: Id) -> Option<&Item<T>> {
        self.alloc.get(id.raw())
    }
    /// Get a mutable reference to an [`Element`].
    pub fn get_mut(&mut self, id: Id) -> Option<&mut Item<T>> {
        self.alloc.get_mut(id.raw())
    }
    /// An [`Iterator`] over all [`Element`] of the [`Alloc`].
    pub fn iter(&self) -> impl Iterator<Item = &Item<T>> {
        self.alloc.iter()
    }
    /// An [`Iterator`] over an [`Element`] an its children.
    pub fn branch_iter(&self, root: Id) -> impl Iterator<Item = &Item<T>> {
        let mut i = 0;
        self.alloc[root.raw()..].iter().take_while(move |e| {
            i += 1;
            let parent = e.parent();
            parent.raw() >= root.raw() || i == 1
        })
    }
    /// Shortens the allocation, keeping the first len elements and dropping the rest.
    pub(crate) fn truncate(&mut self, len: usize) {
        self.alloc.truncate(len)
    }
}

#[cfg(test)]
mod tests {
    use crate::shader::Shader;

    use super::*;

    #[derive(PartialEq)]
    pub struct TestShader;

    impl<'a> Shader<&'a ()> for TestShader {
        fn is_opaque(&self) -> bool {
            true
        }
        fn paint(&self, canvas: &mut &'a (), _rect: Rect) {}
    }

    #[test]
    fn custom_canvas() {
        let boxed: Box<dyn Shader<&()>> = Box::new(TestShader);

        let element = Item::new(Id::ROOT, Rect::UNBOUNDED, boxed);

        // assert_eq!(
        //     false,
        //     element.eq(&Element::new(Id::ROOT, Rect::UNBOUNDED, "yellow"))
        // );
    }
}
