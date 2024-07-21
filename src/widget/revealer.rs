use std::ops::Not;

use super::*;
use keyframe::{keyframes, AnimationSequence};
use sntk_core::{LensRef, Memoize};

const DURATION: u32 = 500;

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
        mut animation: AnimationSequence<f32>,
        widget: W,
    ) -> Self
    where
        L: LensRef<T, RevealerState>,
    {
        // let mut animation = keyframes![
        //     (0.0, 0., keyframe::functions::EaseIn), // <-- EaseInOut used from 0.0 to 0.1
        //     (1.0, DURATION as f32, keyframe::functions::EaseIn) // <-- EaseInOut used from 1.0 to 2.0
        // ];
        animation.advance_to(DURATION as f64);
        Self {
            orientation,
            widget: Layer::new(widget),
            animation,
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
    pub fn x_axis<T>(lens: L, widget: W) -> Self
    where
        L: LensRef<T, RevealerState>,
    {
        let animation = keyframes![
            (0.0, 0., keyframe::functions::EaseIn), // <-- EaseInOut used from 0.0 to 0.1
            (1.0, DURATION as f32, keyframe::functions::EaseIn) // <-- EaseInOut used from 1.0 to 2.0
        ];
        Revealer::new(Orientation::Horizontal, lens, animation, widget)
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
    pub fn y_axis<T>(lens: L, widget: W) -> Self
    where
        L: LensRef<T, RevealerState>,
    {
        let animation = keyframes![
            (0.0, 0., keyframe::functions::EaseIn), // <-- EaseInOut used from 0.0 to 0.1
            (1.0, DURATION as f32, keyframe::functions::EaseIn) // <-- EaseInOut used from 1.0 to 2.0
        ];
        Revealer::new(Orientation::Vertical, lens, animation, widget)
    }
    /// Checks if the animation is currently active.
    fn is_animating(&self) -> bool {
        !self.animation.finished()
    }

    /// Advances the animation by a given delay and returns the current progress.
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
        if self.is_animating() {
            if let Event::Animate { delay } = event {
                if self.is_animating() {
                    let _ = self.advance_animation(*delay);
                }
            }
            return ChangeFlags::ANIMATE
                | ChangeFlags::PAINT
                | ChangeFlags::LAYOUT
                | self.widget.event(event, cx, data);
        }

        self.widget.event(event, cx, data)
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
        if self.is_animating() {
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
