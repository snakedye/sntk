mod canvas;
pub mod shader;

pub use canvas::Canvas;
pub use shader::text::FontCache;

pub use cosmic_text;
pub use scene;
pub use tiny_skia;

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc};

    use crate::{
        canvas::Canvas,
        shader::{rectangle, TextBuffer},
        FontCache,
    };

    use cosmic_text::{Buffer, Metrics};
    use scene::{alloc, rect::Rect, Scene};
    use tiny_skia::Pixmap;

    const ROOT: &'static str = env!("CARGO_MANIFEST_DIR");

    fn fmt_path(dest: &str) -> PathBuf {
        let mut p = PathBuf::from(ROOT);
        p.push(dest);
        p
    }

    #[test]
    fn canvas_full_paint() {
        let alloc = alloc::Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut builder = scene.builder();

        let width = 50;

        for i in (0..(500 - width)).step_by(100) {
            let rect = rectangle::Fill::default()
                .color((223, 224, 92, 1.))
                .radii([0.; 4]);

            builder.insert(Rect::new(i as f32, 0., width as f32, 100.), rect);
        }

        let mut pixmap = Pixmap::new(500, 100).unwrap();

        let mut canvas = Canvas::new(pixmap.as_mut(), None);

        scene.full_paint(&mut canvas);

        pixmap.save_png(fmt_path("test/full_paint.png")).unwrap();
    }

    #[test]
    fn canvas_damage_paint() {
        let alloc = alloc::Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut builder = scene.builder();

        let width = 50;

        for i in (0..(500 - width)).step_by(100) {
            let rect = rectangle::Fill::default()
                .color((223, 224, 92, 1.))
                .radii([0.; 4]);

            builder.insert(Rect::new(i as f32, 0., width as f32, 100.), rect);
        }

        let mut pixmap = Pixmap::new(500, 100).unwrap();

        let mut canvas = Canvas::new(pixmap.as_mut(), None);

        scene.full_paint(&mut canvas);

        let mut builder = scene.builder();

        for i in (0..(500 - width)).step_by(100) {
            let rect;
            if i >= 300 {
                rect = rectangle::Fill::default().color("#ffffffff").radii([5.; 4]);
            } else {
                rect = rectangle::Fill::default()
                    .color((223, 224, 92, 1.))
                    .radii([0.; 4]);
            }

            builder.insert(Rect::new(i as f32, 0., width as f32, 100.), rect);
        }

        scene.paint(&mut canvas);

        assert_eq!(scene.get_damage().count(), 2);

        pixmap.save_png(fmt_path("test/paint.png")).unwrap();
    }

    #[test]
    fn canvas_damage_clear() {
        let alloc = alloc::Alloc::new();
        let mut scene = Scene::new(alloc);

        let bg = rectangle::Fill::default()
            .color((0, 0, 0, 1.))
            .radii([0.; 4]);

        let mut builder = scene.builder();

        builder.insert(Rect::new(0., 0., 500., 100.), bg);

        let width = 50;

        for i in (0..(500 - width)).step_by(100) {
            let rect = rectangle::Fill::default()
                .color((223, 224, 92, 1.))
                .radii([0.; 4]);

            builder.insert(Rect::new(i as f32, 0., width as f32, 100.), rect);
        }

        let mut pixmap = Pixmap::new(500, 100).unwrap();

        let mut canvas = Canvas::new(pixmap.as_mut(), None);

        scene.full_paint(&mut canvas);

        let mut builder = scene.builder();

        builder.insert(Rect::new(0., 0., 500., 100.), bg);

        for i in (0..(500 - width)).step_by(100) {
            let rect;
            if i >= 300 {
                rect = rectangle::Fill::default().color("#ffffffff").radii([5.; 4]);
            } else {
                rect = rectangle::Fill::default()
                    .color((223, 224, 92, 1.))
                    .radii([0.; 4]);
            }

            builder.insert(Rect::new(i as f32, 0., width as f32, 100.), rect);
        }

        scene.clear(&mut canvas);

        assert_eq!(scene.get_damage().count(), 2);

        pixmap.save_png(fmt_path("test/clear.png")).unwrap();
    }

    #[test]
    fn paint_text() {
        let alloc = alloc::Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut fc = FontCache::new();

        let mut buf = Buffer::new_empty(Metrics::new(20., 35.));
        buf.set_text(
            &mut fc.font_system,
            "Hello World!",
            cosmic_text::Attrs::new(),
            cosmic_text::Shaping::Basic,
        );
        buf.set_size(&mut fc.font_system, 100., 35.);
        buf.shape_until_scroll(&mut fc.font_system);
        let buf = Rc::new(RefCell::new(buf));
        let text_buf = TextBuffer::new(&buf);

        let mut pixmap = Pixmap::new(500, 100).unwrap();

        let mut canvas = Canvas::new(pixmap.as_mut(), Some(&mut fc));

        let mut builder = scene.builder();

        for rect in [
            Rect::new(10., 20., 100., 35.),
            Rect::new(100., 50., 100., 35.),
        ] {
            builder.insert(rect, text_buf.clone());
        }

        scene.full_paint(&mut canvas);

        assert!(buf.borrow().redraw());

        pixmap.save_png(fmt_path("test/text.png")).unwrap();
    }
}
