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

/// A generic lens for accessing and modifying a specific field or data in a type `T`.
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
}

impl<'a, T, U, V> AsRef<V> for Bind<T, U>
where
    V: ?Sized,
    U: AsRef<V>,
{
    fn as_ref(&self) -> &V {
        self.data.as_ref()
    }
}

impl<T, U> Application for Bind<T, U>
where
    T: Application,
{
    type Message = T::Message;
    type Theme = T::Theme;
}

impl<F, W> OwnedMap<F, W> {
    pub fn new<T, U>(widget: W, f: F) -> Self
    where
        F: FnMut(&T) -> U,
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

impl<T, F, U, W> Widget<T> for OwnedMap<F, W>
where
    T: Application,
    for<'a> F: Fn(&'a T) -> U,
    W: Widget<Bind<T, U>>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let mut get= Bind::new((self.f)(data));
        self.widget.event(event, &mut cx.transmute(), &mut get) | ChangeFlags::LISTEN
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        let get= Bind::new((self.f)(data));
        self.widget.update(&mut cx.transmute(), &get)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        let get= Bind::new((self.f)(data));
        self.widget
            .lifecycle(event, idents, &mut cx.transmute(), &get)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, &mut cx.transmute())
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}


mod tests {
    use super::*;

    struct Test;

    impl<T> Widget<T> for Test 
    where
     T: Application,
     T:  AsRef<str>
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

    struct TestStr;

    impl<'a, T> Widget<Bind<T, &'a str>> for TestStr where T: Application {
        fn event(&mut self, event: &Event, cx: &mut Context<Bind<T, &'a str>>, data: &mut Bind<T, &'a str>) -> ChangeFlags {
            todo!()
        }
        fn update(&mut self, cx: &mut Context<Bind<T, &'a str>>, data: &Bind<T, &'a str>) -> ChangeFlags {
            todo!()
        }
        fn lifecycle(
                &mut self,
                event: &LifeCycle,
                idents: &Identifiers,
                cx: &mut Context<Bind<T, &'a str>>,
                data: &Bind<T, &'a str>,
            ) -> ChangeFlags {
            todo!()
        }
        fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<Bind<T, &'a str>>) -> Size {
            todo!()
        }
        fn paint(&self, rect: &Rect, scene: &mut Scene) {
            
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

        let get: Bind<(), &str> = Bind::new(data.0);  // Return a reference to the first element of the tuple

        let str_ref: &str = get.as_ref();  // Specify the type explicitly to avoid any inference issues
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
        let map = OwnedMap::new(Test, cb);

        let w: &dyn Widget<()> = &map;
    }

    // #[test]
    // fn map_nil_direct() {
    //     let mut map = OwnedMap::new(Test,  |_: &()| "hello");

    //     let f: () = map;

    //     map.update( todo!(), &mut ());
    // }
}

