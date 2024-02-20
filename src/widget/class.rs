use sntk_core::style::{Theme, ThemeProvider, Themeable};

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
    pub fn new<S: Into<String>>(widget: W, class: S) -> Self {
        Self {
            widget,
            class: class.into(),
        }
    }
    pub(crate) fn set_class(&mut self, class: &str) {
        self.class.replace_range(0.., class)
    }
}

impl<W: Themeable> Themeable for Class<W> {
    type Style<'a> = W::Style<'a>;
    fn id(&self) -> &'static str {
        self.widget.id()
    }
    fn is_node(&self) -> bool {
        true
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {
        self.widget.style(style)
    }
}

impl<T, W> Widget<T> for Class<W>
where
    T: Application,
    W: Widget<T> + Themeable,
    for<'a> T: ThemeProvider<W::Style<'a>>,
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
        if self.widget.is_node() {
            self.widget
                .lifecycle(event, &idents.push_class(&self.class), cx, data)
        } else {
            let id = self.widget.id();
            if let LifeCycle::Style = event {
                if let Some(style) = data
                    .get_theme()
                    .get_style(&idents.push_class(&self.class).push_id(id))
                {
                    self.widget.style(style);
                }
            }

            self.widget.lifecycle(
                event,
                &idents.push_class(&self.class).push_id(id).quote(),
                cx,
                data,
            )
        }
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
