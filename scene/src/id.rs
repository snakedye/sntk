/// A unique identifier for a node in the tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Id(usize);

impl Id {
    pub const ROOT: Self = Id(0);

    pub(crate) const fn new(id: usize) -> Self {
        Id(id)
    }
    pub(crate) const fn raw(self) -> usize {
        self.0
    }
}
