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

    let mut cursor = Point::new(x, y);

    let [tl, tr, br, bl] = radii.map(|r| r.min(rect.w).min(rect.h));

    // Positioning the cursor
    cursor.y += tl;
    pb.move_to(cursor.x, cursor.y);

    // Drawing the outline
    pb.cubic_to(
        cursor.x,
        cursor.y,
        cursor.x,
        cursor.y - tl,
        {
            cursor.x += tl;
            cursor.x
        },
        {
            cursor.y -= tl;
            cursor.y
        },
    );
    pb.line_to(
        {
            cursor.x = x + w - tr;
            cursor.x
        },
        cursor.y,
    );
    pb.cubic_to(
        cursor.x,
        cursor.y,
        cursor.x + tr,
        cursor.y,
        {
            cursor.x += tr;
            cursor.x
        },
        {
            cursor.y += tr;
            cursor.y
        },
    );
    pb.line_to(cursor.x, {
        cursor.y = y + h - br;
        cursor.y
    });
    pb.cubic_to(
        cursor.x,
        cursor.y,
        cursor.x,
        cursor.y + br,
        {
            cursor.x -= br;
            cursor.x
        },
        {
            cursor.y += br;
            cursor.y
        },
    );
    pb.line_to(
        {
            cursor.x = x + bl;
            cursor.x
        },
        cursor.y,
    );
    pb.cubic_to(
        cursor.x,
        cursor.y,
        cursor.x - bl,
        cursor.y,
        {
            cursor.x -= bl;
            cursor.x
        },
        {
            cursor.y -= bl;
            cursor.y
        },
    );

    // Closing path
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
            canvas.fill_path(path, paint, tiny_skia::Transform::identity());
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
            canvas.fill_path(path, paint, tiny_skia::Transform::identity());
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
            canvas.stroke_path(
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
