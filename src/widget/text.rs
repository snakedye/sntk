use super::*;
use std::{cell::RefCell, marker::PhantomData, rc::Rc};

use renderer::{
    cosmic_text::{Attrs, AttrsOwned, Buffer, Metrics},
    shader::TextBuffer,
};
use sntk_core::{style::Themeable, ChangeFlags, LensRef, MemoizeHash};

/// A basic text widget for displaying labeled content.
pub struct Label<L> {
    lens: MemoizeHash<L>,
    attrs: AttrsOwned,
    buf: Rc<RefCell<Buffer>>,
}

/// A basic lens for static text content.
pub struct OwnedString(String);

/// A lens for string content.
struct StringLens<F, T> {
    lens: F,
    _t: PhantomData<T>,
}

impl<F, U> StringLens<F, U> {
    pub fn new<T>(lens: F) -> Self
    where
        F: LensRef<T, U>,
    {
        Self {
            lens,
            _t: PhantomData,
        }
    }
}

impl<L, T, U> LensRef<T, str> for StringLens<L, U>
where
    U: AsRef<str>,
    L: LensRef<T, U>,
{
    fn with<F: FnOnce(&str)>(&self, data: &T, f: F) {
        self.lens.with(data, |s| f(s.as_ref()))
    }
}

impl<T> LensRef<T, str> for OwnedString {
    fn with<F: FnOnce(&str)>(&self, _: &T, f: F) {
        f(&self.0)
    }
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

impl Label<OwnedString> {
    /// A new label with a static string.
    pub fn fixed<T, S>(string: S) -> Label<impl LensRef<T, str>>
    where
        S: Into<String>,
    {
        Label {
            lens: MemoizeHash::new(OwnedString(string.into())),
            attrs: AttrsOwned::new(Attrs::new()),
            buf: Rc::new(RefCell::new(Buffer::new_empty(Metrics::new(16., 16.)))),
        }
    }
}

impl<F> Label<F> {
    /// A new dynamic label.
    pub fn new<T, U>(lens: F) -> Label<impl LensRef<T, str>>
    where
        F: LensRef<T, U>,
        U: AsRef<str>,
    {
        Label {
            lens: MemoizeHash::new(StringLens::new(lens)),
            attrs: AttrsOwned::new(Attrs::new()),
            buf: Rc::new(RefCell::new(Buffer::new_empty(Metrics::new(16., 16.)))),
        }
    }
}

impl<F> Themeable for Label<F> {
    type Style<'a> = Attrs<'a>;

    fn id(&self) -> &'static str {
        "Text"
    }

    fn style(&mut self, attrs: Self::Style<'_>) {
        if self.attrs.as_attrs() != attrs {
            self.attrs = AttrsOwned::new(attrs);
            self.buf.borrow_mut().set_redraw(true)
        }
    }
}

impl<T, F> Widget<T> for Label<F>
where
    F: LensRef<T, str>,
{
    fn event(&mut self, _event: &Event, _cx: &mut Context<T>, _data: &mut T) -> ChangeFlags {
        ChangeFlags::READ
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        let mut buf = self.buf.borrow_mut();
        self.lens.with(data, |string| {
            buf.set_text(
                &mut cx.fonts().font_system,
                string,
                self.attrs.as_attrs(),
                renderer::cosmic_text::Shaping::Basic,
            );
            buf.set_wrap(
                &mut cx.fonts().font_system,
                renderer::cosmic_text::Wrap::Word,
            );
        });
        if buf.redraw() {
            ChangeFlags::PAINT | ChangeFlags::LAYOUT | ChangeFlags::READ
        } else {
            ChangeFlags::READ
        }
    }
    fn lifecycle(
        &mut self,
        _event: &LifeCycle,
        _idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        let mut buf = self.buf.borrow_mut();
        self.lens.with(data, |string| {
            buf.set_text(
                &mut cx.fonts().font_system,
                string,
                self.attrs.as_attrs(),
                renderer::cosmic_text::Shaping::Basic,
            );
        });
        buf.set_wrap(
            &mut cx.fonts().font_system,
            renderer::cosmic_text::Wrap::Word,
        );
        if buf.redraw() {
            ChangeFlags::PAINT | ChangeFlags::LAYOUT | ChangeFlags::READ
        } else {
            ChangeFlags::READ
        }
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let mut buf = self.buf.borrow_mut();
        buf.set_size(&mut cx.fonts().font_system, bc.max.w, bc.max.h);
        for i in 0..buf.lines.len() {
            buf.line_layout(&mut cx.fonts().font_system, i);
        }
        size(&buf)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        let color = self
            .attrs
            .color_opt
            .map(renderer::shader::Color::from)
            .unwrap_or("#ff000000".into());
        // println!("{:?} => {:?}", self.buf.borrow().lines[0].text(), rect);
        scene.push(*rect, TextBuffer::new(&self.buf).with_color(color).into());
        self.buf.borrow_mut().set_redraw(false);
    }
}
