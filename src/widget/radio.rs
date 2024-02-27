use renderer::shader::rectangle::Fill;
use sntk_core::{
    style::{Theme, ThemeProvider},
    Lens, Memoize, MouseButton, Pointer,
};

use super::*;

pub struct Radio<L> {
    lens: Memoize<L, bool>,
    style: DivStyle,
}

impl<L> Radio<L> {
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
    fn style<'a>(&mut self, style: Self::Style<'a>) {
        self.style = style.0;
    }
}

impl<T, L> Widget<T> for Radio<L>
where
    L: Lens<T, bool>,
    T: ThemeProvider<RadioStyle>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        if let Event::Pointer(
            _,
            Pointer::Press {
                serial,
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
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens
            .with(data, |_| ChangeFlags::STYLE | ChangeFlags::PAINT)
            .unwrap_or(ChangeFlags::empty())
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        if let LifeCycle::Style = event {
            self.lens.with(data, |_| ());
            let class = self
                .lens
                .cache()
                .then_some("selected")
                .unwrap_or("unselected");
            if let Some(style) = data
                .get_theme()
                .get_style(&idents.push_class(class).push_id(self.id()))
            {
                self.style(style);
                return ChangeFlags::PAINT;
            }
        }
        ChangeFlags::empty()
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        scene.insert(*rect, Fill::default().into());
        Widget::<()>::paint(&self.style.finish(()), rect, &mut scene.fork().group())
    }
}
