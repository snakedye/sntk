use std::{any::Any, sync::Weak};

use renderer::{
    scene::{rect::Rect, shader::Shader},
    shader::{rectangle, ClearShader, TextBuffer},
    tiny_skia::Transform,
    Canvas,
};

/// [`SceneShader`] used to paint the [`scene::Scene`].
#[derive(PartialEq, Clone, Debug, Default)]
pub struct SntkShader {
    shader: SntkShaderType,
    transform: Transform,
}

#[derive(PartialEq, Clone, Debug, Default)]
pub enum SntkShaderType {
    Quad(rectangle::Fill),
    StrokeQuad(rectangle::Border),
    Text(TextBuffer),
    #[default]
    Empty,
    Clear,
    // Surface,
    Func(Function),
}

impl SntkShader {
    pub const fn new(shader: SntkShaderType, transform: Transform) -> Self {
        Self { shader, transform }
    }
    pub fn quad(quad: rectangle::Fill) -> Self {
        Self::new(SntkShaderType::Quad(quad), Transform::identity())
    }
    pub fn stroke_quad(quad: rectangle::Border) -> Self {
        Self::new(SntkShaderType::StrokeQuad(quad), Transform::identity())
    }
    pub fn text(text: TextBuffer) -> Self {
        Self::new(SntkShaderType::Text(text), Transform::identity())
    }
    pub fn empty() -> Self {
        Self::new(SntkShaderType::Empty, Transform::identity())
    }
    pub fn clear() -> Self {
        Self::new(SntkShaderType::Clear, Transform::identity())
    }
    pub fn func(func: Function) -> Self {
        Self {
            shader: SntkShaderType::Func(func),
            transform: Transform::identity(),
        }
    }
    pub fn transform(mut self, transform: Transform) -> Self {
        self.transform = transform;
        self
    }
    pub fn as_shader<'a>(&self) -> &dyn Shader<Canvas<'a>> {
        match &self.shader {
            SntkShaderType::Quad(shader) => shader,
            SntkShaderType::StrokeQuad(shader) => shader,
            SntkShaderType::Text(shader) => shader,
            SntkShaderType::Func(shader) => shader,
            SntkShaderType::Clear => &ClearShader,
            // Self::Surface => &SurfaceShader,
            SntkShaderType::Empty => &(),
        }
    }
}

impl From<rectangle::Fill> for SntkShader {
    fn from(rectangle: rectangle::Fill) -> Self {
        SntkShader::quad(rectangle)
    }
}

impl From<rectangle::Border> for SntkShader {
    fn from(border: rectangle::Border) -> Self {
        SntkShader::stroke_quad(border)
    }
}

impl From<TextBuffer> for SntkShader {
    fn from(buf: TextBuffer) -> Self {
        SntkShader::text(buf)
    }
}

impl From<ClearShader> for SntkShader {
    fn from(_: ClearShader) -> Self {
        SntkShader::clear()
    }
}

#[derive(Clone, Debug)]
pub struct Function {
    data: Weak<dyn Any>,
    func: fn(&dyn Any, &mut Canvas, Rect),
}

impl PartialEq for Function {
    fn eq(&self, other: &Self) -> bool {
        self.func == other.func && self.data.ptr_eq(&other.data)
    }
}

impl Function {
    pub fn new(data: Weak<dyn Any>, func: fn(&dyn Any, &mut Canvas, Rect)) -> Self {
        Self { data, func }
    }
}

impl Shader<Canvas<'_>> for Function {
    fn clear(&self, canvas: &mut Canvas<'_>, rect: Rect) {
        if let Some(data) = Weak::upgrade(&self.data) {
            (self.func)(data.as_ref(), canvas, rect)
        }
    }
    fn paint(&self, canvas: &mut Canvas<'_>, rect: Rect) {
        if let Some(data) = Weak::upgrade(&self.data) {
            (self.func)(data.as_ref(), canvas, rect)
        }
    }
    fn is_opaque(&self) -> bool {
        false
    }
}

impl Shader<Canvas<'_>> for SntkShader {
    fn clear(&self, canvas: &mut Canvas<'_>, rect: renderer::scene::rect::Rect) {
        let old_transform = canvas.transform();
        let transform = self.transform;
        // let invert_transform = transform.invert().unwrap();

        canvas.set_transform(canvas.transform().pre_concat(transform));
        self.as_shader().clear(canvas, rect);
        assert_eq!(old_transform, Transform::identity());
        canvas.set_transform(old_transform);
    }
    fn paint(&self, canvas: &mut Canvas<'_>, rect: renderer::scene::rect::Rect) {
        let old_transform = canvas.transform();
        let transform = self.transform;
        // let invert_transform = transform.invert().unwrap();

        canvas.set_transform(canvas.transform().pre_concat(transform));
        self.as_shader().paint(canvas, rect);
        assert_eq!(old_transform, Transform::identity());
        canvas.set_transform(old_transform);
    }
    fn is_opaque(&self) -> bool {
        self.as_shader().is_opaque()
    }
}
