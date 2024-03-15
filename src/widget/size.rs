use super::*;

fn max(a: Size, b: Size) -> Size {
    Size::new(a.w.max(b.w), a.h.max(b.h))
}

/// Widget ensuring a minimum size constraint for its underlying widget.
pub struct MinSize<W> {
    /// Underlying widget to which the minimum size constraint is applied.
    widget: Pod<W>,
    /// Offset for positioning the widget within its layout.
    offset: Vec2D,
    /// Alignment of the widget within its layout.
    alignment: Vec2D<Alignment>,
    /// Minimum size constraint for the widget.
    size: Size<Option<Unit>>,
}

/// Widget ensuring a maximum size constraint for its underlying widget.
pub struct MaxSize<W> {
    /// Underlying widget to which the maximum size constraint is applied.
    widget: Pod<W>,
    /// Offset for positioning the widget within its layout.
    offset: Vec2D,
    /// Alignment of the widget within its layout.
    // alignment: Vec2D<Alignment>,
    /// Maximum size constraint for the widget.
    size: Size<Option<Unit>>,
}

/// Widget with a fixed size constraint for its underlying widget.
pub struct FixedSize<W> {
    /// Underlying widget to which the fixed size constraint is applied.
    widget: Pod<W>,
    /// Offset for positioning the widget within its layout.
    offset: Vec2D,
    /// Alignment of the widget within its layout.
    alignment: Vec2D<Alignment>,
    /// Fixed size constraint for the widget.
    size: Size<Option<Unit>>,
}

impl<W> MinSize<W> {
    /// Creates a new `MinSize` widget with the provided underlying widget.
    pub fn new(widget: W) -> Self {
        Self {
            widget: Pod::new(widget),
            offset: Default::default(),
            alignment: Default::default(),
            size: Default::default(),
        }
    }

    /// Sets the horizontal alignment of the widget within the box.
    pub fn x_align(mut self, alignment: Alignment) -> Self {
        self.alignment.x = alignment;
        self
    }

    /// Sets the vertical alignment of the widget within the box.
    pub fn y_align(mut self, alignment: Alignment) -> Self {
        self.alignment.y = alignment;
        self
    }

    /// Sets the minimum width for the widget.
    pub fn with_width(mut self, width: Unit) -> Self {
        self.size.w = Some(width);
        self
    }

    /// Sets the minimum height for the widget.
    pub fn with_height(mut self, height: Unit) -> Self {
        self.size.h = Some(height);
        self
    }

    /// Sets the minimum size for the widget.
    pub fn with_size(mut self, width: Option<Unit>, height: Option<Unit>) -> Self {
        self.size = Size::new(width, height);
        self
    }
}

impl<T, W> Widget<T> for MinSize<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let event = event
            .pointer()
            .map(|(point, pointer)| Event::Pointer(point - self.offset, pointer))
            .unwrap_or(*event);
        self.widget.event(&event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.widget.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.widget.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let size = Size::new(
            self.size
                .w
                .map(|u| u.to_absolute(bc.min.w))
                .unwrap_or(bc.min.w),
            self.size
                .h
                .map(|u| u.to_absolute(bc.min.h))
                .unwrap_or(bc.min.h),
        );
        let bc = bc.with_min(size.w, size.h);
        let widget_size = self.widget.layout(&bc, cx);
        self.offset = Vec2D::new(
            self.alignment.x.offset(bc.max.w, widget_size.w),
            self.alignment.y.offset(bc.max.h, widget_size.h),
        );
        max(widget_size, bc.max)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget
            .paint(&rect.translate(self.offset).crop(rect), scene)
    }
}

impl<W> MaxSize<W> {
    /// Creates a new `MaxSize` widget with the provided underlying widget.
    pub fn new(widget: W) -> Self {
        Self {
            widget: Pod::new(widget),
            offset: Default::default(),
            // alignment: Default::default(),
            size: Default::default(),
        }
    }

    // /// Sets the horizontal alignment of the widget within the box.
    // pub fn x_align(mut self, alignment: Alignment) -> Self {
    //     self.alignment.x = alignment;
    //     self
    // }

