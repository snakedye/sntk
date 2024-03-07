use std::ops::Not;

use sntk_core::{LensRef, Memoize};

use super::*;

const DURATION: u32 = 500;

/// A widget that reveals or hides its content with animation.
pub struct Revealer<W, L> {
    // Indicates whether the widget has been configured.
    configured: bool,
    // The orientation of the revealer, e.g., vertical or horizontal.
    orientation: Orientation,
    // The underlying widget with bounds, representing the content to be revealed or hidden.
    widget: Layer<W>,
    // An optional animation to control the reveal/hide transition.
    animation: Option<Animation>,
    // Memoized lens to manage and store the state of the revealer.
    lens: Memoize<L, RevealerState>,
}

/// The orientation of the revealer, e.g., vertical or horizontal.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

/// The visibility of the widget.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum RevealerState {
    #[default]
    Revealed,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Animation {
    step: u32,
    duration: u32,
}

impl Not for RevealerState {
    type Output = Self;
    fn not(self) -> Self::Output {
        match self {
            Self::Hidden => Self::Revealed,
            Self::Revealed => Self::Hidden,
        }
    }
}

impl Animation {
    fn new(duration: u32) -> Self {
        Self { step: 0, duration }
    }
    fn forward(&mut self, step: u32) -> f32 {
        if self.step < 1 {
            self.step += step.min(1);
        } else {
            self.step += step
        }
        self.step as f32 / self.duration as f32
    }
}

impl<W, L> Revealer<W, L> {
    /// Creates a new `Revealer` widget with the specified orientation, lens, and widget.
    ///
    /// # Arguments
    ///
    /// * `orientation` - The orientation of the revealer (e.g., vertical or horizontal).
    /// * `lens` - The lens used to manage the state of the revealer.
    /// * `widget` - The underlying widget whose content will be revealed or hidden.
    ///
    /// # Type Constraints
    ///
    /// * `L`: Must implement `LensRef<T, RevealerState>`.
    ///
    /// # Returns
    ///
    /// A new instance of the `Revealer` widget.
    fn new<T>(orientation: Orientation, lens: L, widget: W) -> Self
    where
        L: LensRef<T, RevealerState>,
    {
        Self {
            configured: false,
            orientation,
            widget: Layer::new(widget),
            animation: None,
            lens: Memoize::new(lens),
        }
    }

    /// Creates a new `Revealer` widget with a horizontal orientation.
    ///
    /// # Arguments
    ///
    /// * `lens` - The lens used to manage the state of the revealer.
    /// * `widget` - The underlying widget whose content will be revealed or hidden.
    ///
    /// # Type Constraints
    ///
    /// * `L`: Must implement `LensRef<T, RevealerState>`.
    ///
    /// # Returns
    ///
    /// A new instance of the `Revealer` widget with a horizontal orientation.
    pub fn horizontal<T>(lens: L, widget: W) -> Self
    where
        L: LensRef<T, RevealerState>,
    {
        Revealer::new(Orientation::Horizontal, lens, widget)
    }

    /// Creates a new `Revealer` widget with a vertical orientation.
    ///
    /// # Arguments
    ///
    /// * `lens` - The lens used to manage the state of the revealer.
    /// * `widget` - The underlying widget whose content will be revealed or hidden.
    ///
    /// # Type Constraints
    ///
    /// * `L`: Must implement `LensRef<T, RevealerState>`.
    ///
    /// # Returns
    ///
    /// A new instance of the `Revealer` widget with a vertical orientation.
    pub fn vertical<T>(lens: L, widget: W) -> Self
    where
        L: LensRef<T, RevealerState>,
    {
        Revealer::new(Orientation::Vertical, lens, widget)
    }
}

impl<T, W, L> Widget<T> for Revealer<W, L>
where
    W: Widget<T> + 'static,
    L: LensRef<T, RevealerState> + 'static,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        if let Some(animation) = self.animation.as_mut() {
            if let Event::Animate { delay } = event {
                animation.forward(*delay);
            }
            return ChangeFlags::ANIMATE
                | ChangeFlags::PAINT
                | ChangeFlags::LAYOUT
                | self.widget.event(event, cx, data);
        } else if !self.configured {
            if let Event::Animate { delay: _ } = event {
                self.configured = true;
                return ChangeFlags::PAINT
                    | ChangeFlags::LAYOUT
                    | self.widget.event(event, cx, data);
            }
        }

        self.widget.event(event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens
            .with(data, |_state| {
                self.animation = Some(Animation::new(DURATION));
                ChangeFlags::ANIMATE | ChangeFlags::PAINT | ChangeFlags::LAYOUT
            })
            .unwrap_or_default()
            | self.widget.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        if let LifeCycle::WidgetAdded = event {
            self.lens.with(data, |_state| {});
        }
        self.widget.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        if let Some(mut step) = self.animation.map(|mut animation| animation.forward(0)) {
            if step > 1. {
                self.animation = None;
            }

            step = (step.min(1.) * std::f32::consts::FRAC_PI_2).sin();
            match self.orientation {
                Orientation::Horizontal => match self.lens.cache() {
                    RevealerState::Revealed => Size::new((bc.max.w * step).round(), bc.max.h),
                    RevealerState::Hidden => Size::new((bc.max.w * (1. - step)).round(), bc.max.h),
                },
                Orientation::Vertical => match self.lens.cache() {
                    RevealerState::Revealed => Size::new(bc.max.w, (bc.max.h * step).round()),
                    RevealerState::Hidden => Size::new(bc.max.w, (bc.max.h * (1. - step)).round()),
                },
            }
        } else if self.configured && RevealerState::Hidden == self.lens.cache() {
            match self.orientation {
                Orientation::Horizontal => Size::new(0., bc.max.h),
                Orientation::Vertical => Size::new(bc.max.w, 0.),
            }
        } else {
            self.widget.layout(bc, cx)
        }
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
