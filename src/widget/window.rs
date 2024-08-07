use sntk_core::{ChangeFlags, WindowState};

use super::*;

/// A window which may have a tiled or non-tiled layout.
pub struct Window<W> {
    /// The state of the window.
    state: WindowState,
    /// The underlying widget contained within the window.
    widget: W,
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
        idents.chain(
            self.state
                .iter_names()
                .map(|(class, _)| sntk_core::style::identity::Ident::Class(class)),
            |idents| {
                self.widget
                    .lifecycle(event, &idents.push_id("Window").quote(), cx, data)
            },
        )
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
