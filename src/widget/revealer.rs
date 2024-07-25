use std::ops::Not;

use super::*;
use keyframe::AnimationSequence;
use sntk_core::{LensRef, Memoize};

/// A widget that reveals or hides its content with animation.
pub struct Revealer<W, L> {
    // The orientation of the revealer, e.g., vertical or horizontal.
    orientation: Orientation,
    // The underlying widget with bounds, representing the content to be revealed or hidden.
    widget: Layer<W>,
    // An optional animation to control the reveal/hide transition.
    animation: keyframe::AnimationSequence<f32>,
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

impl Not for RevealerState {
    type Output = Self;
    fn not(self) -> Self::Output {
        match self {
            Self::Hidden => Self::Revealed,
            Self::Revealed => Self::Hidden,
        }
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
    fn new<T>(
        orientation: Orientation,
        lens: L,
        mut ease_in: AnimationSequence<f32>,
        widget: W,
    ) -> Self
    where
        L: LensRef<T, RevealerState>,
    {
        ease_in.advance_to(f64::MAX);
        Self {
            orientation,
            widget: Layer::new(widget),
            animation: ease_in,
            lens: Memoize::new(lens),
        }
    }

    /// Creates a new `Revealer` widget with a horizontal orientation.
    ///
    /// # Arguments
    ///
    /// * `lens` - The lens used to manage the state of the revealer.
    /// * `ease_in` - The animation sequence used to reveal or hide the content.
    /// * `widget` - The underlying widget whose content will be revealed or hidden.
    ///
    /// # Type Constraints
    ///
    /// * `L`: Must implement `LensRef<T, RevealerState>`.
    ///
    /// # Returns
    ///
    /// A new instance of the `Revealer` widget with a horizontal orientation.
    pub fn x_axis<T>(lens: L, ease_in: AnimationSequence<f32>, widget: W) -> Self
    where
        L: LensRef<T, RevealerState>,
    {
        Revealer::new(Orientation::Horizontal, lens, ease_in, widget)
    }

    /// Creates a new `Revealer` widget with a vertical orientation.
    ///
    /// # Arguments
    ///
    /// * `lens` - The lens used to manage the state of the revealer.
    /// * `ease_in` - The animation sequence used to reveal or hide the content.
    /// * `widget` - The underlying widget whose content will be revealed or hidden.
    ///
    /// # Type Constraints
    ///
    /// * `L`: Must implement `LensRef<T, RevealerState>`.
    ///
    /// # Returns
    ///
    /// A new instance of the `Revealer` widget with a vertical orientation.
    pub fn y_axis<T>(lens: L, ease_in: AnimationSequence<f32>, widget: W) -> Self
    where
        L: LensRef<T, RevealerState>,
    {
        Revealer::new(Orientation::Vertical, lens, ease_in, widget)
    }

    /// Advances the animation by a given delay and returns the remaining time.
    fn advance_animation(&mut self, delay: u32) -> f64 {
        if self.animation.time() > 0. {
            self.animation.advance_by(delay as f64)
        } else {
            self.animation.advance_by(1.)
        }
    }
}

impl<T, W, L> Widget<T> for Revealer<W, L>
where
    W: Widget<T> + 'static,
    L: LensRef<T, RevealerState> + 'static,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        if let Event::Animate { delay } = event {
            if !self.animation.finished() {
                let _ = self.advance_animation(*delay);
                return ChangeFlags::ANIMATE
                    | ChangeFlags::PAINT
                    | ChangeFlags::LAYOUT
                    | self.widget.event(event, cx, data);
            }
        }

        let flags = !self
            .animation
            .finished()
            .then_some(ChangeFlags::ANIMATE)
            .unwrap_or_default();

        self.widget.event(event, cx, data) | flags
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens
            .with(data, |_state| {
                self.animation.advance_to(0.);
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
        if !self.animation.finished() {
            let step = self.animation.now();
            match self.orientation {
                Orientation::Horizontal => match self.lens.cache() {
                    RevealerState::Revealed => Size::new((bc.max.w * step).ceil(), bc.max.h),
                    RevealerState::Hidden => Size::new((bc.max.w * (1. - step)).ceil(), bc.max.h),
                },
                Orientation::Vertical => match self.lens.cache() {
                    RevealerState::Revealed => Size::new(bc.max.w, (bc.max.h * step).ceil()),
                    RevealerState::Hidden => Size::new(bc.max.w, (bc.max.h * (1. - step)).ceil()),
                },
            }
        } else if RevealerState::Hidden == self.lens.cache() {
            match self.orientation {
                Orientation::Horizontal => Size::new(1., bc.max.h),
                Orientation::Vertical => Size::new(bc.max.w, 1.),
            }
        } else {
            self.widget.layout(&bc.with_min(1., 1.), cx)
        }
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
