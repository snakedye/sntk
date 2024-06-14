use renderer::shader::rectangle::Fill;
use sntk_core::{
    style::{Theme, ThemeProvider},
    Lens, Memoize, MouseButton, Pointer,
};

use super::*;

/// A widget representing a radio button, allowing users to select a single option from a set.
pub struct Radio<L> {
    /// Memoized lens to manage and store the boolean state indicating selection.
    lens: Memoize<L, bool>,
    /// Visual style configuration for rendering the radio button.
    style: DivStyle,
}

impl<L> Radio<L> {
    /// Creates a new `Radio` widget with the specified lens.
    pub fn new<T>(lens: L) -> Pod<Self>
    where
        L: Lens<T, bool>,
    {
        Pod::new(Radio {
            lens: Memoize::new(lens),
            style: DivStyle::default(),
        })
    }
}

pub struct RadioStyle(pub DivStyle);

impl<L> Themeable for Radio<L> {
    type Style<'a> = RadioStyle;

    fn id(&self) -> &'static str {
        "Radio"
    }
    fn is_node(&self) -> bool {
        true
    }
    fn style(&mut self, style: Self::Style<'_>) {
        self.style = style.0;
    }
}

impl<T, L> Widget<T> for Radio<L>
where
    L: Lens<T, bool>,
    T: ThemeProvider<RadioStyle>,
{
    fn event(&mut self, event: &Event, _cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        if let Event::Pointer(
            _,
            Pointer::Press {
                serial: _,
                button: MouseButton::Left,
            },
        ) = event
        {
            self.lens
                .with_mut(data, |t| {
                    *t = !*t;
                    ChangeFlags::STYLE | ChangeFlags::PAINT | ChangeFlags::UPDATE
                })
                .unwrap_or(ChangeFlags::READ)
        } else {
            ChangeFlags::READ
        }
    }
    fn update(&mut self, _cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens
            .with(data, |_| ChangeFlags::STYLE | ChangeFlags::PAINT)
            .unwrap_or(ChangeFlags::empty())
    }
    fn lifecycle(
        &mut self,
        _event: &LifeCycle,
        idents: &Identifiers,
        _cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.lens.with(data, |_| ());
        let class = if self.lens.cache() {
            "selected"
        } else {
            "unselected"
        };
        if let Some(style) = data
            .get_theme()
            .get_style(&idents.push_class(class).push_id(self.id()))
        {
            self.style(style);
            return ChangeFlags::PAINT;
        }
        ChangeFlags::empty()
    }
    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        scene.push(*rect, Fill::default().into());
        scene.map(|mut scene| {
            scene.set_group();
            Widget::<()>::paint(&self.style.finish(()), rect, &mut scene)
        })
    }
}
