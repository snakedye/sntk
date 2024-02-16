use sntk_core::{style::Theme, Lens, Memoize, MouseButton, Pointer};

use super::*;

pub struct Radio<L> {
    lens: Memoize<L, bool>,
    style: DivStyle,
}

pub struct RadioStyle(pub DivStyle);

impl<T: Application, L> Widget<T> for Radio<L>
where
    L: Lens<T, bool>,
    T::Theme: Theme<RadioStyle>,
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
                    ChangeFlags::STYLE | ChangeFlags::PAINT
                })
                .unwrap_or(ChangeFlags::empty())
        } else {
            ChangeFlags::empty()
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
            let class = self.lens.cache().then_some("selected").unwrap_or_default();
            if let Some(style) = cx.theme().theme(&idents.push_class(class).push_id("Radio")) {
                self.style = style.0;
                return ChangeFlags::PAINT;
            }
        }
        ChangeFlags::empty()
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        Widget::<()>::paint(&self.style.finish(()), rect, scene)
    }
}
