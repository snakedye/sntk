use crate::rect::Rect;

/// A shader for rendering on a [`Scene`].
pub trait Shader<C> {
    /// Checks if the shader produces opaque output.
    fn is_opaque(&self) -> bool;

    /// Paints the shader onto the canvas.
    fn paint(&self, canvas: &mut C, rect: Rect);

    /// Clears the canvas using the shader.
    fn clear(&self, canvas: &mut C, rect: Rect) {
        self.paint(canvas, rect)
    }
}

impl<C> Shader<C> for () {
    fn is_opaque(&self) -> bool {
        false
    }
    fn paint(&self, _canvas: &mut C, _rect: Rect) {}
}
