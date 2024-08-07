use std::cell::RefCell;
use std::rc::{Rc, Weak};

use cosmic_text::{Buffer, FontSystem, SwashCache};
use scene::shader::Shader;
use tiny_skia::{Color, Paint, Path, PathBuilder};

use crate::Canvas;

/// Caches for handling fonts in a GUI application.
pub struct FontCache {
    /// Font system used for managing fonts.
    pub font_system: FontSystem,
    /// Cache for swash rendering.
    pub swash_cache: SwashCache,
}

impl FontCache {
    /// Create a new [`FontCache`].
    pub fn new() -> Self {
        let font_system = FontSystem::new();
        let swash_cache = SwashCache::new();
        Self {
            font_system,
            swash_cache,
        }
    }
    /// Retrieve the [`cosmic_text::Command`] of the matching [`CacheKey`].
    pub fn get_commands(
        &mut self,
        cache_key: cosmic_text::CacheKey,
    ) -> Option<&[cosmic_text::Command]> {
        self.swash_cache
            .get_outline_commands(&mut self.font_system, cache_key)
    }
}

pub(crate) fn command_to_path(
    mut pb: PathBuilder,
    y_offset: f32,
    commands: &[cosmic_text::Command],
) -> Option<Path> {
    if !commands.is_empty() {
        match &commands[0] {
            cosmic_text::Command::LineTo(vec) => {
                pb.line_to(vec.x, y_offset - vec.y);
            }
            cosmic_text::Command::CurveTo(vec1, vec2, vec3) => {
                pb.cubic_to(
                    vec1.x,
                    y_offset - vec1.y,
                    vec2.x,
                    y_offset - vec2.y,
                    vec3.x,
                    y_offset - vec3.y,
                );
            }
            cosmic_text::Command::MoveTo(vec) => {
                pb.move_to(vec.x, y_offset - vec.y);
            }
            cosmic_text::Command::QuadTo(vec1, vec2) => {
                pb.quad_to(vec1.x, y_offset - vec1.y, vec2.x, y_offset - vec2.y);
            }
            cosmic_text::Command::Close => pb.close(),
        }
        command_to_path(pb, y_offset, &commands[1..])
    } else {
        pb.finish()
    }
}

#[derive(Clone, Debug)]
pub struct TextBuffer {
    buf: Weak<RefCell<Buffer>>,
    color: super::Color,
}

impl From<&'_ Rc<RefCell<Buffer>>> for TextBuffer {
    fn from(buf: &'_ Rc<RefCell<Buffer>>) -> Self {
        TextBuffer {
            buf: Rc::downgrade(buf),
            color: Color::BLACK.into(),
        }
    }
}

impl TextBuffer {
    pub fn new(buf: &Rc<RefCell<Buffer>>) -> Self {
        buf.into()
    }
    pub fn with_color(mut self, color: impl Into<super::Color>) -> Self {
        self.color = color.into();
        self
    }
}

impl PartialEq for TextBuffer {
    fn eq(&self, other: &Self) -> bool {
        Weak::upgrade(&self.buf)
            .map(|buf| Rc::as_ptr(&buf) == Weak::as_ptr(&other.buf) && !buf.borrow().redraw())
            .unwrap_or_default()
    }
}

impl Shader<Canvas<'_>> for TextBuffer {
    fn is_opaque(&self) -> bool {
        false
    }
    fn paint(&self, canvas: &mut Canvas<'_>, rect: scene::rect::Rect) {
        if let Some(buf) = Weak::upgrade(&self.buf) {
            let buf = buf.borrow();
            let glyph_iter = buf.layout_runs().flat_map(|layout| {
                layout
                    .glyphs
                    .iter()
                    .map(move |glyph| glyph.physical((rect.x, rect.y + layout.line_y), 1.))
            });
            for glyph in glyph_iter {
                let pb = canvas.get_path_builder();
                let commands = canvas
                    .fonts
                    .as_mut()
                    .unwrap()
                    .get_commands(glyph.cache_key)
                    .expect("Failed to find the glyph!");
                // let y_offset = buf.metrics().line_height - buf.metrics().font_size;
                if let Some(path) = command_to_path(pb, 0., commands) {
                    let paint = Paint {
                        shader: tiny_skia::Shader::SolidColor(self.color.unwrap()),
                        blend_mode: tiny_skia::BlendMode::SourceOver,
                        anti_alias: true,
                        force_hq_pipeline: false,
                    };
                    canvas.fill_path(
                        path,
                        paint,
                        tiny_skia::Transform::from_translate(glyph.x as f32, glyph.y as f32),
                    );
                }
            }
        }
    }
}
