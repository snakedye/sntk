use std::marker::PhantomData;

use crate::style::Themeable;

use super::*;

/// Represents a widget that applies a mapping function (`f`) to its data
/// before passing it to an underlying [`Widget`].
pub struct OwnedMap<F, W> {
    /// Mapping function applied to the widget's data.
    f: F,
    /// Underlying widget to render the transformed data.
    widget: W,
}

struct Bind<'a, T, U:?Sized> {
    data: &'a U,
    _t: PhantomData<T>
}

impl<'a, T, U: ?Sized> Bind<'a, T, U> {
    pub fn new(data: &'a U) -> Self
    {
        Self { data, _t: PhantomData }
    }
}

impl<'a, T, U> AsRef<U> for Bind<'a, T, U>
where
    U: ?Sized
{
    fn as_ref(&self) -> &U {
        self.data
    }
}

impl<'a, T: Application, U: ?Sized> Application for Bind<'a, T, U> {
    type Message = T::Message;
    type Theme = T::Theme;
}

impl<F, W> OwnedMap<F, W> {
    pub fn new<T, U>(widget: W, f: F) -> Self
    where
        U: ?Sized,
        F: FnMut(&T) -> &U,
    {
        Self { f, widget }
    }
}

impl<F, W: Themeable> Themeable for OwnedMap<F, W> {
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

impl<T, F, W> Widget<T> for OwnedMap<F, W>
where
    // U: ?Sized,
    T: Application,
    // F: Fn(&T) -> &U,
    // for<'a> W: Widget<Bind<'a, T, U>>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        todo!()
        // let mut get= Bind::new((self.f)(data));
        // self.widget.event(event, &mut cx.transmute(), &mut get) | ChangeFlags::LISTEN
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        todo!()
        // let get= Bind::new((self.f)(data));
        // self.widget.update(&mut cx.transmute(), &get)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        todo!()
        // let get= Bind::new((self.f)(data));
        // self.widget
        //     .lifecycle(event, idents, &mut cx.transmute(), &get)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        todo!()
        // self.widget.layout(bc, &mut cx.transmute())
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        todo!()
        // self.widget.paint(rect, scene)
    }
}


mod tests {
    use super::*;

    struct Test;

    impl<T> Widget<T> for Test 
    where
     T: Application,
    //  T:  AsRef<str>
    {
        fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
            todo!()
        }
        fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
            todo!()
        }
        fn lifecycle(
                &mut self,
                event: &LifeCycle,
                idents: &Identifiers,
                cx: &mut Context<T>,
                data: &T,
            ) -> ChangeFlags {
            todo!()
        }
        fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
            todo!()
        }
        fn paint(&self, rect: &Rect, scene: &mut Scene) {
            todo!()
        }
    }

    fn getter<'a>(t: &(&'a str, i32)) -> &'a str {
        t.0
    }

    fn getter_from_nil<'a>(t: &()) -> &'a str {
        "hello"
    }

    #[test]
    fn bind() {
        let data = ("hello", 1);

        let get: Bind<'_, (), str> = Bind::new(data.0);  // Return a reference to the first element of the tuple

        let str_ref = get.as_ref();  // Specify the type explicitly to avoid any inference issues
        assert_eq!(str_ref, "hello");
    }

    // #[test]
    // fn bind_nil() {
    //     let data = ();

    //     let get = Bind::new(&data, &getter_from_nil);  // Return a reference to the first element of the tuple

    //     let str_ref = get.as_ref();  // Specify the type explicitly to avoid any inference issues
    //     assert_eq!(str_ref, "hello");
    // }


    // #[test]
    // fn map() {
    //     let mut map = OwnedMap::new(Test, getter_from_nil);

    //     map.update( todo!(), &mut ());
    // }

    #[test]
    fn map_nil() {
        let cb = |_: &()| "hello";
        let mut map = OwnedMap::new(Test, cb);

        let w: &dyn Widget<()> = &map;
    }

    // #[test]
    // fn map_nil_direct() {
    //     let mut map = OwnedMap::new(Test,  |_: &()| "hello");

    //     let f: () = map;

    //     map.update( todo!(), &mut ());
    // }
}

