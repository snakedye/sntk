use std::str::FromStr;

use renderer::{scene::rect::Size, tiny_skia::PixmapMut, Canvas};
use scene::{alloc::Alloc, rect::Point, Scene};
use sntk_core::{
    context::Context,
    platform::PlatformHandle,
    shader::SntkShader,
    style::identity::Identifiers,
    widget::{BoxConstraints, Widget},
    ChangeFlags, LifeCycle, MouseButton, Pointer,
};
use vanilla::{
    shell::popup::PopupHandler,
    smithay_client_toolkit::{
        seat::pointer::{CursorIcon, PointerEventKind},
        shell::xdg::popup::ConfigureKind,
    },
};

use super::context::WaylandContext;

/// A window popup.
pub struct Popup<T> {
    size: Size<u32>,
    widget: Box<dyn Widget<T>>,
    pub(super) scene: Scene<SntkShader>,
}

struct SntkPopupHandle<'a, T> {
    popup: &'a vanilla::shell::popup::PopupHandle<'a>,
    adapter: &'a super::WindowAdapter<T>,
}

pub struct PopupParams {
    pub config: sntk_core::platform::Popup,
}

impl<T> PlatformHandle<T> for SntkPopupHandle<'_, T> {
    fn close(&self) {
        self.popup.callback_queue.request_close()
    }
    fn hide(&self) {
        self.popup
            .callback_queue
            .request(vanilla::shell::Command::Unmap)
    }
    fn set_cursor(&self, cursor: &str) {
        if let Ok(cursor_icon) = CursorIcon::from_str(cursor) {
            if let Some(cursor) = self.popup.globals.cursor.as_ref() {
                cursor
                    .set_cursor(&self.popup.globals.conn, cursor_icon)
                    .unwrap()
            }
        }
    }
    fn spawn_window(&self, params: &dyn std::any::Any, widget: Box<dyn Widget<T>>) {
        if let Some(subsurface) = params.downcast_ref() {
            super::spawn_subsurface(self.adapter, subsurface, self.popup.wl_surface(), widget)
        }
    }
    fn raw_handle(&self) -> &dyn std::any::Any {
        self.popup.popup_state
    }
}

impl<T> sntk_core::platform::PopupHandle<T> for SntkPopupHandle<'_, T> {}

impl<T> Popup<T> {
    /// Create a new [`Popup`].
    pub(crate) fn new_inner(widget: Box<dyn Widget<T>>) -> Self {
        let mut scene = Scene::new(Alloc::new());
        scene
            .builder()
            .add(scene::rect::Rect::default(), SntkShader::clear()); // We put a simple root shader so there's damage on the first frame.
        Self {
            size: Size::new(0, 0),
            widget,
            scene,
        }
    }
    /// Create a new [`Popup`].
    pub fn new<W>(widget: W) -> Self
    where
        W: Widget<T> + 'static,
    {
        Self::new_inner(Box::new(widget))
    }
}

