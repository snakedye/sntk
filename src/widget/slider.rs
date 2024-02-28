use std::cell::Cell;

use renderer::shader::Color;
use scene::rect::Point;
use sntk_core::{Lens, MouseButton, Pointer};

use super::*;

pub struct Slider<L> {
    grabbed: bool,
    size: Cell<Size>,
    progress: Progress<L>,
}

pub struct SliderStyle {
    pub throught: Color,
    pub background: Color,
    pub handle: Color,
    pub radii: [Unit; 4],
}

impl<L> Slider<L> {
    pub fn new<T>(lens: L) -> Pod<Self>
    where
        L: Lens<T, f32>,
    {
        Pod::new(Self {
            progress: Progress::new(lens),
            grabbed: false,
            size: Cell::default(),
        })
    }
}

impl<L> Themeable for Slider<L> {
    type Style<'a> = SliderStyle;

    fn id(&self) -> &'static str {
        "Slider"
    }
    fn style(&mut self, style: Self::Style<'_>) {
        self.progress.style(ProgressStyle {
            throught: style.throught,
            background: style.background,
            radii: style.radii,
        });
    }
}

impl<T, L> Widget<T> for Slider<L>
where
    L: Lens<T, f32>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let flags = match event {
            Event::Pointer(
                _,
                Pointer::Press {
                    serial: _,
                    button: MouseButton::Left,
                },
            ) => {
                self.grabbed = true;
                ChangeFlags::POINTER_FOCUS
            }
            Event::Pointer(Point { x, y }, Pointer::Move) => {
                if self.grabbed {
                    let Size { w, h } = self.size.get();

                    if w > h {
                        self.progress
                            .lens
                            .with_mut(data, |f| *f = (*x / w).clamp(0., 1.))
                            .map(|_| ChangeFlags::UPDATE | ChangeFlags::POINTER_FOCUS)
                            .unwrap_or(ChangeFlags::empty())
                    } else {
                        self.progress
                            .lens
                            .with_mut(data, |f| *f = (*y / h).clamp(0., 1.))
                            .map(|_| ChangeFlags::UPDATE | ChangeFlags::POINTER_FOCUS)
                            .unwrap_or(ChangeFlags::empty())
                    }
                } else {
                    ChangeFlags::empty()
                }
            }
            Event::Pointer(
                _point,
                Pointer::Release {
                    serial: _,
                    button: MouseButton::Left,
                },
            ) => {
                self.grabbed = false;
                ChangeFlags::empty()
            }
            _ => ChangeFlags::empty(),
        };
        self.progress.event(event, cx, data) | flags
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.progress.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.progress.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.progress.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.size.set(rect.size());
        // We'll add the handle later
        self.progress.paint(rect, scene)
    }
}
