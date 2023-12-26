use sntk_core::style::Styleable;

use super::*;

/// A wrapper widget that logs calls made to its child widget for debugging purposes.
///
/// The `Debug` widget serves as a debugging aid by logging information about function
/// calls and events that occur within its child widget. This can be useful for
/// diagnosing and understanding the flow of events in the widget hierarchy.
///
/// # Examples
///
/// ```
/// // Create a debuggable widget by wrapping an existing widget with Debug.
/// let debuggable_widget = Debug(existing_widget);
/// ```
///
/// In the example above, the `debuggable_widget` will log calls made to its child widget,
/// providing insights into the sequence of events during the application's execution.
pub struct Debug<W>(W);

impl<W> Debug<W> {
    pub fn new(widget: W) -> Self {
        Debug(widget)
    }
}

impl<W> Styleable for Debug<W>
where
    W: Styleable,
{
    type Style<'a> = W::Style<'a>;

    fn is_node(&self) -> bool {
        self.0.is_node()
    }
    fn id(&self) -> &'static str {
        self.0.id()
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {
        self.0.style(style)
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
        println!("log::lifecycle: {:?}, {:?} -> {:?}", event, idents, t_flags);
        t_flags
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let size = self.0.layout(bc, cx);
        println!("log::layout: {:?} -> {:?}", bc, size);
        size
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        println!("log::paint: {:?}", rect);
        self.0.paint(rect, scene)
    }
}
