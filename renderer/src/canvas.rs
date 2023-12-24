use tiny_skia::{Mask, Path, PathBuilder, PixmapMut, Shader, Stroke, Transform};

use crate::FontCache;

/// A [`PixmapMut`] backed canvas.
pub struct Canvas<'a> {
    pb: PathBuilder,
    pub(crate) fonts: Option<&'a mut FontCache>,
    transform: Transform,
    pixmap: PixmapMut<'a>,
    mask: Option<&'a Mask>,
}

impl<'a> Canvas<'a> {
    /// Create a new [`Canvas`].
    pub fn new(pixmap: PixmapMut<'a>, fonts: Option<&'a mut FontCache>) -> Self {
        Self {
            pb: PathBuilder::new(),
            fonts,
            transform: Transform::identity(),
            pixmap,
            mask: None,
        }
    }

    /// Retrieves the [`PathBuilder`].
    pub fn get_path_builder(&mut self) -> PathBuilder {
        std::mem::replace(&mut self.pb, PathBuilder::new())
    }

    /// Fill a [`Path`].
    pub fn fill_path(&mut self, path: Path, shader: Shader, transform: Transform) {
        self.pixmap.fill_path(
            &path,
            &tiny_skia::Paint {
                shader,
                blend_mode: tiny_skia::BlendMode::SourceOver,
                anti_alias: true,
                force_hq_pipeline: false,
            },
            tiny_skia::FillRule::EvenOdd,
            transform.post_concat(self.transform),
            self.mask,
        );
        self.pb = path.clear();
    }

    /// Fill a [`Path`] without aliasing.
    pub fn fill_no_alias_path(&mut self, path: Path, shader: Shader, transform: Transform) {
        self.pixmap.fill_path(
            &path,
            &tiny_skia::Paint {
                shader,
                blend_mode: tiny_skia::BlendMode::SourceOver,
                anti_alias: false,
                force_hq_pipeline: false,
            },
            tiny_skia::FillRule::EvenOdd,
            transform.post_concat(self.transform),
            self.mask,
        );
        self.pb = path.clear();
    }

    /// Clear a [`Path`].
    pub(crate) fn clear_path(&mut self, path: Path, shader: Shader, transform: Transform) {
        self.pixmap.fill_path(
            &path,
            &tiny_skia::Paint {
                shader,
                blend_mode: tiny_skia::BlendMode::Clear,
                anti_alias: false,
                force_hq_pipeline: false,
            },
            tiny_skia::FillRule::Winding,
            transform.post_concat(self.transform),
            self.mask,
        );
        self.pb = path.clear();
    }

    /// Stroke a [`Path`].
    pub fn stroke_path(
        &mut self,
        path: Path,
        stroke: &Stroke,
        shader: Shader,
        transform: Transform,
    ) {
        self.pixmap.stroke_path(
            &path,
            &tiny_skia::Paint {
                shader,
                blend_mode: tiny_skia::BlendMode::SourceOver,
                anti_alias: true,
                force_hq_pipeline: false,
            },
            stroke,
            transform.post_concat(self.transform),
            self.mask,
        );
        self.pb = path.clear();
    }
}
