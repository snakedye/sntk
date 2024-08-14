use super::*;

/// An helper struct for creating a table layout.
pub struct RowTable<I> {
    iter: I,
}

impl<I> RowTable<I> {
    pub fn new(iter: I) -> Self {
        Self { iter }
    }
}

impl<I> RowTable<I> {
    pub fn lifecycle<'a, T, W>(
        self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags
    where
        W: Widget<T> + 'a,
        I: Iterator<Item = &'a mut W>,
    {
        let mut i = 0;
        let mut acc = ChangeFlags::empty();
        let mut iter = self.iter.peekable();
        while let Some(w) = iter.next() {
            // Set the idents for the current widget
            let idents = if i == 0 && iter.peek().is_none() {
                idents.push_element("single")
            } else if i == 0 {
                idents.push_element("top")
            } else if iter.peek().is_none() {
                idents.push_element("bottom")
            } else {
                idents.push_element("center")
            };
            // Increment the index
            i += 1;
            // Accumulate the change flags
            acc |= w.lifecycle(event, &idents, cx, data)
        }
        acc
    }
    pub fn layout<'a, T, W>(self, len: usize, bc: &BoxConstraints, cx: &mut Context<T>) -> Size
    where
        W: Widget<T> + 'a,
        I: Iterator<Item = &'a mut Positioner<W>>,
    {
        let (mut w, mut h) = (0_f32, 0_f32);
        self.iter.enumerate().fold(bc.max, |acc, (i, widget)| {
            // Insert the offset for the current widget
            widget.offset = Vec2D::new(0., bc.max.h - acc.h);

            // Calculate the height of the current widget
            let height = acc.h / (len - i) as f32;
            let size = widget.layout(&bc.with_max(acc.w, height), cx);

            w = w.max(size.w);
            h += size.h;

            Size::new(acc.w, acc.h - size.h)
        });
        Size::new(w, h)
    }
}

/// An helper struct for creating a table layout.
pub struct ColumnTable<I> {
    iter: I,
}

impl<I> ColumnTable<I> {
    pub fn new(iter: I) -> Self {
        Self { iter }
    }
}

impl<I> ColumnTable<I> {
    pub fn lifecycle<'a, T, W>(
        self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags
    where
        W: Widget<T> + 'a,
        I: Iterator<Item = &'a mut W>,
    {
        let mut i = 0;
        let mut acc = ChangeFlags::empty();
        let mut iter = self.iter.peekable();
        while let Some(w) = iter.next() {
            // Set the idents for the current widget
            let idents = if i == 0 && iter.peek().is_none() {
                idents.push_element("single")
            } else if i == 0 {
                idents.push_element("left")
            } else if iter.peek().is_none() {
                idents.push_element("right")
            } else {
                idents.push_element("center")
            };
            // Increment the index
            i += 1;
            // Accumulate the change flags
            acc |= w.lifecycle(event, &idents, cx, data)
        }
        acc
    }
    pub fn layout<'a, T, W>(self, len: usize, bc: &BoxConstraints, cx: &mut Context<T>) -> Size
    where
        W: Widget<T> + 'a,
        I: Iterator<Item = &'a mut Positioner<W>>,
    {
        let (mut w, mut h) = (0_f32, 0_f32);
        self.iter.enumerate().fold(bc.max, |acc, (i, widget)| {
            // Insert the offset for the current widget
            widget.offset = Vec2D::new(bc.max.w - acc.w, 0.);

            // Calculate the height of the current widget
            let width = acc.w / (len - i) as f32;
            let size = widget.layout(&bc.with_max(width, acc.h), cx);

            w += size.w;
            h = h.max(size.h);

            Size::new(acc.w - size.w, acc.h)
        });
        Size::new(w, h)
    }
}

/// A helper struct to position a widget at a specific offset.
pub struct Positioner<W> {
    offset: Vec2D,
    widget: Pod<W>,
}

impl<W> Positioner<W> {
    pub fn new(widget: W) -> Self {
        Self {
            offset: Vec2D::default(),
            widget: Pod::new(widget),
        }
    }
}

impl<T, W> Widget<T> for Positioner<W>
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
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(&rect.translate(self.offset), scene)
    }
}
