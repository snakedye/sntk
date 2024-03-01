use crate::style::identity::Ident;

use super::*;

/// Represents a vertical column layout with left and right content.
/// Column layout for arranging widgets horizontally.
pub struct Column<A, B> {
    wrap: bool,
    /// Total number of elements in the column.
    len: usize,
    /// Content on the left side of the column.
    left: Pod<A>,
    /// Content on the right side of the column.
    right: Pod<B>,
    /// Horizontal offset for rendering the column.
    x_offset: f32,
}

impl<A, B> Column<A, B> {
    /// Creates a new column layout with two widgets.
    pub fn new(left: A, right: B) -> Self {
        Self {
            len: 2,
            left: Pod::new(left),
            right: Pod::new(right),
            wrap: false,
            x_offset: 0.,
        }
    }
    /// Adds a new column.
    pub fn column<C>(mut self, right: C) -> Column<Self, C> {
        self.wrap = true;
        Column {
            wrap: false,
            len: self.len + 1,
            left: Pod::new(self),
            right: Pod::new(right),
            x_offset: 0.,
        }
    }
    /// Adds a new column.
    pub fn rev_column<C>(mut self, left: C) -> Column<C, Self> {
        self.wrap = true;
        Column {
            wrap: false,
            len: self.len + 1,
            left: Pod::new(left),
            right: Pod::new(self),
            x_offset: 0.,
        }
    }
}

impl<T, A, B> Widget<T> for Column<A, B>
where
    A: Widget<T>,
    B: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let event_right = event
            .pointer()
            .map(|(point, pointer)| Event::Pointer(point - Vec2D::new(self.x_offset, 0.), pointer))
            .unwrap_or(*event);
        self.left.event(event, cx, data) | self.right.event(&event_right, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.left.update(cx, data) | self.right.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        if self.len == 2 {
            self.left
                .lifecycle(event, &idents.push_element("left"), cx, data)
                | self.right.lifecycle(event, idents, cx, data)
        } else if self.wrap == false {
            self.left.lifecycle(event, &idents, cx, data)
                | self
                    .right
                    .lifecycle(event, &idents.push_element("right"), cx, data)
        } else {
            self.left.lifecycle(event, idents, cx, data)
                | self.right.lifecycle(event, idents, cx, data)
        }
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let ref_width = bc.max.w / self.len as f32;

        let asize = self
            .left
            .layout(&bc.with_max(bc.max.w - ref_width, bc.max.h), cx);

        self.x_offset = asize.w;

        let bsize = self
            .right
            .layout(&bc.with_max(bc.max.w - asize.w, bc.max.h.max(asize.h)), cx);

        Size::new(asize.w + bsize.w, asize.h.max(bsize.h))
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.left.paint(rect, scene);
        // Ajust Rect for offset
        self.right.paint(
            &rect.translate(Vec2D::new(self.x_offset, 0.)).crop(rect),
            scene,
        )
    }
}
