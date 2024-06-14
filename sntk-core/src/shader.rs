use std::{any::Any, sync::Weak};

use renderer::{
    scene::{rect::Rect, shader::Shader as SceneShader},
    shader::{rectangle, ClearShader, TextBuffer},
    tiny_skia::Transform,
    Canvas,
};

/// [`SceneShader`] used to paint the [`scene::Scene`].
#[derive(PartialEq, Clone, Debug, Default)]
pub enum Shader {
    Quad {
        transform: Transform,
        shader: rectangle::Fill,
    },
    StrokeQuad {
        transform: Transform,
        shader: rectangle::Border,
    },
    Text(TextBuffer),
    #[default]
    Empty,
    Clear,
    // Surface,
    Func(Function),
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

impl SceneShader<Canvas<'_>> for Function {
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

impl From<rectangle::Fill> for Shader {
    fn from(rectangle: rectangle::Fill) -> Self {
        Shader::Quad {
            transform: Transform::identity(),
            shader: rectangle,
        }
    }
}

impl From<rectangle::Border> for Shader {
    fn from(border: rectangle::Border) -> Self {
        Shader::StrokeQuad {
            transform: Transform::identity(),
            shader: border,
        }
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

impl Shader {
    fn transform(&self) -> Transform {
        match self {
            Self::Quad { transform, .. } => *transform,
            Self::StrokeQuad { transform, .. } => *transform,
            _ => Transform::identity(),
        }
    }
    pub fn as_shader<'a>(&self) -> &dyn SceneShader<Canvas<'a>> {
        match self {
            Self::Quad { shader, .. } => shader,
            Self::StrokeQuad { shader, .. } => shader,
            Self::Text(shader) => shader,
            Self::Func(shader) => shader,
            Self::Clear => &ClearShader,
            // Self::Surface => &SurfaceShader,
            Self::Empty => &(),
        }
    }
}

fn transform_rect(
    rect: renderer::scene::rect::Rect,
    transform: Transform,
) -> renderer::scene::rect::Rect {
    let mut points = rect
        .points()
        .map(|p| renderer::tiny_skia::Point::from_xy(p.x, p.y));
    transform.map_points(&mut points);
    renderer::tiny_skia::Rect::from_points(&points)
        .map(|r| renderer::scene::rect::Rect::new(r.x(), r.y(), r.width(), r.height()))
        .unwrap_or(rect)
}

impl SceneShader<Canvas<'_>> for Shader {
    fn clear(&self, canvas: &mut Canvas<'_>, rect: renderer::scene::rect::Rect) {
        let old_transform = canvas.transform();
        let transform = self.transform();
        // let invert_transform = transform.invert().unwrap();

        canvas.set_transform(canvas.transform().pre_concat(transform));
        self.as_shader().clear(canvas, rect);
        assert_eq!(old_transform, Transform::identity());
        canvas.set_transform(old_transform);
    }
    fn paint(&self, canvas: &mut Canvas<'_>, rect: renderer::scene::rect::Rect) {
        let old_transform = canvas.transform();
        let transform = self.transform();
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
