use keyframe::{keyframes, AnimationSequence};
use sntk_core::{
    style::{Theme, ThemeProvider},
    Lens, Memoize,
};

use super::*;

#[derive(Clone, Copy)]
struct HandleRenderer<'a> {
    state: bool,
    style: &'a DivStyle,
    animation: &'a AnimationSequence<f32>,
}

impl Paintable for HandleRenderer<'_> {
    fn paint(&self, bounds: &Rect, scene: &mut Scene) {
        let rect;
        let Size { w, h } = bounds.size();

        let len = w.min(h);
        let step = self.animation.now();
        if self.state {
            rect = Rect::new(bounds.x + (w - len) * step, bounds.y, len, len);
        } else {
            rect = Rect::new(bounds.x + (w - len) * (1. - step), bounds.y, len, len);
        }

        Widget::<()>::paint(&self.style.finish(()), &rect, scene)
    }
}

/// A toggle switch, allowing users to change between two states.
pub struct Toggle<L> {
    /// Memoized lens to manage and store the boolean state of the toggle switch.
    lens: Memoize<L, bool>,
    /// The visual style configuration for rendering the toggle switch.
    style: ToggleStyle,
    /// Animation configuration for transitions in the toggle switch.
    animation: AnimationSequence<f32>,
}

/// The visual style configuration for a toggle switch.
#[derive(Debug, Clone, Copy, Default)]
pub struct ToggleStyle {
    /// Style configuration for the background of the toggle switch.
    pub background: DivStyle,
    /// Padding values for the toggle switch elements.
    pub padding: [u32; 4],
    /// Style configuration for the handle (the movable part) of the toggle switch.
    pub handle: DivStyle,
}

impl<L> Toggle<L> {
    pub fn new<T>(lens: L) -> Pod<Self>
    where
        L: Lens<T, bool>,
    {
        Pod::new(Self {
            style: ToggleStyle::default(),
            lens: Memoize::new(lens),
            animation: keyframes![(0.0, 0., keyframe::functions::EaseInCubic), (1.0, 150.,)],
        })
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

impl<L> Themeable for Toggle<L> {
    type Style<'a> = ToggleStyle;

    fn id(&self) -> &'static str {
        "Toggle"
    }
    fn is_node(&self) -> bool {
        true
    }
    fn style(&mut self, style: Self::Style<'_>) {
        self.style = style;
    }
}

impl<T, L> Widget<T> for Toggle<L>
where
    L: Lens<T, bool>,
    T: ThemeProvider<ToggleStyle>,
{
    fn event(&mut self, event: &Event, _cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        match event {
            Event::Pointer(
                _,
                sntk_core::Pointer::Press {
                    serial: _,
                    button: sntk_core::MouseButton::Left,
                },
            ) => {
                return self
                    .lens
                    .with_mut(data, |state| *state = !*state)
                    .map(|_| {
                        self.animation.advance_to(0.);
                        ChangeFlags::STYLE
                            | ChangeFlags::UPDATE
                            | ChangeFlags::ANIMATE
                            | ChangeFlags::READ
                    })
                    .unwrap_or(ChangeFlags::READ);
            }
            Event::Animate { delay } => {
                if !self.animation.finished() {
                    let _ = self.advance_animation(*delay);
                    return ChangeFlags::PAINT | ChangeFlags::ANIMATE;
                }
            }
            _ => {}
        }
        ChangeFlags::READ
    }
    fn update(&mut self, _cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens
            .with(data, |_| self.animation.advance_to(0.))
            .map(|_| ChangeFlags::STYLE | ChangeFlags::READ)
            .unwrap_or(ChangeFlags::READ)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        _cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.lens.read(data);
        let class = if self.lens.cache() {
            "activated"
        } else {
            "deactivated"
        };
        let flags = data
            .get_theme()
            .get_style(&idents.push_class(class).push_id(self.id()))
            .map(|style| {
                self.style = style;
                ChangeFlags::STYLE | ChangeFlags::READ
            })
            .unwrap_or(ChangeFlags::READ);
        if let LifeCycle::WidgetAdded = event {
            self.animation.advance_to(f64::MAX);
            return flags | ChangeFlags::ANIMATE;
        }
        return flags;
    }
    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        let handle_renderer = HandleRenderer {
            state: self.lens.cache(),
            animation: &self.animation,
            style: &self.style.handle,
        };
        let toggle = self.style.background.finish(
            Padding::new(Painter::new(handle_renderer))
                .padding(self.style.padding.map(|u| u as f32)),
        );
        scene.push(*rect, SntkShader::empty());
        Widget::<()>::paint(&toggle, rect, &mut scene.group())
    }
}
