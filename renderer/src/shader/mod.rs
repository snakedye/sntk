pub mod rectangle;
pub(crate) mod text;

use crate::canvas::Canvas;
use scene::{
    rect::{Point, Rect},
    shader::Shader,
};
use tiny_skia::{Paint, Path, PathBuilder};

pub use text::TextBuffer;

/// A RGBA color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color(tiny_skia::Color);

impl Default for Color {
    fn default() -> Self {
        Self(tiny_skia::Color::TRANSPARENT)
    }
}

impl Color {
    pub fn new(color: tiny_skia::Color) -> Self {
        Self(color)
    }
    pub fn unwrap(self) -> tiny_skia::Color {
        self.0
    }
}

impl From<tiny_skia::Color> for Color {
    fn from(color: tiny_skia::Color) -> Self {
        Color(color)
    }
}

impl From<cosmic_text::Color> for Color {
    fn from(color: cosmic_text::Color) -> Self {
        Color(tiny_skia::Color::from_rgba8(
            color.r(),
            color.g(),
            color.b(),
            color.a(),
        ))
    }
}

impl From<u32> for Color {
    fn from(color: u32) -> Self {
        let color = color.to_le_bytes();
        Color(tiny_skia::Color::from_rgba8(
            color[2], color[1], color[0], color[3],
        ))
    }
}

impl From<&'_ str> for Color {
    fn from(hex: &'_ str) -> Self {
        let hex = hex.trim();
        let mut int = u32::from_str_radix(&hex[1..], 16).unwrap();
        if hex.len() == 7 {
            int |= 0xff000000;
        }
        int.into()
    }
}

impl From<(u8, u8, u8, u8)> for Color {
    fn from(color: (u8, u8, u8, u8)) -> Self {
        Color(tiny_skia::Color::from_rgba8(
            color.0, color.1, color.2, color.3,
        ))
    }
}

impl From<(u8, u8, u8, f32)> for Color {
    fn from(color: (u8, u8, u8, f32)) -> Self {
        Color(tiny_skia::Color::from_rgba8(
            color.0,
            color.1,
            color.2,
            (color.3 * u8::MAX as f32) as u8,
        ))
    }
}

impl From<(f32, f32, f32, f32)> for Color {
    fn from(color: (f32, f32, f32, f32)) -> Self {
        Color(tiny_skia::Color::from_rgba(color.0, color.1, color.2, color.3).unwrap())
    }
}

impl<'a> Shader<Canvas<'a>> for Color {
    fn is_opaque(&self) -> bool {
        true
    }
    fn paint(&self, canvas: &mut Canvas<'a>, rect: Rect) {
        let pb = canvas.get_path_builder();
        if let Some(path) = rectangle::path(pb, rect, [0.; 4]) {
            canvas.fill_path(
                path,
                Paint {
                    shader: tiny_skia::Shader::SolidColor(self.0),
                    blend_mode: tiny_skia::BlendMode::SourceOver,
                    anti_alias: false,
                    force_hq_pipeline: false,
                },
                tiny_skia::Transform::identity(),
            )
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct ClearShader;

impl<'a> Shader<Canvas<'a>> for ClearShader {
    fn is_opaque(&self) -> bool {
        true
    }
    fn paint(&self, canvas: &mut Canvas<'a>, rect: Rect) {
        let pb = canvas.get_path_builder();
        if let Some(path) = rectangle::path(pb, rect, [0.; 4]) {
            canvas.fill_path(
                path,
                Paint {
                    shader: tiny_skia::Shader::SolidColor(tiny_skia::Color::TRANSPARENT),
                    blend_mode: tiny_skia::BlendMode::Clear,
                    anti_alias: false,
                    force_hq_pipeline: false,
                },
                tiny_skia::Transform::identity(),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_from_str() {
        let color = Color::from("#ffffff");
        assert_eq!(color, Color::new(tiny_skia::Color::WHITE));
        let color = Color::from("#ff000000");
        assert_eq!(color, Color::new(tiny_skia::Color::BLACK));
        let color = Color::from("#000000");
        assert_eq!(color, Color::new(tiny_skia::Color::BLACK));
        let color = Color::from("#00000000");
        assert_eq!(color, Color::new(tiny_skia::Color::TRANSPARENT));
    }
}
