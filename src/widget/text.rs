use super::*;
use std::{cell::RefCell, rc::Rc};

use renderer::{
    cosmic_text::{Attrs, AttrsOwned, Buffer, Metrics},
    shader::TextBuffer,
};
use sntk_core::{style::Styleable, ChangeFlags, Flags};

/// A basic text widget for displaying labeled content.
pub struct Label {
    attrs: AttrsOwned,
    buf: Rc<RefCell<Buffer>>,
}

fn size(buf: &Buffer) -> Size {
    let line_height = buf.metrics().line_height;
    let (w, lines) = buf
        .layout_runs()
        .map(|layout| (layout.line_w, layout.line_i + 1))
        .reduce(|a, b| (a.0.max(b.0), b.1))
        .unwrap_or_default();
    Size::new(w, line_height * lines as f32)
}

impl Default for Label {
    fn default() -> Self {
        Self {
            attrs: AttrsOwned::new(Attrs::new()),
            buf: Rc::new(RefCell::new(Buffer::new_empty(Metrics::new(16., 16.)))),
        }
    }
}

impl Styleable for Label {
    type Style<'a> = Attrs<'a>;

    fn id(&self) -> &'static str {
        "text"
    }

    fn style<'a>(&mut self, attrs: Self::Style<'a>) {
        if self.attrs.as_attrs() != attrs {
            self.attrs = AttrsOwned::new(attrs);
            self.buf.borrow_mut().set_redraw(true)
        }
    }
}

impl<T: Application> Widget<T> for Label
where
    T: AsRef<str>,
{
    fn event(
        &mut self,
        _event: &Event,
        _cx: &mut Context<T>,
        _data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        Flags::default()
    }
    fn update(
        &mut self,
        _flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let mut buf = self.buf.borrow_mut();
        buf.set_text(
            &mut cx.fonts().font_system,
            data.as_ref(),
            self.attrs.as_attrs(),
            renderer::cosmic_text::Shaping::Basic,
        );
        buf.redraw()
            .then_some(ChangeFlags::PAINT | ChangeFlags::LAYOUT)
            .map(Flags::new)
            .unwrap_or_default()
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        _idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let mut buf = self.buf.borrow_mut();
        if LifeCycle::WidgetAdded.eq(event) || buf.redraw() {
            buf.set_text(
                &mut cx.fonts().font_system,
                data.as_ref(),
                self.attrs.as_attrs(),
                renderer::cosmic_text::Shaping::Basic,
            );
            buf.set_wrap(
                &mut cx.fonts().font_system,
                renderer::cosmic_text::Wrap::Word,
            )
        }
        buf.redraw()
            .then_some(ChangeFlags::PAINT | ChangeFlags::LAYOUT)
            .map(Flags::new)
            .unwrap_or_default()
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let mut buf = self.buf.borrow_mut();
        buf.set_size(&mut cx.fonts().font_system, bc.max.w, bc.max.h);
        size(&buf)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        let color = self
            .attrs
            .color_opt
            .map(renderer::shader::Color::from)
            .unwrap_or("#ff000000".into());
        scene.insert(*rect, TextBuffer::new(&self.buf).with_color(color).into());
        self.buf.borrow_mut().set_redraw(false);
    }
}
