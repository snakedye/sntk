use crate::{lens::Lens, style::Styleable};

use super::*;

/// Represents a widget that applies a mapping function (`f`) to its data
/// before passing it to an underlying [`Widget`].
pub struct Map<F, W> {
    /// Mapping function applied to the widget's data.
    f: F,
    /// Underlying widget to render the transformed data.
    widget: W,
}

impl<F, W> Map<F, W> {
    pub fn new<T, U>(widget: W, f: F) -> Self
    where
        F: FnMut(&mut T) -> U,
    {
        Self { f, widget }
    }
}

impl<F, W: Styleable> Styleable for Map<F, W> {
    type Style<'a> = W::Style<'a>;
    fn id(&self) -> &'static str {
        self.widget.id()
    }
    fn is_node(&self) -> bool {
        self.widget.is_node()
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {
        self.widget.style(style)
    }
}

impl<T, F, U, W> Widget<T> for Map<F, W>
where
    T: Application,
    W: Widget<Lens<T, U>>,
    for<'a> F: FnMut(&'a mut T) -> U,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let mut lens = Lens::new((self.f)(data));
        self.widget.event(event, &mut cx.transmute(), &mut lens)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let mut lens = Lens::new((self.f)(data));
        self.widget.update(flags, &mut cx.transmute(), &mut lens)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let mut lens = Lens::new((self.f)(data));
        self.widget
            .lifecycle(event, idents, &mut cx.transmute(), &mut lens)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, &mut cx.transmute())
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
