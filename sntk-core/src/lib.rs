pub mod context;
mod event;
mod flags;
mod lens;
mod lifecycle;
pub mod shader;
pub mod style;
pub mod widget;
pub mod window;

pub use event::*;
pub use flags::*;
pub use lens::Lens;
pub use lifecycle::LifeCycle;

#[cfg(test)]
mod tests {
    use std::mem::MaybeUninit;

    use renderer::scene::{
        alloc::Alloc,
        rect::{Rect, Size},
        Scene,
    };

    use crate::{
        context::Context,
        shader::Shader,
        widget::{BoxConstraints, Column, Padding, Pod, Widget},
    };

    #[test]
    fn test_layout() {
        let mut widget = Pod::new(Column::new(
            (),
            Padding::new(Shader::Clear).padding([5.; 4]),
        ));

        let maybe_context: MaybeUninit<Context<()>> = MaybeUninit::uninit();

        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);

        let mut builder = scene.builder();

        let size;
        let mut context;

        unsafe {
            // None of the widgets will use the context.
            context = maybe_context.assume_init();
            size = Widget::<()>::layout(
                &mut widget,
                &BoxConstraints::tight(200., 200.),
                &mut context,
            );
        }

        assert_eq!(size, Size::new(200., 200.));

        Widget::<()>::paint(&widget, &Rect::UNBOUNDED, &mut context, &mut builder);

        assert_eq!(scene.alloc().iter().count(), 1);
        assert_eq!(
            scene.alloc().iter().next().map(|e| e.rect()).unwrap(),
            Rect::new(105., 5., 90., 190.)
        );
    }
}
