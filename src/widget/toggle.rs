use sntk_core::{
    style::{Theme, ThemeProvider},
    Lens, Memoize,
};

use super::*;

/// A toggle switch, allowing users to change between two states.
pub struct Toggle<L> {
    /// Memoized lens to manage and store the boolean state of the toggle switch.
    lens: Memoize<L, bool>,
    /// The visual style configuration for rendering the toggle switch.
    style: ToggleStyle,
    /// Animation configuration for transitions in the toggle switch.
    animation: Animation,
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

#[derive(Debug, Clone, Copy)]
struct Animation {
    step: i32,
    duration: u32,
}

#[derive(Debug, Clone, Copy)]
struct HandleRenderer<'a> {
    state: bool,
    style: &'a DivStyle,
    animation: Animation,
}

impl<L> Toggle<L> {
    pub fn new<T>(lens: L) -> Pod<Self>
    where
        L: Lens<T, bool>,
    {
        Pod::new(Self {
            style: ToggleStyle::default(),
            lens: Memoize::new(lens),
            animation: Animation {
                step: -1,
                duration: 150,
            },
        })
    }
}

impl<T> Widget<T> for HandleRenderer<'_> {
    fn event(&mut self, _event: &Event, _cx: &mut Context<T>, _data: &mut T) -> ChangeFlags {
        todo!()
    }
    fn update(&mut self, _cx: &mut Context<T>, _data: &T) -> ChangeFlags {
        todo!()
    }
    fn lifecycle(
        &mut self,
        _event: &LifeCycle,
        _idents: &Identifiers,
        _cx: &mut Context<T>,
        _data: &T,
    ) -> ChangeFlags {
        todo!()
    }
    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, bounds: &Rect, scene: &mut Scene) {
        let rect;
        let Size { w, h } = bounds.size();

        let len = w.min(h);
        let step = self.animation.value();
        if self.state || step.is_sign_negative() {
            rect = Rect::new(bounds.x + (w - len) * step, bounds.y, len, len);
        } else {
            rect = Rect::new(bounds.x + (w - len) * (1. - step), bounds.y, len, len);
        }

        Widget::<()>::paint(&self.style.finish(()), &rect, scene)
    }
}

impl Animation {
    fn advance_by(&mut self, step: u32) -> f32 {
        if self.step <= 1 {
            self.step += 1;
        } else {
            self.step += step as i32
        }
        (self.step as f32 / self.duration as f32).clamp(0., 1.)
    }
    fn progress(&self) -> f32 {
        (self.step as f32 / self.duration as f32).clamp(0., 1.)
    }
    fn value(&self) -> f32 {
        (self.progress() * std::f32::consts::FRAC_PI_2).sin()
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
                        self.animation.step = 0;
                        ChangeFlags::STYLE
                            | ChangeFlags::UPDATE
                            | ChangeFlags::ANIMATE
                            | ChangeFlags::READ
                    })
                    .unwrap_or(ChangeFlags::READ);
            }
            Event::Animate { delay } => {
                if self.animation.progress() < 1. {
                    self.animation.advance_by(*delay);
                    return ChangeFlags::PAINT | ChangeFlags::ANIMATE;
                }
            }
            _ => {}
        }
        ChangeFlags::READ
    }
    fn update(&mut self, _cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens
            .with(data, |_| {})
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
            animation: self.animation,
            style: &self.style.handle,
        };
        let toggle = self
            .style
            .background
            .finish(Padding::new(handle_renderer).padding(self.style.padding.map(|u| u as f32)));
        scene.push(*rect, SntkShader::empty());
        Widget::<()>::paint(&toggle, rect, &mut scene.group())
    }
}
