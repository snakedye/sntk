use std::{cell::RefCell, rc::Rc};

use vanilla::event::SubsurfaceConfigure;

use crate::platform;

use super::*;

/// Represents a layer in the windowing system, allowing the creation of subsurfaces
/// using a builder function.
pub struct Layer<F> {
    /// The optional builder function used to create subsurfaces.
    pub builder: Option<F>,

    /// The state of the surface associated with the layer.
    pub callback_queue: vanilla::shell::CallbackQueueHandle,
}

impl<F> Layer<F> {
    /// Creates a new layer with the provided builder function.
    ///
    /// # Parameters
    ///
    /// - `builder`: A function that takes a mutable reference to a generic type `T` and returns
    ///              a boxed trait object implementing the `Widget` trait for `T`.
    ///
    /// # Returns
    ///
    /// A new `Layer` with the specified builder function and default subsurface state.
    pub fn new<T>(builder: F) -> Self
    where
        F: FnOnce(&T) -> Box<dyn Widget<T>>,
    {
        Self {
            // Store the provided builder function for creating subsurfaces.
            builder: Some(builder),

            // Initialize the state with the default subsurface state wrapped in an `Rc<RefCell>`.
            callback_queue: vanilla::shell::CallbackQueueHandle::new(),
        }
    }
}

impl<T, F> Widget<T> for Layer<F>
where
    T: Application,
    F: FnOnce(&T) -> Box<dyn Widget<T>>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        if let Some(f) = self.builder.take() {
            let widget = f(data);
            cx.platform().spawn_window(
                &platform::wayland::subsurface::SubsurfaceParams {
                    callback_queue: self.callback_queue.downgrade(),
                    zorder: vanilla::shell::subsurface::ZOrder::Above,
                },
                widget,
            );
            return ChangeFlags::ANIMATE;
        } else if let Event::Animate { delay } = event {
            return ChangeFlags::PAINT;
        }
        ChangeFlags::empty()
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        if let Some(callback_queue) = self.callback_queue.get() {
            callback_queue.request(vanilla::shell::Command::Subsurface(
                vanilla::shell::SubsurfaceCommand::Configure(SubsurfaceConfigure {
                    position: Some((rect.x as i32, rect.y as i32)),
                    new_size: Some((rect.w as u32, rect.h as u32)),
                    parent_size: (None, None),
                }),
            ));
        }
    }
}
