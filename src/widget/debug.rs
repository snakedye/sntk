use super::*;

pub struct Debug<W>(W);

impl<W> Debug<W> {
    pub fn new(widget: W) -> Self {
        Debug(widget)
    }
}

impl<T, W> Widget<T> for Debug<W>
where
    T: Application,
    W: Widget<T>,
    T::Flags: std::fmt::Debug,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let t_flags = self.0.event(event, cx, data);
        println!("log::event: {:?} -> {:?}", event, t_flags);
        t_flags
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let t_flags = self.0.update(flags, cx, data);
        println!("log::update: {:?} -> {:?}", flags, t_flags);
        t_flags
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let t_flags = self.0.lifecycle(event, idents, cx, data);
        println!("log::lifecycle: {:?} -> {:?}", event, t_flags);
        t_flags
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let size = self.0.layout(bc, cx);
        println!("log::layout: {:?} -> {:?}", bc, size);
        size
    }
    fn paint(&self, rect: &Rect, cx: &mut Context<T>, scene: &mut Scene) {
        self.0.paint(rect, cx, scene)
    }
}
