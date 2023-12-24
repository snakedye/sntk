use super::*;
use std::{cell::RefCell, rc::Rc};

use renderer::{
    cosmic_text::{Attrs, Buffer, Metrics},
    shader::TextBuffer,
};
use sntk_core::{ChangeFlags, Flags};

pub struct Label {
    attrs: Attrs<'static>,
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
            attrs: Attrs::new(),
            buf: Rc::new(RefCell::new(Buffer::new_empty(Metrics::new(16., 20.)))),
        }
    }
}

impl<T: Application> Widget<T> for Label
where
    T: AsRef<str>,
{
    fn event(
        &mut self,
        event: &sntk_core::Event,
        cx: &mut sntk_core::context::Context<T>,
        data: &mut T,
    ) -> sntk_core::Flags<<T as Application>::Flags> {
        Flags::default()
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut sntk_core::context::Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let mut buf = self.buf.borrow_mut();
        buf.set_text(
            &mut cx.fonts().font_system,
            data.as_ref(),
            self.attrs,
            renderer::cosmic_text::Shaping::Basic,
        );
        buf.redraw()
            .then_some(ChangeFlags::PAINT | ChangeFlags::LAYOUT)
            .map(Flags::from_change)
            .unwrap_or_default()
    }
    fn lifecycle(
        &mut self,
        event: &sntk_core::LifeCycle,
        idents: &sntk_core::style::identity::Identifiers,
        cx: &mut sntk_core::context::Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        let mut buf = self.buf.borrow_mut();
        buf.set_text(
            &mut cx.fonts().font_system,
            data.as_ref(),
            self.attrs,
            renderer::cosmic_text::Shaping::Basic,
        );
        buf.redraw()
            .then_some(ChangeFlags::PAINT | ChangeFlags::LAYOUT)
            .map(Flags::from_change)
            .unwrap_or_default()
    }
    fn layout(
        &mut self,
        bc: &BoxConstraints,
        cx: &mut sntk_core::context::Context<T>,
    ) -> scene::rect::Size {
        let mut buf = self.buf.borrow_mut();
        buf.set_size(&mut cx.fonts().font_system, bc.max.w, bc.max.h);
        // We should compute the size of the buffer but we'll just return its max size now.
        buf.size().into()
    }
    fn paint(
        &self,
        rect: &scene::rect::Rect,
        cx: &mut sntk_core::context::Context<T>,
        scene: &mut Scene,
    ) {
        let color = self
            .attrs
            .color_opt
            .map(renderer::shader::Color::from)
            .unwrap_or("#ff000000".into());
        scene.insert(*rect, TextBuffer::new(&self.buf).with_color(color).into());
        self.buf.borrow_mut().set_redraw(false);
    }
}
