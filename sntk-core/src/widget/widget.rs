use std::any::type_name;

use super::*;

pub trait Application {
    type Flags: bitflags::Flags + Clone + Copy;
    type StyleSheet;
}

pub trait Widget<T: Application> {
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> Flags<T::Flags>;
    fn update(&mut self, flags: &T::Flags, cx: &mut Context<T>, data: &mut T) -> Flags<T::Flags>;
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<T::Flags>;
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size;
    fn paint(&self, rect: &Rect, cx: &mut Context<T>, scene: &mut Scene);
    // Replace by Styleable trait.
    // fn id(&self) -> &'static str {
    //     let name = type_name::<Self>();
    //     name.rsplit("::").next().unwrap_or(name)
    // }
}

impl Application for () {
    type Flags = crate::flags::DummyFlags;
    type StyleSheet = crate::style::DefaultStyleSheet;
}

impl<T> Widget<T> for Box<dyn Widget<T>>
where
    T: Application,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.as_mut().event(event, cx, data)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.as_mut().update(flags, cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.as_mut().lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.as_mut().layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, cx: &mut Context<T>, scene: &mut Scene) {
        self.as_ref().paint(rect, cx, scene)
    }
}

impl<T> widget::Widget<T> for ()
where
    T: widget::Application,
{
    fn event(
        &mut self,
        _event: &Event,
        _cx: &mut Context<T>,
        _data: &mut T,
    ) -> Flags<<T as widget::Application>::Flags> {
        Flags::default()
    }
    fn update(
        &mut self,
        _flags: &<T as widget::Application>::Flags,
        _cx: &mut Context<T>,
        _data: &mut T,
    ) -> Flags<<T as widget::Application>::Flags> {
        Flags::default()
    }
    fn lifecycle(
        &mut self,
        _event: &LifeCycle,
        _idents: &Identifiers,
        _cx: &mut Context<T>,
        _data: &mut T,
    ) -> Flags<<T as widget::Application>::Flags> {
        Flags::default()
    }
    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, _: &Rect, _cx: &mut Context<T>, _: &mut Scene) {}
}
