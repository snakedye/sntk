use crate::ChangeFlags;

use super::*;

pub struct Pod<F, W> {
    widget: W,
    size: Size,
    flags: Flags<F>,
}

impl<F, W> Pod<F, W> {
    pub fn new(widget: W) -> Self
    where
        F: BitFlags,
    {
        Self {
            widget,
            size: Size::default(),
            flags: Flags::default(),
        }
    }
}

impl<T, W, F> Widget<T> for Pod<F, W>
where
    F: BitFlags + Copy,
    T: Application<Flags = F>,
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> Flags<T::Flags> {
        if let Event::Pointer(point, _) = event {
            if Rect::new(0., 0., self.size.w, self.size.h).contains(point) {
                self.flags = self.widget.event(event, cx, data)
                    | Flags::from_change(ChangeFlags::POINTER_FOCUS);
            } else if self.flags.change().contains(ChangeFlags::POINTER_FOCUS) {
                // The event sent should signal a leave.
                self.flags =
                    self.widget
                        .event(&Event::Pointer(*point, crate::Pointer::Leave), cx, data);
            } else {
                self.flags = self.flags.other().into();
            }
        } else {
            self.flags = self.widget.event(event, cx, data);
        }
        self.flags
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<T::Flags> {
        if self.flags.other().intersects(*flags) {
            self.flags = self.flags | self.widget.update(flags, cx, data);
            self.flags
        } else {
            self.flags.into()
        }
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.flags = self.flags | self.widget.lifecycle(event, idents, cx, data);
        self.flags
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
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
