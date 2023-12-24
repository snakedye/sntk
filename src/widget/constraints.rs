use super::*;

#[derive(Debug, PartialEq, Eq, Default)]
pub enum Alignment {
    Start,
    #[default]
    Center,
    End,
}

fn max(a: Size, b: Size) -> Size {
    Size::new(a.w.max(b.w), a.h.max(b.h))
}

/// Wrapper struct imposing a minimum size constraint on a wrapped widget.
pub struct MinSize<W> {
    widget: W,
    offset: Vec2D,
    alignment: Alignment,
    size: Size<Option<Unit>>,
}

impl<W> MinSize<W> {
    pub fn new(widget: W) -> Self {
        Self {
            widget,
            offset: Default::default(),
            alignment: Default::default(),
            size: Default::default(),
        }
    }
}

impl<T, W> Widget<T> for MinSize<W>
where
    T: Application,
    W: Widget<T>,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.widget.event(event, cx, data)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.widget.update(flags, cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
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
        let min_size = self.widget.layout(&bc.with_min(size.w, size.h), cx);
        self.offset = match self.alignment {
            Alignment::Start => Vec2D::new(0., 0.),
            Alignment::Center => Vec2D::new((size.w - min_size.w) / 2., (size.h - min_size.h) / 2.),
            Alignment::End => Vec2D::new(size.w - min_size.w, size.h - min_size.h),
        };
        max(min_size, size)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget
            .paint(&rect.translate(self.offset).crop(rect), scene)
    }
}

/// Wrapper struct imposing a maximum size constraint on a wrapped widget.
pub struct MaxSize<W> {
    widget: W,
    offset: Vec2D,
    alignment: Alignment,
    size: Size<Option<Unit>>,
}

impl<W> MaxSize<W> {
    pub fn new(widget: W) -> Self {
        Self {
            widget,
            offset: Default::default(),
            alignment: Default::default(),
            size: Default::default(),
        }
    }
}

impl<T, W> Widget<T> for MaxSize<W>
where
    T: Application,
    W: Widget<T>,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.widget.event(event, cx, data)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.widget.update(flags, cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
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
        let max_size = self.widget.layout(&bc.with_max(size.w, size.h), cx);
        self.offset = match self.alignment {
            Alignment::Start => Vec2D::new(0., 0.),
            Alignment::Center => Vec2D::new((size.w - max_size.w) / 2., (size.h - max_size.h) / 2.),
            Alignment::End => Vec2D::new(size.w - max_size.w, size.h - max_size.h),
        };
        max(max_size, size)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget
            .paint(&rect.translate(self.offset).crop(rect), scene)
    }
}

/// Wrapper struct imposing a fixed size constraint on a wrapped widget.
pub struct FixedSize<W> {
    widget: W,
    offset: Vec2D,
    alignment: Alignment,
    size: Size<Option<Unit>>,
}

impl<W> FixedSize<W> {
    pub fn new(widget: W) -> Self {
        Self {
            widget,
            offset: Default::default(),
            alignment: Default::default(),
            size: Default::default(),
        }
    }
}

impl<T, W> Widget<T> for FixedSize<W>
where
    T: Application,
    W: Widget<T>,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.widget.event(event, cx, data)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.widget.update(flags, cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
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
        let fixed_size = self
            .widget
            .layout(&BoxConstraints::tight(size.w, size.h), cx);
        self.offset = match self.alignment {
            Alignment::Start => Vec2D::new(0., 0.),
            Alignment::Center => {
                Vec2D::new((size.w - fixed_size.w) / 2., (size.h - fixed_size.h) / 2.)
            }
            Alignment::End => Vec2D::new(size.w - fixed_size.w, size.h - fixed_size.h),
        };
        max(fixed_size, size)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget
            .paint(&rect.translate(self.offset).crop(rect), scene)
    }
}
