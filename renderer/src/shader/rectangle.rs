use tiny_skia::{Paint, Stroke};

use super::*;

#[derive(Debug, Clone, Copy, PartialEq)]
/// A rectangle fill [`Shader`].
pub struct Fill {
    pub color: Color,
    pub radii: [f32; 4],
}

impl Default for Fill {
    fn default() -> Self {
        Self {
            color: Color::default(),
            radii: [0.; 4],
        }
    }
}

impl Fill {
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = color.into();
        self
    }

    pub fn radii(mut self, radii: [f32; 4]) -> Self {
        self.radii = radii;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
/// A rectangle stroke [`Shader`].
pub struct Border {
    pub width: f32,
    pub color: Color,
    pub radii: [f32; 4],
}

impl Default for Border {
    fn default() -> Self {
        Border {
            width: 1.0,              // Default width
            color: Color::default(), // Default color
            radii: [0.0; 4],         // Default radii
        }
    }
}

impl Border {
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = color.into();
        self
    }

    pub fn radii(mut self, radii: [f32; 4]) -> Self {
        self.radii = radii;
        self
    }
}

pub(crate) fn path(mut pb: PathBuilder, rect: Rect, radii: [f32; 4]) -> Option<Path> {
    let Rect { x, y, w, h } = rect;
    let [tl, tr, br, bl] = radii.map(|r| r.min(w).min(h));

    pb.move_to(x, y + tl);

    // Top left corner
    pb.cubic_to(x, y + tl, x, y, x + tl, y);

    // Top edge
    pb.line_to(x + w - tr, y);

    // Top right corner
    pb.cubic_to(x + w - tr, y, x + w, y, x + w, y + tr);

    // Right edge
    pb.line_to(x + w, y + h - br);

    // Bottom right corner
    pb.cubic_to(x + w, y + h - br, x + w, y + h, x + w - br, y + h);

    // Bottom edge
    pb.line_to(x + bl, y + h);

    // Bottom left corner
    pb.cubic_to(x + bl, y + h, x, y + h, x, y + h - bl);

    pb.close();
    pb.finish()
}

impl<'a> Shader<Canvas<'a>> for Fill {
    fn is_opaque(&self) -> bool {
        self.color.unwrap().is_opaque()
    }
    fn paint(&self, canvas: &mut Canvas<'a>, rect: scene::rect::Rect) {
        if let Some(path) = path(canvas.get_path_builder(), rect, self.radii) {
            let paint = Paint {
                shader: tiny_skia::Shader::SolidColor(self.color.unwrap()),
                blend_mode: tiny_skia::BlendMode::SourceOver,
                anti_alias: true,
                force_hq_pipeline: false,
            };
            canvas.fill(path, paint, tiny_skia::Transform::identity());
        }
    }
    fn clear(&self, canvas: &mut Canvas<'a>, rect: scene::rect::Rect) {
        if let Some(path) = path(canvas.get_path_builder(), rect, [0.; 4]) {
            let paint = Paint {
                shader: tiny_skia::Shader::SolidColor(self.color.unwrap()),
                blend_mode: tiny_skia::BlendMode::SourceOver,
                anti_alias: false,
                force_hq_pipeline: false,
            };
            canvas.fill(path, paint, tiny_skia::Transform::identity());
        }
    }
}

impl<'a> Shader<Canvas<'a>> for Border {
    fn is_opaque(&self) -> bool {
        false
    }
    fn paint(&self, canvas: &mut Canvas<'a>, rect: scene::rect::Rect) {
        if let Some(path) = path(canvas.get_path_builder(), rect, self.radii) {
            let paint = Paint {
                shader: tiny_skia::Shader::SolidColor(self.color.unwrap()),
                blend_mode: tiny_skia::BlendMode::SourceOver,
                anti_alias: true,
                force_hq_pipeline: false,
            };
            let mut stroke = Stroke::default();
            stroke.line_cap = tiny_skia::LineCap::Square;
            stroke.width = self.width;
            canvas.stroke(
                path,
                &stroke,
                paint,
                tiny_skia::Transform::identity(), // .post_translate(self.width, self.width)
                                                  // .pre_scale(1. - self.width / rect.w, 1. - self.width / rect.h),
            );
        }
    }
    fn clear(&self, _canvas: &mut Canvas<'a>, _rect: scene::rect::Rect) {}
}
