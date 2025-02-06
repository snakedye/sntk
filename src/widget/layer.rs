use std::sync::{atomic::AtomicBool, Arc, RwLock, Weak};

use renderer::Canvas;
use sntk_core::{shader::CustomShader, style::identity::OwnedIdent};
use vanilla::{event::SubsurfaceConfigure, shell::CallbackQueueHandle};

use crate::platform;

use super::*;

/// Represents a layer in the windowing system, allowing the creation of subsurfaces
/// using a builder function.
pub struct Layer<W> {
    /// The optional builder function used to create subsurfaces.
    widget: Option<LayerInner<W>>,
    /// The lock used to synchronize access to the layer.
    lock: Arc<AtomicBool>,
    /// The list of identifiers associated with the layer.
    idents: Arc<RwLock<Vec<OwnedIdent>>>,
    /// The shader used to configure subsurfaces.
    surface_shader: Arc<SubsurfaceShader>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerSurfaceSyncError;

struct LayerInner<W> {
    widget: Pod<W>,
    idents: Arc<RwLock<Vec<OwnedIdent>>>,
    pub(super) callback_queue: vanilla::shell::CallbackQueueHandle,
    lock: Arc<AtomicBool>,
}

pub fn chain<'a, 't, F, U>(
    this: &'a Identifiers,
    mut items: impl Iterator<Item = &'t OwnedIdent>,
    f: F,
) -> U
where
    F: FnOnce(&Identifiers) -> U,
{
    match items.next() {
        Some(item) => chain(&this.push(item.borrow()), items, f),
        None => f(this),
    }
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
        let idents = Arc::new(RwLock::new(Vec::new()));
        let callback_queue = vanilla::shell::CallbackQueueHandle::new();
        Self {
            // Store the widget displayed on the subsurface.
            widget: Some(LayerInner {
                idents: idents.clone(),
                callback_queue: callback_queue.clone(),
                widget: Pod::new(widget),
                lock: lock.clone(),
            }),
            lock,
            idents,
            surface_shader: SubsurfaceShader::new(callback_queue),
            // callback_queue,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.surface_shader.queue.get().is_some()
    }

    pub fn sync(&self) -> Result<(), LayerSurfaceSyncError> {
        if !self.lock.swap(false, std::sync::atomic::Ordering::Relaxed) {
            self.lock.store(true, std::sync::atomic::Ordering::Relaxed);
            self.surface_shader
                .queue
                .get()
                .inspect(|callback_queue| callback_queue.request_sync());
            return Ok(());
        }

        Err(LayerSurfaceSyncError)
    }
}

impl<T, W> Widget<T> for LayerInner<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        if let Event::Animate { delay: 0 } = event {
            return ChangeFlags::UPDATE | ChangeFlags::STYLE;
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
        if event.contains(LifeCycle::WIDGET_ADDED) {
            if let Some(subsurface) = cx
                .platform()
                .raw_handle()
                .downcast_ref::<vanilla::shell::subsurface::SubsurfaceState>()
            {
                self.callback_queue
                    .set(subsurface.callback_queue.clone())
                    .expect("Failed to set callback queue.");
            }
        }
        chain(idents, self.idents.read().unwrap().iter().rev(), |idents| {
            self.widget.lifecycle(event, idents, cx, data) | ChangeFlags::PAINT
        })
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
            Event::Configure(_) => ChangeFlags::PAINT | ChangeFlags::READ | ChangeFlags::STYLE,
            _ => ChangeFlags::READ,
        }
    }
    fn update(&mut self, _cx: &mut Context<T>, _data: &T) -> ChangeFlags {
        if !self.lock.swap(false, std::sync::atomic::Ordering::Relaxed) {
            self.lock.store(true, std::sync::atomic::Ordering::Relaxed);
            self.surface_shader
                .queue
                .get()
                .inspect(|callback_queue| callback_queue.request_sync());
        }

        ChangeFlags::READ
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        _data: &T,
    ) -> ChangeFlags {
        if let Ok(mut vec) = self.idents.try_write() {
            vec.clear();
            for ident in idents.iter() {
                vec.push(ident.to_owned());
            }
        }
        if event.contains(LifeCycle::STYLE) {
            if let Err(err) = self.sync() {
                log::error!("Failed to synchronize layer surface: {:?}", err);
            }
        }
        if let Some(widget) = self.widget.take() {
            cx.platform().spawn_window(
                &platform::wayland::subsurface::SubsurfaceParams {
                    zorder: vanilla::shell::subsurface::ZOrder::Above,
                },
                Box::new(widget),
            );
        }
        ChangeFlags::READ
    }
    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        scene.add(
            rect.center().into(), // Center the subsurface.
            sntk_core::shader::SntkShader::empty(),
        );
        scene.build(|mut scene| {
            if self.is_alive() {
                scene.add(
                    Rect::new(rect.x, rect.y, rect.w, rect.h),
                    sntk_core::shader::SntkShader::custom(CustomShader::new(
                        SubsurfaceShader::as_dyn(&self.surface_shader),
                    )),
                );
            } else {
                scene.add(
                    Rect::new(rect.x, rect.y, rect.w, rect.h),
                    sntk_core::shader::SntkShader::empty(),
                );
            }
        });
    }
}

// A shader used to configure subsurfaces.
struct SubsurfaceShader {
    queue: CallbackQueueHandle,
}

impl SubsurfaceShader {
    fn new(queue: CallbackQueueHandle) -> Arc<Self> {
        Arc::new(SubsurfaceShader { queue })
    }
    fn as_dyn(t: &Arc<Self>) -> Weak<(dyn for<'a> scene::shader::Shader<Canvas<'a>> + 'static)> {
        let t = Arc::downgrade(t);
        return t;
    }
}

impl<'a> scene::shader::Shader<Canvas<'a>> for SubsurfaceShader {
    fn is_opaque(&self) -> bool {
        false
    }
    fn paint(&self, canvas: &mut Canvas<'a>, rect: scene::rect::Rect) {
        canvas.defer();
        if let Some(queue) = self.queue.get() {
            queue.request(vanilla::shell::Command::Subsurface(
                vanilla::shell::SubsurfaceCommand::Configure(SubsurfaceConfigure {
                    position: Some((rect.x as i32, rect.y as i32)),
                    new_size: Some((rect.w as u32, rect.h as u32)),
                    parent_size: (None, None),
                }),
            ));
        }
    }
}
