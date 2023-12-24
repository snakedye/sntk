use super::*;

pub struct Padding<W> {
    widget: W,
    padding: [f32; 4],
}

impl<W> Padding<W> {
    pub fn new(widget: W) -> Padding<W> {
        Self {
            widget,
            padding: [0.; 4],
        }
    }
    pub fn padding(mut self, padding: [f32; 4]) -> Self {
        self.padding = padding;
        self
    }
}

impl<T, W> Widget<T> for Padding<W>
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
        let [top, right, bottom, left] = self.padding;
        let event = event
            .pointer()
            .map(|(point, pointer)| {
                Event::Pointer(point - Vec2D::new(left + right, top + bottom), pointer)
            })
            .unwrap_or(*event);
        self.widget.event(&event, cx, data)
        // match event {
        //     Event::Pointer(point, pointer) => self.widget.event(
        //         &Event::Pointer(*point - Vec2D::new(left, top), *pointer),
        //         cx,
        //         data,
        //     ),
        //     _ => self.widget.event(event, cx, data),
        // }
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
        let [top, right, bottom, left] = self.padding;
        let Size { w, h } = self.widget.layout(&bc.crop(right + left, top + bottom), cx);
        Size::new(w + left + right, h + top + bottom)
    }
    fn paint(&self, Rect { x, y, w, h }: &Rect, cx: &mut Context<T>, scene: &mut Scene) {
        let [top, right, bottom, left] = self.padding;
        let rect = Rect::new(x + left, y + top, w - left - right, h - top - bottom);
        self.widget.paint(&rect, cx, scene)
    }
}
