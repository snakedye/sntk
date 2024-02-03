use crate::{
    lens::{Data, Lens},
    style::Styleable,
};

use super::*;

/// Represents a widget that applies a mapping function (`f`) to its data
/// before passing it to an underlying [`Widget`].
pub struct Map<L, W> {
    /// Mapping function applied to the widget's data.
    f: L,
    /// Underlying widget to render the transformed data.
    widget: W,
}

impl<F, W> Map<F, W> {
    pub fn new<T>(widget: W, f: F) -> Self
    where
        F: Lens<T>,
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

impl<T, L, U, W> Widget<T> for Map<L, W>
where
    T: Application,
    L: Lens<T, Output = U>,
    for<'a> W: Widget<Data<T, &'a U>> + Widget<Data<T, &'a mut U>>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let mut lens = Data::new(self.f.as_mut(data));
        self.widget.event(event, &mut cx.transmute(), &mut lens) | ChangeFlags::LISTEN
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        let lens = Data::new(self.f.as_ref(data));
        self.widget.update(&mut cx.transmute(), &lens)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        let lens = Data::new(self.f.as_ref(data));
        self.widget
            .lifecycle(event, idents, &mut cx.transmute(), &lens)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget
            .layout(bc, &mut cx.transmute::<Data<T, &'_ U>>())
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        Widget::<Data<T, &'_ U>>::paint(&self.widget, rect, scene)
    }
}
