use std::cell::Cell;

use renderer::shader::Color;
use scene::rect::Point;
use sntk_core::{Lens, MouseButton, Pointer};

use super::*;

/// A slider which allows users to select a value within a specified range.
pub struct Slider<L> {
    /// Indicates whether the slider handle is currently grabbed by the user.
    grabbed: bool,
    /// The size of the slider widget.
    size: Cell<Size>,
    /// The progress indicator associated with the slider, indicating the selected value.
    progress: Progress<L>,
}

/// Represents the visual style configuration for a slider widget.
pub struct SliderStyle {
    /// The color representing the filled portion of the slider indicating the selected value.
    pub throught: Color,
    /// The color representing the background of the slider.
    pub background: Color,
    /// The color of the slider handle, indicating the user-selected position.
    pub handle: Color,
    /// Corner radii for the visual elements of the slider.
    pub radii: [Unit; 4],
}

impl<L> Slider<L> {
    /// Create a new [`Slider`].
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
