use crate::{lens::Data, style::Styleable};

use super::*;

/// Represents a widget that applies a mapping function (`f`) to its data
/// before passing it to an underlying [`Widget`].
pub struct OwnedMap<F, W> {
    /// Mapping function applied to the widget's data.
    f: F,
    /// Underlying widget to render the transformed data.
    widget: W,
}

impl<F, W> OwnedMap<F, W> {
    pub fn new<T, U>(widget: W, f: F) -> Self
    where
        F: FnMut(&T) -> U,
    {
        Self { f, widget }
    }
}

impl<F, W: Styleable> Styleable for OwnedMap<F, W> {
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

impl<T, F, U, W> Widget<T> for OwnedMap<F, W>
where
    T: Application,
    W: Widget<Data<T, U>>,
    for<'a> F: FnMut(&'a T) -> U,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let mut lens = Data::new((self.f)(data));
        self.widget.event(event, &mut cx.transmute(), &mut lens) | ChangeFlags::LISTEN
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        let lens = Data::new((self.f)(data));
        self.widget.update(&mut cx.transmute(), &lens)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        let lens = Data::new((self.f)(data));
        self.widget
            .lifecycle(event, idents, &mut cx.transmute(), &lens)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, &mut cx.transmute())
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
