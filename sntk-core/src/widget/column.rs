use super::*;

/// Represents a vertical column layout with left and right content.
/// Column layout for arranging widgets horizontally.
pub struct Column<A, B> {
    /// Total number of elements in the column.
    len: usize,
    /// Content on the left side of the column.
    left: A,
    /// Content on the right side of the column.
    right: B,
    /// Horizontal offset for rendering the column.
    x_offset: f32,
}

impl<T, A, B> Column<Pod<T, A>, Pod<T, B>>
where
    T: Application,
    A: Widget<T>,
    B: Widget<T>,
{
    /// Creates a new column layout with two widgets.
    pub fn new(left: A, right: B) -> Self {
        Self {
            len: 2,
            left: Pod::new(left),
            right: Pod::new(right),
            x_offset: 0.,
        }
    }
    /// Adds a new column.
    pub fn push<C>(self, right: C) -> Column<Self, Pod<T, C>>
    where
        C: Widget<T>,
    {
        Column {
            len: self.len + 1,
            left: self,
            right: Pod::new(right),
            x_offset: 0.,
        }
    }
}

impl<T, A, B> Widget<T> for Column<A, B>
where
    T: Application,
    A: Widget<T>,
    B: Widget<T>,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let event_right = event
            .pointer()
            .map(|(point, pointer)| Event::Pointer(point - Vec2D::new(self.x_offset, 0.), pointer))
            .unwrap_or(*event);
        self.left.event(event, cx, data) | self.right.event(&event_right, cx, data)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.left.update(flags, cx, data) | self.right.update(flags, cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.left.lifecycle(event, idents, cx, data) | self.right.lifecycle(event, idents, cx, data)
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
