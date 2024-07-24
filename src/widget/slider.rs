use renderer::shader::Color;
use scene::rect::Point;
use sntk_core::{Lens, MouseButton, Pointer};

use super::*;

/// A slider which allows users to select a value within a specified range.
pub struct Slider<L> {
    /// Indicates whether the slider handle is currently grabbed by the user.
    grabbed: bool,
    handle: DivStyle,
    /// The size of the slider widget.
    size: Size,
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
    pub handle: DivStyle,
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
            handle: DivStyle::default(),
            progress: Progress::new(lens),
            grabbed: false,
            size: Default::default(),
        })
    }

    fn scroll<T>(&mut self, data: &mut T, step: f32) -> ChangeFlags
    where
        L: Lens<T, f32>,
    {
        self.progress
            .lens
            .with_mut(data, |f| *f += step)
            .map(|_| ChangeFlags::UPDATE)
            .unwrap_or(ChangeFlags::READ)
    }
}

impl<L> Themeable for Slider<L> {
    type Style<'a> = SliderStyle;

    fn id(&self) -> &'static str {
        "Slider"
    }
    fn style(&mut self, style: Self::Style<'_>) {
        self.handle = style.handle;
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
                cx.platform().set_cursor("grabbing");
                self.grabbed = true;
                ChangeFlags::POINTER_FOCUS
            }
            Event::Pointer(Point { x, y }, Pointer::Move) => {
                if self.grabbed {
                    let Size { w, h } = self.size;

                    if w > h {
                        self.progress
                            .lens
                            .with_mut(data, |f| *f = (*x / w).clamp(0., 1.))
                    } else {
                        self.progress
                            .lens
                            .with_mut(data, |f| *f = (*y / h).clamp(0., 1.))
                    }
                    .map(|_| ChangeFlags::UPDATE | ChangeFlags::POINTER_FOCUS)
                    .unwrap_or(ChangeFlags::READ)
                } else {
                    ChangeFlags::READ
                }
            }
            Event::Pointer(
                _point,
                Pointer::Release {
                    serial: _,
                    button: MouseButton::Left,
                },
            ) => {
                cx.platform().set_cursor("default");
                self.grabbed = false;
                ChangeFlags::READ
            }
            Event::Pointer(_, Pointer::XAxisScroll { absolute, discrete }) => {
                if *discrete == 0 {
                    self.scroll(data, *absolute / self.size.h)
                } else {
                    self.scroll(data, *absolute / (*discrete as f32 * 100.))
                }
            }
            Event::Pointer(_, Pointer::YAxisScroll { absolute, discrete }) => {
                if *discrete == 0 {
                    self.scroll(data, *absolute / self.size.w)
                } else {
                    self.scroll(data, *absolute / (*discrete as f32 * 100.))
                }
            }
            // Event::Pointer(_, Pointer::Leave) => {
            //     cx.platform().set_cursor("default");
            //     ChangeFlags::empty()
            // }
            _ => ChangeFlags::READ,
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
        self.size = bc.max;
        self.progress.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        // We'll add the handle later
        let handle_ratio = 1.5;
        let handle_width = rect.w.min(rect.h);

        // The group's root node.
        let _ = scene.push(
            rect.pad(-handle_width / handle_ratio / 2.),
            sntk_core::shader::SntkShader::empty(),
        );

        let mut scene = scene.group();
        self.progress
            .paint(&rect.pad(handle_width / handle_ratio / 2.), &mut scene);

        let (x, y) = if rect.w > rect.h {
            (
                rect.x + self.progress.lens.cache() * (rect.w - handle_width),
                rect.y,
            )
        } else {
            (rect.x, rect.y + self.progress.lens.cache() * rect.h)
        };
        let handle_rect = Rect::new(x, y, handle_width, handle_width);
        Widget::<()>::paint(&self.handle.finish(()), &handle_rect, &mut scene);
    }
}
