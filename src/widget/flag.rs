use super::*;

pub struct Flags<F, W> {
    widget: W,
    flags: F,
}

impl<F, W> Flags<F, W> {
    pub(crate) fn new(widget: W, flags: F) -> Self {
        Flags { widget, flags }
    }
}

impl<F, W, T> Widget<T> for Flags<F, W>
where
    F: Copy + bitflags::Flags,
    T: Application<Flags = F>,
    W: Widget<T>,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> sntk_core::Flags<<T as Application>::Flags> {
        self.widget.event(event, cx, data) | sntk_core::Flags::from(self.flags)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> sntk_core::Flags<<T as Application>::Flags> {
        self.widget.update(flags, cx, data) | sntk_core::Flags::from(self.flags)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> sntk_core::Flags<<T as Application>::Flags> {
        self.widget.lifecycle(event, idents, cx, data) | sntk_core::Flags::from(self.flags)
    }
    fn layout(
        &mut self,
        bc: &BoxConstraints,
        cx: &mut sntk_core::context::Context<T>,
    ) -> scene::rect::Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &scene::rect::Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
