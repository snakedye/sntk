use renderer::{
    scene::shader::Shader as SceneShader,
    shader::{rectangle, ClearShader, TextBuffer},
    Canvas,
};

/// [`SceneShader`] used to paint the [`scene::Scene`].
#[derive(PartialEq, Clone, Debug)]
pub enum Shader {
    Quad(rectangle::Fill),
    QuadFrame(rectangle::Border),
    Text(TextBuffer),
    Fn(Function),
    Empty,
    Clear,
}

#[derive(PartialEq, Clone, Debug)]
pub struct Function(fn(&mut Canvas, renderer::scene::rect::Rect));

impl<'a> SceneShader<Canvas<'a>> for Function {
    fn is_opaque(&self) -> bool {
        false
    }
    fn paint(&self, canvas: &mut Canvas<'a>, rect: renderer::scene::rect::Rect) {
        (self.0)(canvas, rect)
    }
}

impl From<rectangle::Fill> for Shader {
    fn from(rectangle: rectangle::Fill) -> Self {
        Shader::Quad(rectangle)
    }
}

impl From<rectangle::Border> for Shader {
    fn from(border: rectangle::Border) -> Self {
        Shader::QuadFrame(border)
    }
}

impl From<TextBuffer> for Shader {
    fn from(buf: TextBuffer) -> Self {
        Shader::Text(buf)
    }
}

impl From<ClearShader> for Shader {
    fn from(_: ClearShader) -> Self {
        Shader::Clear
    }
}

impl From<fn(&mut Canvas, renderer::scene::rect::Rect)> for Shader {
    fn from(value: fn(&mut Canvas, renderer::scene::rect::Rect)) -> Self {
        Self::Fn(Function(value))
    }
}

impl Shader {
    pub fn as_shader<'a>(&self) -> &dyn SceneShader<Canvas<'a>> {
        match self {
            Self::Quad(shader) => shader,
            Self::QuadFrame(shader) => shader,
            Self::Text(shader) => shader,
            Self::Fn(shader) => shader,
            Self::Clear => &ClearShader,
            Self::Empty => &(),
        }
    }
}

impl SceneShader<Canvas<'_>> for Shader {
    fn clear(&self, canvas: &mut Canvas<'_>, rect: renderer::scene::rect::Rect) {
        self.as_shader().clear(canvas, rect)
    }
    fn paint(&self, canvas: &mut Canvas<'_>, rect: renderer::scene::rect::Rect) {
        self.as_shader().paint(canvas, rect)
    }
    fn is_opaque(&self) -> bool {
        self.as_shader().is_opaque()
    }
}
