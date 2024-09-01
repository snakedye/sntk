use crate::{id::Id, rect::Rect};

/// A node in the scene graph.
/// It represents a drawable object with a parent, shader, and bounding rectangle.
#[derive(Debug, Clone, Copy)]
pub struct Asset<T> {
    shader: T,
    rect: Rect,
    parent: Id,
    pub(crate) root: Option<Id>,
}

impl<T> PartialEq for Asset<T>
where
    T: PartialEq,
{
    /// Check equality based on the parent, shader, and rect fields.
    fn eq(&self, other: &Self) -> bool {
        self.parent == other.parent && self.shader == other.shader && self.rect == other.rect
    }
}

impl<T> AsRef<T> for Asset<T> {
    /// Get a reference to the shader.
    fn as_ref(&self) -> &T {
        &self.shader
    }
}

impl<T> Asset<T> {
    /// Create a new `Asset` with the given parent, rectangle, and shader.
    pub(crate) fn new(parent: Id, rect: Rect, shader: T) -> Self {
        Self {
            parent,
            shader,
            rect,
            root: None,
        }
    }

    /// Get the bounding `Rect` of the `Asset`.
    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// Get the parent `Id` of the `Asset`.
    pub fn parent(&self) -> Id {
        self.parent
    }
}

/// A list of `Asset`s.
/// This struct manages the allocation and organization of assets within the scene graph.
#[derive(Debug, Clone)]
pub struct Alloc<T> {
    pub(crate) alloc: Vec<Asset<T>>,
}

impl<T> Alloc<T> {
    /// Create a new `Alloc` with an empty vector.
    pub fn new() -> Self {
        Self { alloc: Vec::new() }
    }

    /// Create a new `Alloc` with the specified capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            alloc: Vec::with_capacity(capacity),
        }
    }

    /// Get the number of assets in the allocation.
    pub fn len(&self) -> usize {
        self.alloc.len()
    }

    /// Check if the allocation is empty.
    pub fn is_empty(&self) -> bool {
        self.alloc.is_empty()
    }

    /// Push a new `Asset` at the end of the list.
    /// Returns the `Id` of the newly inserted asset.
    pub fn push(&mut self, node: Asset<T>) -> Id {
        self.alloc.push(node);
        Id::new(self.alloc.len() - 1)
    }

    /// Replace an `Asset` at the specified `Id` with a new one.
    pub fn set(&mut self, id: Id, node: Asset<T>) {
        if id.raw() < self.alloc.len() {
            self.alloc[id.raw()] = node;
        } else {
            // Consider adding error handling for invalid IDs.
            panic!("Attempted to insert at an invalid Id: {:?}", id);
        }
    }

    /// Get a reference to an `Asset` by `Id`.
    pub fn get(&self, id: Id) -> Option<&Asset<T>> {
        self.alloc.get(id.raw())
    }

    /// Get a mutable reference to an `Asset` by `Id`.
    pub fn get_mut(&mut self, id: Id) -> Option<&mut Asset<T>> {
        self.alloc.get_mut(id.raw())
    }

    /// Get an iterator over all assets in the allocation.
    pub fn iter(&self) -> impl Iterator<Item = &Asset<T>> {
        self.alloc.iter()
    }

    /// Get an iterator over an `Asset` and its children, starting from a root `Id`.
    pub fn branch_iter(&self, root: Id) -> impl Iterator<Item = &Asset<T>> {
        let mut i = 0;
        self.alloc[root.raw().min(self.alloc.len().saturating_sub(1))..]
            .iter()
            .take_while(move |e| {
                i += 1;
                let parent = e.parent();
                parent.raw() >= root.raw() || i == 1
            })
    }

    /// Truncate the allocation to the specified length.
    pub fn truncate(&mut self, len: usize) {
        self.alloc.truncate(len);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shader::Shader;

    #[derive(PartialEq, Clone, Copy)]
    pub struct TestShader;

    impl<'a> Shader<&'a ()> for TestShader {
        fn is_opaque(&self) -> bool {
            true
        }

        fn paint(&self, _canvas: &mut &'a (), _rect: Rect) {
            // Implement painting logic for the test shader.
        }
    }

    #[test]
    fn test_asset_creation() {
        let parent_id = Id::new(1);
        let rect = Rect::new(0., 0., 100., 100.);
        let shader = TestShader;
        let asset = Asset::new(parent_id, rect, shader);

        assert_eq!(asset.parent(), parent_id);
        assert_eq!(asset.rect(), rect);
    }

    #[test]
    fn test_alloc_push_and_get() {
        let mut alloc = Alloc::new();
        let parent_id = Id::new(1);
        let rect = Rect::new(0., 0., 100., 100.);
        let shader = TestShader;
        let asset = Asset::new(parent_id, rect, shader);

        let id = alloc.push(asset);
        assert_eq!(alloc.len(), 1);
        assert!(alloc.get(id).is_some());
    }

    #[test]
    fn test_alloc_insert() {
        let mut alloc = Alloc::with_capacity(2);
        let parent_id = Id::new(1);
        let rect = Rect::new(0., 0., 100., 100.);
        let shader = TestShader;
        let asset = Asset::new(parent_id, rect, shader);

        let id = alloc.push(asset);
        let new_rect = Rect::new(10., 10., 200., 200.);
        let new_asset = Asset::new(parent_id, new_rect, shader);
        alloc.set(id, new_asset);

        assert_eq!(alloc.get(id).unwrap().rect(), new_rect);
    }

    #[test]
    fn branch_iter() {
        let mut alloc = Alloc::new();

        alloc.push(Asset::new(Id::ROOT, Rect::UNBOUNDED, 1));
        alloc.push(Asset::new(Id::ROOT, Rect::UNBOUNDED, 1));
        alloc.push(Asset::new(Id::ROOT, Rect::UNBOUNDED, 1));

        let len = alloc.branch_iter(Id::ROOT).count();

        assert_eq!(len, alloc.len())
    }
}
