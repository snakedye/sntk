use std::marker::PhantomData;

use crate::style::Styleable;

use super::*;

/// Represents a widget that applies a mapping function (`f`) to its data
/// before passing it to an underlying [`Widget`].
pub struct Map<F, W> {
    /// Mapping function applied to the widget's data.
    f: F,
    /// Underlying widget to render the transformed data.
    widget: W,
}

pub struct Bind<T, U> {
    /// The data or field accessed by the lens.
    pub data: U,

    /// Phantom data to indicate the type relationship between `T` and `U`.
    _t: PhantomData<T>,
}

impl<T, U> Bind<T, U> {
    /// Creates a new lens with the provided data or field.
    pub fn new(data: U) -> Bind<T, U> {
        Self {
            data,
            _t: PhantomData,
        }
    }
    pub fn get(&self) -> U where U: Copy {
        self.data
    }
}

impl<T, U, R> AsRef<R> for Bind<T, U>
where
    R: ?Sized,
    U: AsRef<R>,
{
    fn as_ref(&self) -> &R {
        self.data.as_ref()
    }
}

impl<T, U, R> AsMut<R> for Bind<T, U>
where
    R: ?Sized,
    U: AsMut<R>,
{
    fn as_mut(&mut self) -> &mut R {
        self.data.as_mut()
    }
}

impl<T, U> Application for Bind<T, U>
where
    T: Application,
{
    type Message = T::Message;
    type Theme = T::Theme;
}

impl<F, W> Map<F, W> {
    pub fn new<T, U>(widget: W, f: F) -> Self
    where
        F: FnMut(&T) -> U,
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
    W: Widget<Bind<T, U>>,
    for<'a> F: FnMut(&'a T) -> U,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let mut lens = Bind::new((self.f)(data));
        self.widget.event(event, &mut cx.transmute(), &mut lens) | ChangeFlags::LISTEN
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        let lens = Bind::new((self.f)(data));
        self.widget.update(&mut cx.transmute(), &lens)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        let lens = Bind::new((self.f)(data));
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
