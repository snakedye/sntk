use std::ops::{Deref, DerefMut};

use crate::{
    alloc::{Alloc, Node},
    id::Id,
    rect::Rect,
    shader::Shader,
};

/// Represents damage information, indicating a region that needs to be updated or redrawn.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Damage {
    /// Identifier associated with the damage.
    id: Id,
    /// The damaged area.
    rect: Rect,
}

impl Damage {
    fn new(id: Id, rect: Rect) -> Self {
        Damage { id, rect }
    }
}

#[derive(Debug)]
/// A linear scene graph.
/// It is a collection of [`Node`]s, each with a unique [`Id`].
pub struct Scene<T> {
    /// Allocator for managing [`Shader`] in the scene.
    alloc: Alloc<T>,
    /// Vector of [`Damage`] areas in the scene.
    damage: Vec<Damage>,
}

impl<T> Scene<T> {
    pub fn new(alloc: Alloc<T>) -> Self {
        Self {
            alloc,
            damage: Vec::new(),
        }
    }
    /// Insert a [`Node`] into the scene.
    fn insert(&mut self, mut id: Id, node: Node<T>) -> (Id, Option<Damage>)
    where
        T: PartialEq,
    {
        let damage = if let Some(root) = self.alloc.get(node.parent()).and_then(|node| node.root) {
            let rect = node.rect();

            match self.alloc.get(id) {
                Some(t_node) => node.ne(t_node).then(|| {
                    self.alloc.insert(id, node);
                    Damage::new(root, self.alloc.get(root).unwrap().rect().merge(&rect))
                }),
                None => {
                    id = self.alloc.push(node);
                    Some(Damage::new(
                        root,
                        self.alloc.get(root).unwrap().rect().merge(&rect),
                    ))
                }
            }
        } else {
            match self.alloc.get(id) {
                Some(t_node) => {
                    let rect = t_node.rect().merge(&node.rect());

                    node.ne(t_node).then(|| {
                        self.alloc.insert(id, node);
                        Damage::new(id, rect)
                    })
                }
                None => {
                    let rect = node.rect();
                    id = self.alloc.push(node);
                    Some(Damage::new(id, rect))
                }
            }
        };

        (id, damage)
    }
    /// Check if a [`Node`] is dirty.
    fn is_dirty(&self, id: Id) -> bool {
        if let Some((damage_id, node)) = self.damage.last().map(|d| d.id).zip(self.alloc.get(id)) {
            if id.raw() > damage_id.raw() {
                return self.is_dirty(node.parent());
            } else if id == damage_id {
                return true;
            }
        }
        false
    }
    /// A reference to the [`Alloc`] backing the [`Scene`].
    pub fn alloc(&self) -> &Alloc<T> {
        &self.alloc
    }
    /// Create a [`SceneBuilder`].
    pub fn builder(&mut self) -> SceneBuilder<T> {
        SceneBuilder {
            index: Boc::Owned(0),
            parent: Id::ROOT,
            scene: self,
        }
    }
    fn clear_inner<C>(&self, id: Id, canvas: &mut C, rect: Rect)
    where
        T: Shader<C>,
    {
        if let Some((parent, id)) = self
            .alloc
            .get(id)
            .map(|e| e.parent())
            .and_then(|id| self.alloc.get(id).zip(Some(id)))
        {
            let shader = parent.as_ref();
            if !shader.is_opaque() && id.raw() > 0 {
                self.clear_inner(id, canvas, rect);
            }
            shader.clear(canvas, rect);
        }
    }
    /// Check if the scene has any damage.
    pub fn has_damage(&self) -> bool {
        !self.damage.is_empty()
    }
    /// Get an iterator over the damaged areas.
    pub fn damage(&self) -> impl Iterator<Item = Rect> + '_ {
        self.damage.iter().map(|d| d.rect)
    }
    /// Get a draining iterator over the damaged areas.
    pub fn drain_damage(&mut self) -> impl Iterator<Item = Rect> + '_ {
        self.damage.drain(0..).map(|d| d.rect)
    }
    /// Clear the damaged areas.
    pub fn clear<C>(&self, canvas: &mut C)
    where
        T: Shader<C>,
    {
        for damage in self.damage.iter() {
            self.clear_inner(damage.id, canvas, damage.rect)
        }
    }
    /// Paint the damaged areas.
    pub fn paint<C>(&self, canvas: &mut C)
    where
        T: Shader<C>,
    {
        for damage in self.damage.iter() {
            for node in self.alloc.branch_iter(damage.id) {
                node.as_ref().paint(canvas, node.rect());
            }
        }
    }
    /// Paint the entire scene.
    pub fn full_paint<C>(&self, canvas: &mut C)
    where
        T: Shader<C>,
    {
        for node in self.alloc.branch_iter(Id::ROOT) {
            node.as_ref().paint(canvas, node.rect());
        }
    }
}

