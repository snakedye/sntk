use std::cell::Cell;

use sntk_core::{style::Styleable, ChangeFlags, WindowState};

use super::*;

pub struct Window<W> {
    tiled: bool,
    widget: W,
}

pub struct Headerbar<W> {
    widget: W,
    offset: Cell<Vec2D>,
}

impl<W> Headerbar<W> {
    fn new(widget: W) -> Headerbar<W> {
        Headerbar {
            widget,
            offset: Cell::default(),
        }
    }
}

impl<W> Window<W> {
    pub fn new<A, T>(
        header: A,
        window: W,
    ) -> Window<Element<Class<Div<Row<Pod<T::Flags, Headerbar<A>>, Pod<T::Flags, W>>>>>>
    where
        T: Application,
        A: Widget<T>,
        W: Widget<T>,
    {
        Window {
            tiled: false,
            widget: Element::new(
                Class::new(
                    Row::new(Headerbar::new(header), window).div(DivStyle::default()),
                    "frame".to_owned(),
                ),
                "window".to_owned(),
            ),
        }
    }
}

impl<T, W> Widget<T> for Headerbar<W>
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
        match event {
            Event::Pointer(point, sntk_core::Pointer::Press { serial, button }) => match button {
                sntk_core::MouseButton::Left => cx.platform().grab(*serial),
                sntk_core::MouseButton::Right => cx
                    .platform()
                    .system_menu(*serial, self.offset.get() + *point),
                _ => cx.platform().maximize(),
            },
            _ => {}
        }
        self.widget.event(event, cx, data)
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
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.offset.set(rect.point());
        self.widget.paint(rect, scene)
    }
}

impl<W> Styleable for Window<W> {
    type Style<'a> = ();

    fn id(&self) -> &'static str {
        "window"
    }
    fn is_node(&self) -> bool {
        true
    }
    fn style<'a>(&mut self, _: Self::Style<'a>) {}
}

impl<T, W> Widget<T> for Window<W>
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
        match event {
            Event::Configure(state) => {
                if self.tiled != state.intersects(WindowState::TILED) {
                    self.tiled = !self.tiled;
                    return self.widget.event(event, cx, data) | Flags::new(ChangeFlags::STYLE);
                }
            }
            _ => {}
        }
        self.widget.event(event, cx, data)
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
        if self.tiled {
            self.widget.lifecycle(
                event,
                &idents.push_class("tiled").push_id("window").quote(),
                cx,
                data,
            )
        } else {
            self.widget
                .lifecycle(event, &idents.push_id("window").quote(), cx, data)
        }
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
