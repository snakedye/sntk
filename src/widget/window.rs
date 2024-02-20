use std::cell::Cell;

use sntk_core::{ChangeFlags, WindowState};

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
    pub fn new<A>(header: A, window: W) -> Window<Class<Element<Div<Row<Headerbar<A>, W>>>>> {
        Window {
            tiled: false,
            widget: Class::new(
                Element::new(
                    DivStyle::default().finish(Row::new(Headerbar::new(header), window)),
                    "window",
                )
                .unwrap(),
                "frame",
            ),
        }
    }
}

impl<T, W> Widget<T> for Headerbar<W>
where
    T: Application,
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        match event {
            Event::Pointer(point, sntk_core::Pointer::Press { serial, button }) => match button {
                sntk_core::MouseButton::Left => cx.toplevel().unwrap().grab(*serial),
                sntk_core::MouseButton::Right => {
                    let pt = self.offset.get() + *point;
                    cx.toplevel()
                        .unwrap()
                        .system_menu(*serial, Vec2D::new(pt.x as i32, pt.y as i32))
                }
                _ => cx.toplevel().unwrap().maximize(),
            },
            _ => {}
        }
        self.widget.event(event, cx, data)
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
        self.offset.set(rect.point());
        self.widget.paint(rect, scene)
    }
}

impl<T, W> Widget<T> for Window<W>
where
    T: Application,
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        match event {
            Event::Configure(state) => {
                if self.tiled != state.intersects(WindowState::TILED) {
                    self.tiled = !self.tiled;
                    return self.widget.event(event, cx, data) | ChangeFlags::STYLE;
                }
            }
            _ => {}
        }
        self.widget.event(event, cx, data)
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
        if self.tiled {
            self.widget.lifecycle(
                event,
                &idents.push_class("tiled").push_id("Window").quote(),
                cx,
                data,
            )
        } else {
            self.widget
                .lifecycle(event, &idents.push_id("Window").quote(), cx, data)
        }
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