/// Borrow on clone
#[derive(Debug)]
enum Boc<'a, T> {
    Owned(T),
    Borrowed(&'a mut T),
}

impl<'a, T> Boc<'a, T> {
    fn clone(&mut self) -> Boc<T> {
        Boc::Borrowed(self.deref_mut())
    }
    fn get(&self) -> T
    where
        T: Copy,
    {
        *self.deref()
    }
}

impl<'a, T> Deref for Boc<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Owned(t) => t,
            Self::Borrowed(t) => *t,
        }
    }
}

impl<'a, T> DerefMut for Boc<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::Owned(t) => t,
            Self::Borrowed(t) => *t,
        }
    }
}

#[derive(Debug)]
/// An helper type to build and replace [`Element`] of the [`Scene`].
pub struct SceneBuilder<'a, T> {
    parent: Id,
    index: Boc<'a, usize>,
    scene: &'a mut Scene<T>,
}

impl<'a, T> SceneBuilder<'a, T> {
    /// Get the current [`Id`] of the [`SceneBuilder`].
    pub fn current_id(&self) -> Id {
        Id::new(self.index.get())
    }
    pub fn fork_at<'c>(&'c mut self, parent: Id) -> SceneBuilder<'c, T>
    where
        'a: 'c,
    {
        SceneBuilder {
            parent,
            index: self.index.clone(),
            scene: self.scene,
        }
    }
    /// Fork the [`SceneBuilder`].
    pub fn fork<'c>(&'c mut self) -> SceneBuilder<'c, T>
    where
        'a: 'c,
    {
        SceneBuilder {
            parent: Id::new(self.index.saturating_sub(1)),
            index: self.index.clone(),
            scene: self.scene,
        }
    }
    /// Mark the parent [`Element`] as root of the group.
    pub fn group<'c>(&'c mut self) -> SceneBuilder<'c, T>
    where
        'a: 'c,
    {
        let scene_builder = self.fork();
        if let Some(parent) = scene_builder
            .scene
            .alloc
            .get_mut(scene_builder.parent)
            .filter(|node| node.root.is_none())
        {
            parent.root = Some(scene_builder.parent);
        }
        scene_builder
    }
    pub fn map<'c, F, U>(&'c mut self, f: F) -> U
    where
        'a: 'c,
        F: FnOnce(SceneBuilder<'c, T>) -> U,
    {
        let sb = SceneBuilder {
            parent: Id::new(self.index.saturating_sub(1)),
            index: self.index.clone(),
            scene: self.scene,
        };
        f(sb)
    }
    /// Push a new [`Element`] to the [`Scene`].
    pub fn push(&mut self, rect: Rect, texture: T) -> Id
    where
        T: PartialEq,
    {
        let id = self.current_id();
        let mut node = Node::new(self.parent, rect.ceil(), texture);
        if let Some(parent) = self.scene.alloc.get(self.parent) {
            node.root = parent.root;
        }
        let (id, damage) = self.scene.insert(id, node);
        if let Some(damage) =
            damage.filter(|d| !self.scene.is_dirty(id) && d.rect != Rect::default())
        {
            self.scene.damage.push(damage);
        }
        *self.index += 1;
        id
    }
    /// Scan the rest of the scene to damage the remaining [`Node`]s.
    pub fn finish(mut self)
    where
        T: Default + PartialEq + std::fmt::Debug,
    {
        let index = *self.index;
        let len = self.alloc().len();

        for id in (index..len).map(|i| Id::new(i)) {
            let node = self.scene.alloc.get(id).unwrap();
            self.parent = node.parent();
            self.push(node.rect(), T::default());
        }
    }
}

