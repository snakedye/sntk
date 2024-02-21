use renderer::shader::{rectangle::Fill, Color};
use sntk_core::{style::Themeable, LensMut, LensRef, Memoize};

use super::*;

pub struct Progress<L> {
    pub(super) lens: Memoize<Clamp<L>, f32>,
    style: ProgressStyle,
}

pub(super) struct Clamp<L>(L);

impl<L, T> LensRef<T, f32> for Clamp<L>
where
    L: LensRef<T, f32>,
{
    fn with<F: FnOnce(&f32)>(&self, data: &T, f: F) {
        self.0.with(data, |float| f(&float.clamp(0., 1.)))
    }
}

impl<L, T> LensMut<T, f32> for Clamp<L>
where
    L: LensMut<T, f32>,
{
    fn with_mut<F: FnOnce(&mut f32)>(&self, data: &mut T, f: F) {
        self.0.with_mut(data, |float| f(float))
    }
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
            lens: Memoize::new(Clamp(lens)),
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
    F: LensRef<T, f32>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        ChangeFlags::READ
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens
            .with(data, |_| {
                ChangeFlags::PAINT | ChangeFlags::LAYOUT | ChangeFlags::READ
            })
            .unwrap_or(ChangeFlags::empty())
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
            throught_rect(self.lens.cache(), rect),
            self.style
                .throught(&throught_rect(self.lens.cache(), rect))
                .into(),
        );
    }
}