    // /// Sets the vertical alignment of the widget within the box.
    // pub fn y_align(mut self, alignment: Alignment) -> Self {
    //     self.alignment.y = alignment;
    //     self
    // }

    /// Sets the maximum width for the widget.
    pub fn with_width(mut self, width: Unit) -> Self {
        self.size.w = Some(width);
        self
    }

    /// Sets the maximum height for the widget.
    pub fn with_height(mut self, height: Unit) -> Self {
        self.size.h = Some(height);
        self
    }

    /// Sets the maximum size for the widget.
    pub fn with_size(mut self, width: Option<Unit>, height: Option<Unit>) -> Self {
        self.size = Size::new(width, height);
        self
    }
}

impl<T, W> Widget<T> for MaxSize<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let event = event
            .pointer()
            .map(|(point, pointer)| Event::Pointer(point - self.offset, pointer))
            .unwrap_or(*event);
        self.widget.event(&event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.widget.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.widget.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let size = Size::new(
            self.size
                .w
                .map(|u| u.to_absolute(bc.max.w))
                .unwrap_or(bc.max.w),
            self.size
                .h
                .map(|u| u.to_absolute(bc.max.h))
                .unwrap_or(bc.max.h),
        );
        let bc = bc.with_max(size.w, size.h);
        let widget_size = self.widget.layout(&bc, cx);
        // self.offset = match self.alignment {
        //     Alignment::Start => Vec2D::new(0., 0.),
        //     Alignment::Center => Vec2D::new(
        //         (bc.max.w - widget_size.w) / 2.,
        //         (bc.max.h - widget_size.h) / 2.,
        //     ),
        //     Alignment::End => Vec2D::new(bc.max.w - widget_size.w, bc.max.h - widget_size.h),
        // };
        widget_size
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget
            .paint(&rect.translate(self.offset).crop(rect), scene)
    }
}

impl<W> FixedSize<W> {
    /// Creates a new `FixedSize` widget with the provided underlying widget.
    pub fn new(widget: W) -> Self {
        Self {
            widget: Pod::new(widget),
            offset: Default::default(),
            alignment: Default::default(),
            size: Default::default(),
        }
    }

    /// Sets the horizontal alignment of the widget within the box.
    pub fn x_align(mut self, alignment: Alignment) -> Self {
        self.alignment.x = alignment;
        self
    }

    /// Sets the vertical alignment of the widget within the box.
    pub fn y_align(mut self, alignment: Alignment) -> Self {
        self.alignment.y = alignment;
        self
    }

    /// Sets the fixed width for the widget.
    pub fn with_width(mut self, width: Unit) -> Self {
        self.size.w = Some(width);
        self
    }

    /// Sets the fixed height for the widget.
    pub fn with_height(mut self, height: Unit) -> Self {
        self.size.h = Some(height);
        self
    }

    /// Sets the fixed size for the widget.
    pub fn with_size(mut self, width: Option<Unit>, height: Option<Unit>) -> Self {
        self.size = Size::new(width, height);
        self
    }
}

impl<T, W> Widget<T> for FixedSize<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let event = event
            .pointer()
            .map(|(point, pointer)| Event::Pointer(point - self.offset, pointer))
            .unwrap_or(*event);
        self.widget.event(&event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.widget.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.widget.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let size = Size::new(
            self.size
                .w
                .map(|u| u.to_absolute(bc.max.w))
                .unwrap_or(bc.max.w),
            self.size
                .h
                .map(|u| u.to_absolute(bc.max.h))
                .unwrap_or(bc.max.h),
        );
        let bc = BoxConstraints::tight(size.w, size.h);
        let widget_size = self.widget.layout(&bc, cx);
        self.offset = Vec2D::new(
            self.alignment.x.offset(bc.max.w, widget_size.w),
            self.alignment.y.offset(bc.max.h, widget_size.h),
        );
        max(widget_size, bc.max)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget
            .paint(&rect.translate(self.offset).crop(rect), scene)
    }
}
