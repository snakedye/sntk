use super::*;

use sntk_core::{style::ThemeProvider, LensRef, Memoize};

/// A widget that toggles the selection state of its content.
///
/// The class of the can either be "flat" or "raised".
pub struct Selector<L, W> {
    lens: Memoize<L, bool>,
    widget: Class<W>,
}

impl<L, W> Selector<L, W> {
    pub fn new<T>(widget: W, lens: L) -> Self
    where
        L: LensRef<T, bool>,
    {
        Self {
            lens: Memoize::new(lens),
            widget: Class::new(widget, "flat"),
        }
    }
}

impl<L, W: Themeable> Themeable for Selector<L, W> {
    type Style<'a> = W::Style<'a>;

    fn id(&self) -> &'static str {
        self.widget.id()
    }
    fn is_node(&self) -> bool {
        self.widget.is_node()
    }
    fn style(&mut self, style: Self::Style<'_>) {
        self.widget.style(style)
    }
}

impl<L, W, T> Widget<T> for Selector<L, W>
where
    W: Widget<T> + Themeable,
    L: LensRef<T, bool>,
    for<'a> T: ThemeProvider<W::Style<'a>>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        self.widget.event(event, cx, data) | ChangeFlags::READ
    }

    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens
            .with(data, |_s| ChangeFlags::STYLE | ChangeFlags::PAINT)
            .unwrap_or_default()
            | self.widget.update(cx, data)
            | ChangeFlags::READ
    }

    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.lens.with(data, |_| {});
        let class = if self.lens.cache() { "raised" } else { "flat" };
        self.widget.set_class(class);
        self.widget.lifecycle(event, idents, cx, data) | ChangeFlags::READ
    }

    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }

    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
