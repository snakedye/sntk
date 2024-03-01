use super::*;

/// Represents a horizontal row layout with top and bottom content.
pub struct Row<A, B> {
    wrap: bool,
    /// Total number of elements in the row.
    len: usize,
    /// Content at the top of the row.
    top: Pod<A>,
    /// Content at the bottom of the row.
    bottom: Pod<B>,
    /// Vertical offset for rendering the row.
    y_offset: f32,
}

impl<A, B> Row<A, B> {
    /// Creates a new row layout with two widgets.
    pub fn new(top: A, bottom: B) -> Self {
        Self {
            len: 2,
            top: Pod::new(top),
            bottom: Pod::new(bottom),
            wrap: false,
            y_offset: 0.,
        }
    }
    /// Adds a new row.
    pub fn row<C>(mut self, bottom: C) -> Row<Self, C> {
        self.wrap = true;
        Row {
            len: self.len + 1,
            wrap: false,
            top: Pod::new(self),
            bottom: Pod::new(bottom),
            y_offset: 0.,
        }
    }
    /// Adds a new row.
    pub fn rev_row<C>(mut self, top: C) -> Row<C, Self> {
        self.wrap = true;
        Row {
            len: self.len + 1,
            wrap: false,
            top: Pod::new(top),
            bottom: Pod::new(self),
            y_offset: 0.,
        }
    }
}

impl<T, A, B> Widget<T> for Row<A, B>
where
    A: Widget<T>,
    B: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let event_bottom = event
            .pointer()
            .map(|(point, pointer)| Event::Pointer(point - Vec2D::new(0., self.y_offset), pointer))
            .unwrap_or(*event);
        self.top.event(event, cx, data) | self.bottom.event(&event_bottom, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.top.update(cx, data) | self.bottom.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        if self.len == 2 {
            self.top
                .lifecycle(event, &idents.push_element("top"), cx, data)
                | self.bottom.lifecycle(event, idents, cx, data)
        } else if self.wrap == false {
            self.top.lifecycle(event, &idents, cx, data)
                | self
                    .bottom
                    .lifecycle(event, &idents.push_element("bottom"), cx, data)
        } else {
            self.top.lifecycle(event, idents, cx, data)
                | self.bottom.lifecycle(event, idents, cx, data)
        }
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let ref_height = bc.max.h / self.len as f32;

        let asize = self
            .top
            .layout(&bc.with_max(bc.max.w, bc.max.h - ref_height), cx);

        self.y_offset = asize.h;

        let bsize = self
            .bottom
            .layout(&bc.with_max(bc.max.w.max(asize.w), bc.max.h - asize.h), cx);

        Size::new(asize.w.max(bsize.w), asize.h + bsize.h)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.top.paint(rect, scene);
        self.bottom.paint(
            &rect.translate(Vec2D::new(0., self.y_offset)).crop(rect),
            scene,
        )
    }
}
