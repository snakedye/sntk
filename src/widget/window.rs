use std::cell::Cell;

use sntk_core::{ChangeFlags, WindowState};

use super::*;

/// A window which may have a tiled or non-tiled layout.
pub struct Window<W> {
    /// The state of the window.
    state: WindowState,
    /// The underlying widget contained within the window.
    widget: W,
}

/// A header bar, typically placed at the top of a window.
pub struct Headerbar<W> {
    /// The underlying widget contained within the header bar.
    widget: W,
    /// Cell containing the 2D offset vector used for positioning the header bar.
    offset: Cell<Vec2D>,
}

impl<W> Headerbar<W> {
    pub fn new(widget: W) -> Headerbar<W> {
        Headerbar {
            widget,
            offset: Cell::default(),
        }
    }
}

impl<W> Window<W> {
    pub fn new(window: W) -> Window<Class<Class<Div<W>>>> {
        Window {
            state: WindowState::empty(),
            widget: Class::new(
                Class::new(DivStyle::default().finish(window), "window"),
                "frame",
            ),
        }
    }
}

impl<T, W> Widget<T> for Headerbar<W>
where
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
            Event::Configure(_) => {
                return self.widget.event(event, cx, data) | ChangeFlags::STYLE;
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

fn append_class<'a, F, U>(
    idents: &Identifiers,
    mut classes: impl Iterator<Item = &'a str>,
    f: F,
) -> U
where
    F: FnOnce(&Identifiers) -> U,
{
    match classes.next() {
        Some(name) => {
            let idents = idents.push_class(name);
            append_class(&idents, classes, f)
        }
        None => f(&idents.push_id("Window").quote()),
    }
}

impl<T, W> Widget<T> for Window<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        match event {
            Event::Configure(state) => {
                if self.state.ne(state) {
                    self.state = *state;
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
        append_class(
            idents,
            self.state.iter_names().map(|(class, _)| class),
            |idents| self.widget.lifecycle(event, idents, cx, data),
        )
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
