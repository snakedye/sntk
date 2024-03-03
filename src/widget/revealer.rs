use std::{
    ops::Not,
    sync::{atomic::AtomicBool, Arc},
};

use sntk_core::{LensRef, Memoize};

use super::*;

const DURATION: u32 = 500;

pub struct Revealer<W, L> {
    running: Arc<AtomicBool>,
    orientation: Orientation,
    widget: Layer<SizeLock<W>>,
    animation: Option<Animation>,
    lens: Memoize<L, RevealerState>,
}

struct SizeLock<W> {
    running: Arc<AtomicBool>,
    widget: W,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum RevealerState {
    #[default]
    Revealed,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Animation {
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
    pub fn new<T>(lens: L, widget: W) -> Self
    where
        L: LensRef<T, RevealerState>,
    {
        let running = Arc::new(AtomicBool::new(false));
        Self {
            orientation: Default::default(),
            running: running.clone(),
            widget: Layer::new(SizeLock {
                widget,
                running: running,
            }),
            animation: None,
            lens: Memoize::new(lens),
        }
    }

    pub fn vertical(mut self) -> Self {
        self.orientation = Orientation::Vertical;
        self
    }

    pub fn horizontal(mut self) -> Self {
        self.orientation = Orientation::Horizontal;
        self
    }
}

impl<T, W> Widget<T> for SizeLock<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        // println!("running: {}", self.running.load(std::sync::atomic::Ordering::Relaxed));
        self.widget.event(event, cx, data)
            | self
                .running
                .load(std::sync::atomic::Ordering::Relaxed)
                .then_some(ChangeFlags::ANIMATE)
                .unwrap_or_default()
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.widget.update(cx, data)
            | self
                .running
                .load(std::sync::atomic::Ordering::Relaxed)
                .then_some(ChangeFlags::ANIMATE)
                .unwrap_or_default()
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.widget.lifecycle(event, idents, cx, data)
            | self
                .running
                .load(std::sync::atomic::Ordering::Relaxed)
                .then_some(ChangeFlags::ANIMATE)
                .unwrap_or_default()
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx);
        bc.max
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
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
            if animation.forward(0) < 1. {
                return ChangeFlags::ANIMATE
                    | ChangeFlags::PAINT
                    | ChangeFlags::LAYOUT
                    | self.widget.event(event, cx, data);
            } else {
                self.running
                    .store(false, std::sync::atomic::Ordering::Relaxed);
            }
        }

        self.widget.event(event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens
            .with(data, |_state| {
                self.animation = Some(Animation::new(DURATION));
                self.running
                    .store(true, std::sync::atomic::Ordering::Relaxed);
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
            self.lens.with(data, |state| {});
        }
        self.widget.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        if let Some(mut step) = self.animation.map(|mut animation| animation.forward(0)) {
            if step >= 1. {
                self.animation = None;
            }

            step = (step.min(1.) * std::f32::consts::FRAC_PI_2).sin();
            match self.orientation {
                Orientation::Horizontal => match self.lens.cache() {
                    RevealerState::Revealed => Size::new((bc.max.w * step).round(), bc.max.h),
                    RevealerState::Hidden => Size::new((bc.max.w * (1. - step)).round(), bc.max.h),
                },
                Orientation::Vertical => match self.lens.cache() {
                    RevealerState::Revealed => Size::new(bc.max.w, (bc.max.h * step).floor()),
                    RevealerState::Hidden => Size::new(bc.max.w, (bc.max.h * (1. - step)).floor()),
                },
            }
        } else if let RevealerState::Hidden = self.lens.cache() {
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
