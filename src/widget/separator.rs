use renderer::shader::{rectangle::Fill, Color};

use super::*;

pub struct Separator {
    style: SeparatorStyle,
    orientation: Orientation,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SeparatorStyle {
    pub thickness: u32,
    pub color: Color,
}

#[derive(Debug, Clone, Copy)]
enum Orientation {
    Line,
    Bar,
}

impl Separator {
    pub fn line() -> Separator {
        Self {
            style: SeparatorStyle::default(),
            orientation: Orientation::Line,
        }
    }
    pub fn bar() -> Separator {
        Self {
            style: SeparatorStyle::default(),
            orientation: Orientation::Bar,
        }
    }
}

impl Themeable for Separator {
    type Style<'a> = SeparatorStyle;

    fn style<'a>(&mut self, style: Self::Style<'a>) {
        self.style = style;
    }
}

impl<T> Widget<T> for Separator {
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        ChangeFlags::empty()
    }

    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        match self.orientation {
            Orientation::Bar => Size::new(self.style.thickness as f32, bc.max.h),
            Orientation::Line => Size::new(bc.max.w, self.style.thickness as f32),
        }
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        scene.insert(*rect, Fill::default().color(self.style.color).into());
    }
}
