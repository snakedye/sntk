use crate::rect::Rect;

pub trait Shader<C> {
    fn is_opaque(&self) -> bool;
    fn paint(&self, canvas: &mut C, rect: Rect);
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
