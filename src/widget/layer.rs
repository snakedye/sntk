use std::sync::{atomic::AtomicBool, Arc, OnceLock};

use sntk_core::shader::Function;
use vanilla::{event::SubsurfaceConfigure, shell::CallbackQueue};

use crate::platform;

use super::*;

/// Represents a layer in the windowing system, allowing the creation of subsurfaces
/// using a builder function.
pub struct Layer<W> {
    /// The optional builder function used to create subsurfaces.
    widget: Option<LayerInner<W>>,

    lock: Arc<AtomicBool>,

    pub(super) callback_queue: vanilla::shell::CallbackQueueHandle,
}

struct LayerInner<W> {
    widget: Pod<W>,

    lock: Arc<AtomicBool>,
}

impl<W> Layer<W> {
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
    pub fn new(widget: W) -> Self {
        let lock = Arc::new(AtomicBool::new(false));
        Self {
            // Store the widget displayed on the subsurface.
            widget: Some(LayerInner {
                widget: Pod::new(widget),
                lock: lock.clone(),
            }),
            lock,
            callback_queue: vanilla::shell::CallbackQueueHandle::new(),
        }
    }

    pub fn is_alive(&self) -> bool {
        self.callback_queue.get().is_some()
    }
}

impl<T, W> Widget<T> for LayerInner<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        if let Event::Animate { delay } = event {
            if *delay == 0 {
                return ChangeFlags::UPDATE | ChangeFlags::READ;
            }
        }
        self.widget.event(event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        if !self.lock.swap(false, std::sync::atomic::Ordering::Relaxed) {
            self.lock.store(true, std::sync::atomic::Ordering::Relaxed);
            cx.subsurface().unwrap().sync();
        }
        self.widget.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.widget.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}

impl<T, W> Widget<T> for Layer<W>
where
    W: Widget<T> + 'static,
{
    fn event(&mut self, event: &Event, _cx: &mut Context<T>, _data: &mut T) -> ChangeFlags {
        match event {
            Event::Animate { delay } => {
                if *delay == 0 {
                    ChangeFlags::READ | ChangeFlags::UPDATE
                } else {
                    ChangeFlags::PAINT | ChangeFlags::READ
                }
            }
            Event::Configure(_) => ChangeFlags::PAINT | ChangeFlags::READ,
            _ => ChangeFlags::READ,
        }
    }
    fn update(&mut self, _cx: &mut Context<T>, _data: &T) -> ChangeFlags {
        if !self.lock.swap(false, std::sync::atomic::Ordering::Relaxed) {
            self.lock.store(true, std::sync::atomic::Ordering::Relaxed);
            self.callback_queue
                .get()
                .inspect(|callback_queue| callback_queue.request_sync());
        }

        ChangeFlags::READ
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        _idents: &Identifiers,
        cx: &mut Context<T>,
        _data: &T,
    ) -> ChangeFlags {
        if let LifeCycle::WidgetAdded = event {
            if let Some(widget) = self.widget.take() {
                cx.platform().spawn_window(
                    &platform::wayland::subsurface::SubsurfaceParams {
                        callback_queue: self.callback_queue.downgrade(),
                        zorder: vanilla::shell::subsurface::ZOrder::Above,
                    },
                    Box::new(widget),
                );
            }
        }
        ChangeFlags::READ
    }
    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        let queue = self
            .callback_queue
            .get()
            .map(|_| self.callback_queue.downgrade().unwrap())
            .unwrap_or_default();
        scene.push(
            Rect::new(rect.x + rect.w / 2., rect.y + rect.h / 2., 0., 0.),
            sntk_core::shader::SntkShader::empty(),
        );
        scene.map(|mut scene| {
            scene.push(
                *rect,
                sntk_core::shader::SntkShader::func(Function::new(queue, |queue, canvas, rect| {
                    canvas.defer();
                    let queue: &OnceLock<CallbackQueue> = queue.downcast_ref().unwrap();
                    if let Some(callback_queue) = queue.get() {
                        callback_queue.request(vanilla::shell::Command::Subsurface(
                            vanilla::shell::SubsurfaceCommand::Configure(SubsurfaceConfigure {
                                position: Some((rect.x as i32, rect.y as i32)),
                                new_size: Some((rect.w as u32, rect.h as u32)),
                                parent_size: (None, None),
                            }),
                        ));
                    }
                })),
            );
        });
    }
}