impl<T> Deref for SceneBuilder<'_, T> {
    type Target = Scene<T>;

    fn deref(&self) -> &Self::Target {
        self.scene
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_tree() {
        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut scene_builder = scene.builder();

        scene_builder.push(Rect::UNBOUNDED, 0);
        scene_builder.push(Rect::UNBOUNDED, 21);
        let mut builder_a = SceneBuilder::fork_at(&mut scene_builder, Id::new(1));
        builder_a.push(Rect::UNBOUNDED, 2);
        builder_a.push(Rect::UNBOUNDED, 3);
        scene_builder.push(Rect::UNBOUNDED, 4);

        assert_eq!(
            Some(Id::new(1)),
            scene.alloc.get(Id::new(3)).map(|e| e.parent())
        );

        assert_eq!(
            Some(&21),
            scene
                .alloc
                .get(Id::new(3))
                .and_then(|e| scene.alloc.get(e.parent()))
                .map(|e| e.as_ref())
        );
    }

    #[test]
    fn scene_damage() {
        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut scene_builder = scene.builder();

        for i in 0..4 {
            scene_builder.push(Rect::UNBOUNDED, i);
        }
        let mut builder_a = scene_builder.fork_at(Id::new(3));
        builder_a.push(Rect::UNBOUNDED, 4);

        scene.damage.clear();
        let mut scene_builder = scene.builder();

        scene_builder.push(Rect::UNBOUNDED, 0);
        scene_builder.push(Rect::UNBOUNDED, 1);
        scene_builder.push(Rect::UNBOUNDED, 2);
        scene_builder.push(Rect::UNBOUNDED, 1);
        scene_builder.push(Rect::UNBOUNDED, 5);

        assert_eq!(Id::new(3), scene.damage[0].id);
        assert_eq!(Id::new(4), scene.damage[1].id);
    }

    #[test]
    fn scene_rect_damage() {
        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut scene_builder = scene.builder();

        let test_rect = Rect::new(0., 0., 100., 100.);

        for i in 0..4 {
            scene_builder.push(Rect::default(), i);
        }

        let mut scene_builder = scene.builder();

        for i in 0..4 {
            scene_builder.push(test_rect, i);
        }

        let rect = scene.damage().next().unwrap().clone();

        assert_eq!(rect, test_rect)
    }

    #[test]
    fn iter_branch() {
        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut scene_builder = scene.builder();

        for i in 0..4 {
            scene_builder.push(Rect::UNBOUNDED, i);
        }
        let mut builder_a = scene_builder.fork_at(Id::new(3));
        for i in 0..3 {
            builder_a.push(Rect::UNBOUNDED, i);
        }
        for i in 0..2 {
            scene_builder.push(Rect::UNBOUNDED, i);
        }

        let count = scene.alloc.branch_iter(Id::new(3)).count();

        assert_eq!(4, count);
    }

    #[test]
    fn scene_is_dirty_nested() {
        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut scene_builder = scene.builder();

        for i in 0..4 {
            scene_builder.push(Rect::UNBOUNDED, i);
        }
        let mut builder_a = scene_builder.fork_at(Id::new(3));
        builder_a.push(Rect::UNBOUNDED, 2);
        scene_builder.push(Rect::UNBOUNDED, 5);

        let mut scene_builder = scene.builder();

        scene_builder.push(Rect::UNBOUNDED, 0);
        scene_builder.push(Rect::UNBOUNDED, 1);
        scene_builder.push(Rect::UNBOUNDED, 2);
        scene_builder.push(Rect::UNBOUNDED, 5);

        let id = Id::new(4);

        assert_eq!(true, scene.is_dirty(id));
    }

    #[test]
    fn scene_builder_map() {
        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut scene_builder = scene.builder();
        for i in 0..5 {
            scene_builder.push(Rect::UNBOUNDED, i);
            scene_builder.map(|mut builder| {
                for j in 1..5 {
                    builder.push(Rect::UNBOUNDED, j);
                }
            });
        }

        assert_eq!(scene.alloc().iter().count(), 25);
    }

    #[test]
    fn group() {
        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);

        let rect = Rect::new(0., 0., 1000., 1000.);

        let mut scene_builder = scene.builder();

        scene_builder.push(Rect::new(0., 0., 2000., 2000.), i32::MAX);
        scene_builder.push(rect, i32::MIN);
        let mut group = scene_builder.group();

        for i in 0..5 {
            group.push(rect, i);
        }

        scene.drain_damage().count();

        scene_builder = scene.builder();

        scene_builder.push(Rect::new(0., 0., 2000., 2000.), i32::MAX);
        scene_builder.push(rect, i32::MIN);
        let mut group = scene_builder.group();

        for i in 0..6 {
            group.push(rect, i);
        }

        assert_eq!(scene.damage[0].id, Id::new(1));
        assert_eq!(scene.damage.len(), 1)
    }

    #[test]
    fn group_no_damage() {
        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);

        let rect = Rect::new(0., 0., 100., 100.);

        let mut scene_builder = scene.builder();

        scene_builder.push(Rect::UNBOUNDED, i32::MAX);
        scene_builder.push(rect, i32::MIN);
        let mut group = scene_builder.group();

        for i in 0..5 {
            group.push(rect, i);
        }

        scene.drain_damage().count();

        scene_builder = scene.builder();

        scene_builder.push(Rect::UNBOUNDED, i32::MAX);
        scene_builder.push(rect, i32::MIN);
        let mut group = scene_builder.group();

        for i in 0..5 {
            group.push(rect, i);
        }

        assert_eq!(scene.damage.len(), 0)
    }

    #[test]
    fn scene_is_dirty_multiple() {
        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut scene_builder = scene.builder();

        for i in 0..5 {
            scene_builder.push(Rect::UNBOUNDED, i);
        }

        scene.damage.clear();
        let mut scene_builder = scene.builder();

        for i in 0..3 {
            scene_builder.push(Rect::UNBOUNDED, i);
        }
        for _ in 3..5 {
            scene_builder.push(Rect::UNBOUNDED, 1);
        }

        assert_eq!(scene.damage.len(), 2);
    }
}
