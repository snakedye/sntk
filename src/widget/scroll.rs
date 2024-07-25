use sntk_core::{platform::SubsurfaceHandle, Pointer};

use super::*;

/// A widget whose content can be scrolled.
pub struct Scroll<W> {
    widget: W,
    offset: Vec2D<i32>,
    size: Size<u32>,
}

impl<W> Scroll<W> {
    /// Creates a new `Scroll` widget with the specified widget.
    pub fn new(widget: W) -> Layer<Self> {
        Layer::new(Scroll {
            widget,
            offset: Default::default(),
            size: Default::default(),
        })
    }
    /// Configures the subsurface with the current offset and size.
    fn configure<T>(&self, subsurface: &dyn SubsurfaceHandle<T>) {
        subsurface.transform(
            Rect::new(
                self.offset.x,
                self.offset.y,
                self.size.w as i32,
                self.size.h as i32,
            ),
            Size::new(self.size.w as i32, self.size.h as i32),
        );
    }
}

impl<T, W: Widget<T>> Widget<T> for Scroll<W> {
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        match event {
            Event::Pointer(_, Pointer::XAxisScroll { absolute, discrete }) => {
                let step = if *absolute > 0. {
                    *absolute as i32
                } else {
                    *discrete * -10
                };
                self.offset.x = (self.offset.x + step).clamp(0, self.size.w as i32);
                return ChangeFlags::LAYOUT;
            }
            Event::Pointer(_, Pointer::YAxisScroll { absolute, discrete }) => {
                let step = if *absolute != 0. {
                    *absolute as i32
                } else {
                    *discrete * -10
                };
                self.offset.y = (self.offset.y + step).clamp(0, self.size.h as i32);
                return ChangeFlags::LAYOUT;
            }
            _ => {}
        }

        self.widget.event(
            &event
                .pointer()
                .map(|(point, pointer)| {
                    Event::Pointer(
                        point + Vec2D::new(self.offset.x as f32, self.offset.y as f32),
                        pointer,
                    )
                })
                .unwrap_or(*event),
            cx,
            data,
        )
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.widget.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        // println!("{:?}", event);
        self.widget.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        if bc.max.w * bc.max.h != 0. {
            self.size = bc.max.to_int();
            self.configure(cx.subsurface().unwrap());
        }
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
