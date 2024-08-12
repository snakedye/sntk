use std::cell::Cell;

use super::*;

/// Allocates space in the scene graph for a widget.
///
/// Useful for widgets that have a dynamic amount of compents, like a list.
pub struct Alloc<W> {
    size: Cell<usize>,
    widget: W,
}

impl<W> Alloc<W> {
    pub fn new(widget: W) -> Self {
        Self {
            size: Cell::new(0),
            widget,
        }
    }
}

impl<T, W> Widget<T> for Alloc<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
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
    fn layout(&mut self, bc: &BoxConstraints, context: &mut Context<T>) -> Size {
        self.widget.layout(bc, context)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene);
        let max = scene.current_id().raw();

        if max > self.size.get() {
            self.size.set(max + max / 2);
        }
        while scene.current_id().raw() < self.size.get() {
            scene.push(Rect::new(rect.x, rect.y, 0., 0.), SntkShader::empty());
        }
    }
}
