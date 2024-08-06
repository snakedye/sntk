use super::*;
use log::{debug, warn};
use sntk_core::style::Themeable;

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
/// let debuggable_widget = Debug::new(existing_widget);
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

impl<W> Themeable for Debug<W>
where
    W: Themeable,
{
    type Style<'a> = W::Style<'a>;

    fn is_node(&self) -> bool {
        self.0.is_node()
    }
    fn id(&self) -> &'static str {
        self.0.id()
    }
    fn style(&mut self, style: Self::Style<'_>) {
        self.0.style(style)
    }
}

impl<T, W> Widget<T> for Debug<W>
where
    T: std::fmt::Debug,
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let t_flags = self.0.event(event, cx, data);
        debug!(target: "event", "{:?} => {:?}", event, t_flags);
        t_flags
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        let t_flags = self.0.update(cx, data);
        warn!(target: "update", "{:?} => {:?}", data, t_flags);
        t_flags
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        debug!(target: "update", "{:?} => {:?}", event, idents);
        self.0.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let size = self.0.layout(bc, cx);
        debug!(target: "layout", "{:?} => {:?}", bc, size);
        size
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        debug!(target: "paint", "{:?}", rect);
        self.0.paint(rect, scene)
    }
}
