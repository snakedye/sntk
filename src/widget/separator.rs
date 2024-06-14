use renderer::shader::{rectangle::Fill, Color};

use super::*;

/// A widget representing a separator, a visual element used to divide or delineate content.
pub struct Separator {
    /// The style configuration for rendering the separator.
    style: SeparatorStyle,
}

/// Represents the visual style configuration for a separator widget.
#[derive(Debug, Clone, Copy)]
pub enum SeparatorStyle {
    /// The color of the separator line.
    Color(Color),
}

impl Default for SeparatorStyle {
    fn default() -> Self {
        Self::Color(Color::default())
    }
}

impl Default for Separator {
    fn default() -> Self {
        Self::new()
    }
}

impl Separator {
    pub fn new() -> Separator {
        Self {
            style: SeparatorStyle::default(),
        }
    }
}

impl Themeable for Separator {
    type Style<'a> = SeparatorStyle;

    fn style(&mut self, style: Self::Style<'_>) {
        self.style = style;
    }
}

impl<T> Widget<T> for Separator {
    fn event(&mut self, _event: &Event, _cx: &mut Context<T>, _data: &mut T) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn update(&mut self, _cx: &mut Context<T>, _data: &T) -> ChangeFlags {
        ChangeFlags::empty()
    }

    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn lifecycle(
        &mut self,
        _event: &LifeCycle,
        _idents: &Identifiers,
        _cx: &mut Context<T>,
        _data: &T,
    ) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        match self.style {
            SeparatorStyle::Color(color) => {
                scene.push(*rect, Fill::default().color(color).into());
            }
        }
    }
}
