use renderer::shader::rectangle::Fill;
use sntk_core::style::Themeable;

use super::*;

pub struct Progress {
    ratio: f32,
    throught: Fill,
    background: Fill,
}

impl Progress {
    pub fn new() -> Self {
        Progress {
            ratio: 0.,
            throught: Fill::default().color("#2ec27e"),
            background: Fill::default().color((0, 0, 0, 0.5)),
        }
    }
}

impl Themeable for Progress {
    type Style<'a> = (Fill, Fill);

    fn id(&self) -> &'static str {
        "Progress"
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {
        let (background, throught) = style;
        self.background = background;
        self.throught = throught;
    }
}

fn thought_rect(ratio: f32, rect: &Rect) -> Rect {
    let Rect { x, y, w, h } = *rect;
    if rect.w >= rect.h {
        Rect::new(x, y, w * ratio, h)
    } else {
        Rect::new(x, y, w, h * ratio)
    }
}

impl<T: Application> Widget<T> for Progress
where
    T: AsRef<f32>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        ChangeFlags::READ
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.ratio = *data.as_ref();
        ChangeFlags::PAINT | ChangeFlags::LAYOUT
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        todo!()
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        return bc.max;
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        scene.insert(*rect, Fill::default().into());
        let mut scene = scene.fork();
        scene.insert(*rect, self.background.into());
        scene.insert(thought_rect(self.ratio, rect), self.throught.into());
    }
}
