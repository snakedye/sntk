// use crate::{
//     lens::{Lens},
//     style::Themeable,
// };

// use super::*;

// /// Represents a widget that applies a mapping function (`f`) to its data
// /// before passing it to an underlying [`Widget`].
// pub struct Map<L, W> {
//     /// Mapping function applied to the widget's data.
//     f: L,
//     /// Underlying widget to render the transformed data.
//     widget: W,
// }

// struct Bind<'a, T, F> {
//     func: &'a F,
//     data: BindRef<'a, T>,
// }

// enum BindRef<'a, T> {
//     Ref(&'a T),
//     Mut(&'a mut T)
// }

// impl<'a, T, F> Bind<'a, T, F> {
//     pub fn new(func: &'a F, data: &'a T) -> Self {
//         Self { func, data: BindRef::Ref(data) }
//     }
//     pub fn new_mut(func: &'a F, data: &'a mut T) -> Self {
//         Self { func, data: BindRef::Mut(data) }
//     }
// }

// impl<'a, T, L, U, V> Lens<V, U> for Bind<'a, T, L>{
//     fn with<F: FnOnce(&U)>(&self, data: &V, f: F) {

//     }
// }

// impl<'a, T: Application, F> Application for Bind<'a, T, F> {
//     type Message = T::Message;
//     type Theme = T::Theme;
// }

// impl<F, W> Map<F, W> {
//     pub fn new<T, U>(widget: W, f: F) -> Self
//     where
//         F: Fn(&T) -> U,
//     {
//         Self { f, widget }
//     }
// }

// impl<F, W: Themeable> Themeable for Map<F, W> {
//     type Style<'a> = W::Style<'a>;
//     fn id(&self) -> &'static str {
//         self.widget.id()
//     }
//     fn is_node(&self) -> bool {
//         self.widget.is_node()
//     }
//     fn style<'a>(&mut self, style: Self::Style<'a>) {
//         self.widget.style(style)
//     }
// }

// impl<T, F, U, W> Widget<T> for Map<F, W>
// where
//     T: Application,
//     F: Lens<T, U>,
//     for<'a> W: Widget<Bind<'a, T, F>>,
// {
//     fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
//         let mut get = Bind::new_mut(&self.f, data);
//         self.widget.event(event, &mut cx.transmute(), &mut get) | ChangeFlags::LISTEN
//     }
//     fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
//         let mut get = Bind::new(&self.f, data);
//         self.widget.update(&mut cx.transmute(), &get)
//     }
//     fn lifecycle(
//         &mut self,
//         event: &LifeCycle,
//         idents: &Identifiers,
//         cx: &mut Context<T>,
//         data: &T,
//     ) -> ChangeFlags {
//         let mut get = Bind::new(&self.f, data);
//         self.widget
//             .lifecycle(event, idents, &mut cx.transmute(), &get)
//     }
//     fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
//         self.widget
//             .layout(bc, &mut cx.transmute())
//     }
//     fn paint(&self, rect: &Rect, scene: &mut Scene) {
//         self.widget.paint(rect, scene)
//     }
// }
