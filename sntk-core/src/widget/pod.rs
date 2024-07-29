use crate::{style::Themeable, ChangeFlags};

use super::*;

/// A widget that controls the event flow of its child.
pub struct Pod<W> {
    widget: W,
    size: Size,
    focus: PointerFocus,
    flags: ChangeFlags,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum PointerFocus {
    In,
    Out,
}

impl<W: Themeable> Themeable for Pod<W> {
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

impl<W> Pod<W> {
    pub fn new(widget: W) -> Self {
        Self {
            widget,
            size: Size::default(),
            focus: PointerFocus::Out,
            flags: ChangeFlags::empty(),
        }
    }
}

impl<T, W> Widget<T> for Pod<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        if let Event::Pointer(point, _) = event {
            if Rect::new(0., 0., self.size.w, self.size.h).contains(point) {
                self.focus = PointerFocus::In;
                self.flags = self.widget.event(event, cx, data);
            } else if let PointerFocus::In = self.focus {
                if self.flags.contains(ChangeFlags::POINTER_FOCUS) {
                    self.flags = self.widget.event(event, cx, data);
                } else {
                    self.focus = PointerFocus::Out;
                    // The event sent should signal a leave.
                    self.flags =
                        self.widget
                            .event(&Event::Pointer(*point, crate::Pointer::Leave), cx, data);
                }
            } else {
                self.flags = self.flags & (ChangeFlags::POINTER_FOCUS | ChangeFlags::READ)
            }
        } else {
            self.flags = self.widget.event(event, cx, data);
        }
        self.flags
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        if self.flags.contains(ChangeFlags::READ) {
            self.flags |= self.widget.update(cx, data);
        }
        self.flags
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        if let LifeCycle::WidgetAdded = event {
            self.flags |= self.widget.lifecycle(event, idents, cx, data);
        } else if self.flags.contains(ChangeFlags::STYLE) {
            self.flags |= self.widget.lifecycle(event, idents, cx, data);
        }
        self.flags
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        // self.flags = ChangeFlags::empty();
        // Store Size instead of Rect
        self.size = self.widget.layout(bc, cx);
        self.size
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        // Since some layout widgets can't know they offset before layout
        self.widget
            .paint(&Rect::new(rect.x, rect.y, self.size.w, self.size.h), scene)
    }
}
