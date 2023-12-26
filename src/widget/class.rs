use sntk_core::style::{StyleSheet, Styleable};

use super::*;

/// A wrapper widget that sets a specific class for its child widget.
///
/// The `Class` widget is used to associate a class identifier with its child widget,
/// enabling targeted styling or behavior adjustments for that specific class.
///
/// # Examples
///
/// ```
/// // Create a widget with a specific class identifier.
/// let widget_with_class = Class::new(child_widget, "my-class".to_owned());
/// ```
///
/// In the example above, the `widget_with_class` will apply the "my-class" identifier
/// to its child widget, allowing for targeted styling or behavior adjustments.
pub struct Class<W> {
    widget: W,
    class: String,
}

impl<W> Class<W> {
    pub fn new(widget: W, class: String) -> Self {
        Self { widget, class }
    }
    pub(crate) fn set_class(&mut self, class: &str) {
        self.class.replace_range(0.., class)
    }
}

impl<W: Styleable> Styleable for Class<W> {
    type Style<'a> = ();
    fn id(&self) -> &'static str {
        self.widget.id()
    }
    fn is_node(&self) -> bool {
        true
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {}
}

impl<T, W> Widget<T> for Class<W>
where
    T: Application,
    W: Widget<T> + Styleable,
    for<'a> T::StyleSheet: StyleSheet<W::Style<'a>>,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.widget.event(event, cx, data)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.widget.update(flags, cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        if let LifeCycle::Style = event {
            if self.widget.is_node() {
                self.widget
                    .lifecycle(event, &idents.push_class(&self.class), cx, data)
            } else {
                let id = self.widget.id();
                if let Some(style) = cx
                    .stylesheet()
                    .style(&idents.push_class(&self.class).push_id(id))
                {
                    self.widget.style(style);
                }
                self.widget.lifecycle(
                    event,
                    &idents.push_class(&self.class).push_id(id).quote(),
                    cx,
                    data,
                )
            }
        } else {
            eprintln!("log::lifecycle: wondering how other events should use the identifiers!");
            self.widget.lifecycle(event, idents, cx, data)
        }
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
