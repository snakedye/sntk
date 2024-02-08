use renderer::shader::{rectangle::Fill, Color};
use sntk_core::{style::Themeable, LensRef};

use super::*;

pub struct Progress<L> {
    lens: L,
    ratio: f32,
    style: ProgressStyle,
}

pub struct ProgressStyle {
    pub throught: Color,
    pub background: Color,
    pub radii: [Unit; 4],
}

impl Default for ProgressStyle {
    fn default() -> Self {
        Self {
            throught: Color::from("#2ec27e"),
            background: Color::from((0, 0, 0, 0.5)),
            radii: [Unit::Percent(50.); 4],
        }
    }
}

impl ProgressStyle {
    fn background(&self, rect: &Rect) -> Fill {
        Fill::default()
            .color(self.background)
            .radii(self.radii.map(|u| u.to_absolute(rect.w.min(rect.h))))
    }
    fn throught(&self, rect: &Rect) -> Fill {
        Fill::default()
            .color(self.throught)
            .radii(self.radii.map(|u| u.to_absolute(rect.w.min(rect.h))))
    }
}

impl<L> Progress<L> {
    pub fn new<T>(lens: L) -> Self
    where
        L: LensRef<T, f32>,
    {
        Progress {
            lens,
            ratio: 0.,
            style: ProgressStyle::default(),
        }
    }
}

impl<F> Themeable for Progress<F> {
    type Style<'a> = ProgressStyle;

    fn id(&self) -> &'static str {
        "Progress"
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {
        self.style = style
    }
}

fn throught_rect(ratio: f32, rect: &Rect) -> Rect {
    let Rect { x, y, w, h } = *rect;
    if rect.w >= rect.h {
        Rect::new(x, y, w * ratio, h)
    } else {
        Rect::new(x, y, w, h * ratio)
    }
}

impl<T, F> Widget<T> for Progress<F>
where
    T: Application,
    F: LensRef<T, f32>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        ChangeFlags::READ
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        let mut flags = ChangeFlags::empty();

        self.lens.with(data, |ratio| {
            let ratio = ratio.clamp(0., 1.);
            if ratio != self.ratio {
                self.ratio = ratio;
                flags = ChangeFlags::PAINT | ChangeFlags::LAYOUT | ChangeFlags::READ
            }
        });

        return flags;
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        ChangeFlags::READ
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        return bc.max;
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        scene.insert(*rect, Fill::default().into());
        let mut group = scene.fork();
        group
            .group()
            .insert(*rect, self.style.background(rect).into());
        group.group().insert(
            throught_rect(self.ratio, rect),
            self.style.throught(&throught_rect(self.ratio, rect)).into(),
        );
    }
}
