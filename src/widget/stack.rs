use super::*;

/// A generic container widget representing a stack, where one widget is positioned
/// above another, creating a visual stacking effect.
pub struct Stack<A, B> {
    /// The widget positioned below in the stack.
    below: A,
    /// The widget positioned above in the stack.
    above: B,
}

impl<A, B> Stack<A, B> {
    pub fn new(below: A, above: B) -> Self {
        Self { below, above }
    }
    /// Stack another widget above the base one.
    pub fn stack<C>(self, above: C) -> Stack<Self, C> {
        Stack { below: self, above }
    }
}

impl<A, B, T> Widget<T> for Stack<A, B>
where
    A: Widget<T>,
    B: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        self.below.event(event, cx, data) | self.above.event(event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.below.update(cx, data) | self.above.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.below.lifecycle(event, idents, cx, data)
            | self.above.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let size_below = self.below.layout(bc, cx);
        let size_ontop = self.above.layout(bc, cx);

        Size::new(
            size_below.w.max(size_ontop.w),
            size_below.h.max(size_ontop.h),
        )
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.below.paint(rect, scene);
        self.above.paint(rect, scene)
    }
}
