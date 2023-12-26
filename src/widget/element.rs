use sntk_core::style::{StyleSheet, Styleable};

use super::*;

/// A wrapper widget that sets a specific element for its child widget.
///
/// The `Element` widget is used to associate a element identifier with its child widget,
/// enabling targeted styling or behavior adjustments for that specific element.
///
/// # Examples
///
/// ```
/// // Create a widget with a specific element identifier.
/// let widget_with_element = Element::new(child_widget, "my-element".to_owned());
/// ```
///
/// In the example above, the `widget_with_element` will apply the "my-element" identifier
/// to its child widget, allowing for targeted styling or behavior adjustments.
pub struct Element<W> {
    widget: W,
    element: String,
}

impl<W> Element<W> {
    pub fn new(widget: W, element: String) -> Self {
        Self { widget, element }
    }
}

impl<W: Styleable> Styleable for Element<W> {
    type Style<'a> = ();
    fn id(&self) -> &'static str {
        self.widget.id()
    }
    fn is_node(&self) -> bool {
        true
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {}
}

impl<T, W> Widget<T> for Element<W>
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
                    .lifecycle(event, &idents.push_element(&self.element), cx, data)
            } else {
                let id = self.widget.id();
                if let Some(style) = cx
                    .stylesheet()
                    .style(&idents.push_element(&self.element).push_id(id))
                {
                    self.widget.style(style);
                }
                self.widget.lifecycle(
                    event,
                    &idents.push_element(&self.element).push_id(id).quote(),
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