impl<T> Popup<T> {
    /// Propagate incomming event to the [`Widget`] tree.
    fn event(
        &mut self,
        event: sntk_core::Event,
        mut flags: ChangeFlags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> ChangeFlags {
        flags |= self.widget.event(&event, cx, data);
        if flags.contains(ChangeFlags::UPDATE) {
            flags |= self.widget.update(cx, data)
        }
        let lifecycle = LifeCycle::from_bits_truncate(flags.bits());
        if !lifecycle.is_empty() {
            flags |= self
                .widget
                .lifecycle(&lifecycle, &Identifiers::new(), cx, data);
        }
        if flags.contains(ChangeFlags::LAYOUT) {
            let Size { w, h } = self.size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.size = self.widget.layout(&bc, cx).to_int();
        }
        flags
    }
    fn lifecycle(
        &mut self,
        event: sntk_core::LifeCycle,
        mut flags: ChangeFlags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> ChangeFlags {
        flags |= self.widget.lifecycle(&event, &Identifiers::new(), cx, data);
        if flags.contains(ChangeFlags::UPDATE) {
            flags |= self.widget.update(cx, data)
        }
        if flags.contains(ChangeFlags::LAYOUT) {
            let Size { w, h } = self.size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.size = self.widget.layout(&bc, cx).to_int();
        }
        flags
    }
}

impl<T> PopupHandler<WaylandContext<T>> for Popup<T> {
    fn configure(
        &mut self,
        cx: &mut WaylandContext<T>,
        popup: &vanilla::shell::popup::PopupHandle,
        configure: vanilla::smithay_client_toolkit::shell::xdg::popup::PopupConfigure,
    ) {
        let handle = SntkPopupHandle {
            popup,
            adapter: &cx.adapter,
        };

        let mut context = Context::new(
            sntk_core::platform::ShellType::Popup(&handle),
            &mut cx.fonts,
        );

        let flags;

        self.size = Size::new(
            configure.width.max(0) as u32,
            configure.height.max(0) as u32,
        );

        if let ConfigureKind::Initial = configure.kind {
            flags = self.lifecycle(
                sntk_core::LifeCycle::all(),
                ChangeFlags::LAYOUT | ChangeFlags::PAINT,
                &mut context,
                &mut cx.data,
            );
            popup
                .xdg_positioner
                .set_size(self.size.w as i32, self.size.h as i32);
            popup
                .xdg_popup
                .reposition(&popup.xdg_positioner, ChangeFlags::PAINT.bits() as u32);
        } else {
            let Size { w, h } = self.size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.size = self.widget.layout(&bc, &mut context).to_int();
            flags = ChangeFlags::PAINT;
        }

        // TO-DO: Properly implement animation
        if flags.contains(ChangeFlags::ANIMATE) {
            popup.callback_queue.request_frame()
        }
        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, popup)
        }
    }
    fn pointer(
        &mut self,
        cx: &mut WaylandContext<T>,
        popup: &vanilla::shell::popup::PopupHandle,
        pointer: vanilla::event::Pointer,
    ) {
        let x = pointer.position.0 as f32;
        let y = pointer.position.1 as f32;

        let kind = pointer.kind;

        let pointer: Pointer;

        let handle = SntkPopupHandle {
            popup,
            adapter: &cx.adapter,
        };

        match kind {
            PointerEventKind::Enter { serial: _ } => {
                pointer = Pointer::Move;
                handle.set_cursor("default")
            }
            PointerEventKind::Motion { time: _ } => {
                pointer = Pointer::Move;
            }
            PointerEventKind::Press {
                time: _,
                button,
                serial,
            } => {
                let button = match button % 272 {
                    0 => MouseButton::Left,
                    1 => MouseButton::Right,
                    2 => MouseButton::Middle,
                    n => MouseButton::Extra(n),
                };
                pointer = Pointer::Press { serial, button }
            }
            PointerEventKind::Release { button, serial, .. } => {
                let button = match button % 272 {
                    0 => MouseButton::Left,
                    1 => MouseButton::Right,
                    2 => MouseButton::Middle,
                    n => MouseButton::Extra(n),
                };
                pointer = Pointer::Release { serial, button }
            }
            PointerEventKind::Leave { serial: _ } => pointer = Pointer::Leave,
            PointerEventKind::Axis {
                horizontal,
                vertical,
                ..
            } => {
                if vertical.is_none() {
                    pointer = Pointer::XAxisScroll {
                        absolute: vertical.absolute as f32,
                        discrete: vertical.discrete,
                    }
                } else {
                    pointer = Pointer::YAxisScroll {
                        absolute: horizontal.absolute as f32,
                        discrete: horizontal.discrete,
                    }
                }
            }
        }

        let mut context = Context::new(
            sntk_core::platform::ShellType::Popup(&handle),
            &mut cx.fonts,
        );

        let flags = self.event(
            sntk_core::Event::Pointer(Point::new(x, y), pointer),
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, popup)
        }
    }
    fn paint(&mut self, cx: &mut WaylandContext<T>, popup: &vanilla::shell::popup::PopupHandle) {
        let Size { w, h } = self.size;

        let surface_scale = popup.surface_state.scale_factor;

        let mut scene = self.scene.builder();

        scene.add(
            scene::rect::Rect::new(0., 0., w as f32, h as f32),
            renderer::shader::ClearShader.into(),
        );

        self.widget.paint(
            &scene::rect::Rect::new(0., 0., w as f32, h as f32),
            &mut scene.children(),
        );

        scene.finish();

        if !self.scene.has_damage() && popup.surface_state.wl_buffer.borrow().is_some() {
            return;
        }

        let (buffer_width, buffer_height) = (w * surface_scale, h * surface_scale);

        match cx.pool.create_buffer(
            buffer_width as i32,
            buffer_width as i32 * 4,
            buffer_height as i32,
            &popup.surface_state.surface_id(),
            vanilla::smithay_client_toolkit::reexports::client::protocol::wl_shm::Format::Abgr8888,
        ) {
            Ok((_, wl_buffer, buf)) => {
                let pixmap = PixmapMut::from_bytes(buf, buffer_width, buffer_height).unwrap();
                let mut canvas = Canvas::new(pixmap, Some(&mut cx.fonts));

                canvas.set_transform(renderer::tiny_skia::Transform::from_scale(
                    surface_scale as f32,
                    surface_scale as f32,
                ));

                if popup.surface_state.wl_buffer.borrow().as_ref() == Some(wl_buffer) {
                    self.scene.full_paint(&mut canvas);
                } else {
                    self.scene.clear(&mut canvas);
                    self.scene.paint(&mut canvas);
                }

                for rect in self.scene.drain_damage().map(|r| r.to_int()) {
                    popup.wl_surface().damage(rect.x, rect.y, rect.w, rect.h);
                }

                popup.wl_surface().set_buffer_scale(surface_scale as i32);
                popup.surface_state.attach(Some(wl_buffer), 0, 0);

                if !canvas.is_defered() {
                    popup.wl_surface().commit();
                }
            }
            Err(err) => match err {
                vanilla::smithay_client_toolkit::shm::multi::PoolError::Overlap => {
                    cx.pool.remove(&popup.surface_state.surface_id());
                    self.paint(cx, popup);
                }
                vanilla::smithay_client_toolkit::shm::multi::PoolError::InUse => {
                    popup.callback_queue.request_paint()
                }
                _ => {}
            },
        }
    }
    fn frame(
        &mut self,
        cx: &mut WaylandContext<T>,
        popup: &vanilla::shell::popup::PopupHandle,
        delay: u32, // The delay between the previous and the current frame.
    ) {
        let handle = SntkPopupHandle {
            popup,
            adapter: &cx.adapter,
        };

        let mut context = Context::new(
            sntk_core::platform::ShellType::Popup(&handle),
            &mut cx.fonts,
        );

        let flags = self.event(
            sntk_core::Event::Animate { delay },
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, popup);
            popup.callback_queue.request_commit();
        }
        if flags.contains(ChangeFlags::ANIMATE) {
            popup.callback_queue.request_frame()
        }
    }

    fn close(&mut self, cx: &mut WaylandContext<T>, popup: &vanilla::shell::popup::PopupHandle) {
        cx.pool.remove(&popup.surface_state.surface_id());
    }
}
