use crate::style::Themeable;

use super::*;

/// A widget that wraps a `Paintable` object.
pub struct Painter<P> {
    paintable: P,
}

/// The color of an Icon.
pub struct IconStyle(pub renderer::shader::Color);

/// Objects that can be painted on a rendering scene.
pub trait Paintable {
    /// Paints the object on the rendering scene within the specified rectangle.
    fn paint(&self, rect: &Rect, scene: &mut Scene);
}

impl<P: Paintable> Painter<P> {
    /// Creates a new `PaintableWidget` with the given `Paintable` object.
    pub fn new(paintable: P) -> Self {
        Self { paintable }
    }
}

impl<P: Paintable> From<P> for Painter<P> {
    fn from(paintable: P) -> Self {
        Self { paintable }
    }
}

impl<P: Themeable> Themeable for Painter<P> {
    type Style<'a> = P::Style<'a>;

    fn id(&self) -> &'static str {
        self.paintable.id()
    }
    fn is_node(&self) -> bool {
        self.paintable.is_node()
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {
        self.paintable.style(style)
    }
}

impl<P: Paintable, T> Widget<T> for Painter<P> {
    fn event(&mut self, _event: &Event, _cx: &mut Context<T>, _data: &mut T) -> ChangeFlags {
        // Implement event handling logic here if needed
        ChangeFlags::empty()
    }

    fn update(&mut self, _cx: &mut Context<T>, _data: &T) -> ChangeFlags {
        // Implement update logic here if needed
        ChangeFlags::empty()
    }

    fn lifecycle(
        &mut self,
        _event: &LifeCycle,
        _idents: &Identifiers,
        _cx: &mut Context<T>,
        _data: &T,
    ) -> ChangeFlags {
        // Implement lifecycle event handling logic here if needed
        ChangeFlags::empty()
    }

    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        // Implement layout logic here if needed
        bc.max
    }

    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        // Delegate painting to the wrapped Paintable object
        self.paintable.paint(rect, scene);
    }
}
