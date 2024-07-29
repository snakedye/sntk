use crate::{id::Id, rect::Rect};

#[derive(Debug, Clone, Copy)]
/// A node in the scene graph.
pub struct Node<T> {
    parent: Id,
    shader: T,
    rect: Rect,
    pub(crate) root: Option<Id>,
}

impl<T> PartialEq for Node<T>
where
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.parent.eq(&other.parent) && self.shader.eq(&other.shader) && self.rect.eq(&other.rect)
    }
}

impl<T> AsRef<T> for Node<T> {
    fn as_ref(&self) -> &T {
        &self.shader
    }
}

impl<T> Node<T> {
    pub(crate) fn new(parent: Id, rect: Rect, shader: T) -> Self {
        Self {
            parent,
            shader,
            rect,
            root: None,
        }
    }
    /// The bounding [`Rect`] of the [`Node`].
    pub fn rect(&self) -> Rect {
        self.rect
    }
    /// The parent [`Id`] of the [`Node`].
    pub fn parent(&self) -> Id {
        self.parent
    }
}

#[derive(Debug, Clone)]
/// A list of [`Node`]s.
pub struct Alloc<T> {
    pub(crate) alloc: Vec<Node<T>>,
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
    pub fn push(&mut self, node: Node<T>) -> Id {
        self.alloc.push(node);
        Id::new(self.alloc.len() - 1)
    }
    /// Replace an [`Element`] with another.
    pub fn insert(&mut self, id: Id, node: Node<T>) {
        self.alloc[id.raw()] = node;
    }
    /// Get a reference to a [`Node`].
    pub fn get(&self, id: Id) -> Option<&Node<T>> {
        self.alloc.get(id.raw())
    }
    /// Get a mutable reference to a [`Node`].
    pub fn get_mut(&mut self, id: Id) -> Option<&mut Node<T>> {
        self.alloc.get_mut(id.raw())
    }
    /// An [`Iterator`] over all [`Node`] of the [`Alloc`].
    pub fn iter(&self) -> impl Iterator<Item = &Node<T>> {
        self.alloc.iter()
    }
    /// An [`Iterator`] over a [`Node`] and its children.
    pub fn branch_iter(&self, root: Id) -> impl Iterator<Item = &Node<T>> {
        let mut i = 0;
        self.alloc[root.raw().min(self.alloc.len().saturating_sub(1))..]
            .iter()
            .take_while(move |e| {
                i += 1;
                let parent = e.parent();
                parent.raw() >= root.raw() || i == 1
            })
    }
    /// Truncate the [`Alloc`] to a certain length.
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
        fn paint(&self, _canvas: &mut &'a (), _rect: Rect) {}
    }

    #[test]
    fn branch_iter() {
        let mut alloc = Alloc::new();

        alloc.push(Node::new(Id::ROOT, Rect::UNBOUNDED, 1));
        alloc.push(Node::new(Id::ROOT, Rect::UNBOUNDED, 1));
        alloc.push(Node::new(Id::ROOT, Rect::UNBOUNDED, 1));

        let len = alloc.branch_iter(Id::ROOT).count();

        assert_eq!(len, alloc.len())
    }
}
