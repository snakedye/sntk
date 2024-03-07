use renderer::shader::{rectangle::Fill, Color};

use super::*;

/// A widget representing a separator, a visual element used to divide or delineate content.
pub struct Separator {
    /// The style configuration for rendering the separator.
    style: SeparatorStyle,
    /// The orientation of the separator, determining its alignment (horizontal or vertical).
    orientation: Orientation,
}

/// Represents the visual style configuration for a separator widget.
#[derive(Debug, Clone, Copy, Default)]
pub struct SeparatorStyle {
    /// The thickness of the separator line.
    pub thickness: u32,
    /// The color of the separator line.
    pub color: Color,
}

/// Enum representing the orientation of a separator, determining its alignment.
#[derive(Debug, Clone, Copy)]
enum Orientation {
    /// Horizontal orientation for a separator.
    Horizontal,
    /// Vertical orientation for a separator.
    Vertical,
}

impl Separator {
    pub fn line() -> Separator {
        Self {
            style: SeparatorStyle::default(),
            orientation: Orientation::Horizontal,
        }
    }
    pub fn bar() -> Separator {
        Self {
            style: SeparatorStyle::default(),
            orientation: Orientation::Vertical,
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
        match self.orientation {
            Orientation::Vertical => Size::new(self.style.thickness as f32, bc.max.h),
            Orientation::Horizontal => Size::new(bc.max.w, self.style.thickness as f32),
        }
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
        scene.push(*rect, Fill::default().color(self.style.color).into());
    }
}
