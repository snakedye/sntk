use tiny_skia::{Mask, Paint, Path, PathBuilder, PixmapMut, Stroke, Transform};

use crate::FontCache;

/// A struct representing a canvas for drawing operations.
pub struct Canvas<'a> {
    /// A flag signaling whether or not the surface should be commited.
    defer: bool,
    /// The path builder used for constructing paths on the canvas.
    pb: PathBuilder,
    /// An optional reference to the font cache for text rendering.
    pub(crate) fonts: Option<&'a mut FontCache>,
    /// The transformation matrix applied to the canvas.
    transform: Transform,
    /// The mutable pixmap used as the drawing surface.
    pixmap: PixmapMut<'a>,
    /// An optional reference to the mask applied to restrict drawing.
    mask: Option<&'a Mask>,
}

impl<'a> Canvas<'a> {
    /// Create a new [`Canvas`].
    pub fn new(pixmap: PixmapMut<'a>, fonts: Option<&'a mut FontCache>) -> Self {
        Self {
            defer: false,
            pb: PathBuilder::new(),
            fonts,
            transform: Transform::identity(),
            pixmap,
            mask: None,
        }
    }

    // Commit the surface.
    pub fn is_defered(&self) -> bool {
        self.defer
    }

    // Defer the surface commit.
    pub fn defer(&mut self) {
        self.defer = true;
    }

    /// Gets the current transformation matrix.
    pub fn transform(&self) -> Transform {
        self.transform
    }

    /// Sets a new transformation matrix.
    pub fn set_transform(&mut self, transform: Transform) {
        self.transform = transform;
    }

    /// Retrieves the [`PathBuilder`].
    pub fn get_path_builder(&mut self) -> PathBuilder {
        std::mem::replace(&mut self.pb, PathBuilder::new())
    }

    /// Fill a [`Path`].
    pub fn fill(&mut self, path: Path, paint: Paint, transform: Transform) {
        self.pixmap.fill_path(
            &path,
            &paint,
            tiny_skia::FillRule::EvenOdd,
            transform.post_concat(self.transform),
            self.mask,
        );
        self.pb = path.clear();
    }

    /// Stroke a [`Path`].
    pub fn stroke(&mut self, path: Path, stroke: &Stroke, paint: Paint, transform: Transform) {
        self.pixmap.stroke_path(
            &path,
            &paint,
            stroke,
            transform.post_concat(self.transform),
            self.mask,
        );
        self.pb = path.clear();
    }
}
