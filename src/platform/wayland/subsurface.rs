use std::{cell::RefCell, rc::Rc, str::FromStr};

use renderer::{tiny_skia::PixmapMut, Canvas};
use sntk_core::{
    context::Context,
    platform::PlatformHandle,
    shader::Shader,
    style::identity::Identifiers,
    widget::{BoxConstraints, Widget},
    ChangeFlags, MouseButton, Pointer, WindowState,
};

use scene::{
    alloc::Alloc,
    rect::{Point, Size},
    Scene,
};
use vanilla::{
    shell::{
        subsurface::{SubsurfaceHandler, ZOrder},
        CallbackQueueWeak,
    },
    smithay_client_toolkit::{
        reexports::client::Proxy,
        seat::pointer::{CursorIcon, PointerEventKind},
    },
    surface::SurfaceId,
};

use super::WaylandContext;

type SurfaceState = Rc<RefCell<sntk_core::platform::Subsurface>>;

/// A window popup.
pub struct Subsurface<T> {
    callback_queue: CallbackQueueWeak,
    widget: Box<dyn Widget<T>>,
    size: Size<u32>,
    pub(super) scene: Scene<Shader>,
}
struct SntkSubsurfaceHandle<'a, T> {
    subsurface: &'a vanilla::shell::subsurface::SubsurfaceHandle<'a>,
    adapter: &'a super::WindowAdapter<T>,
}

pub struct SubsurfaceParams {
    pub callback_queue: CallbackQueueWeak,
    pub zorder: ZOrder,
}

impl<T> PlatformHandle<T> for SntkSubsurfaceHandle<'_, T> {
    fn close(&self) {
        self.subsurface.callback_queue.request_close()
    }
    fn hide(&self) {
        self.subsurface
            .callback_queue
            .request(vanilla::shell::Command::Unmap)
    }
    fn set_cursor(&self, cursor: &str) {
        if let Ok(cursor_icon) = CursorIcon::from_str(cursor) {
            if let Some(cursor) = self.subsurface.globals.cursor.as_ref() {
                if let Err(err) = cursor.set_cursor(&self.subsurface.globals.conn, cursor_icon) {
                    eprintln!("{:?}", err)
                }
            }
        }
    }
    fn spawn_window(&self, params: &dyn std::any::Any, widget: Box<dyn Widget<T>>) {
        super::spawn_window(
            self.adapter,
            self.subsurface.wl_surface(),
            None,
            Size::default(),
            params,
            widget,
        )
    }
}

impl<T> sntk_core::platform::SubsurfaceHandle<T> for SntkSubsurfaceHandle<'_, T> {
    fn configure(&self, _configure: sntk_core::platform::Subsurface) {
        todo!()
    }
    fn sync(&self) {
        self.subsurface
            .callback_queue
            .map(SurfaceId::new(&self.subsurface.parent_surface))
            .request_sync();
    }
}

impl<T> Subsurface<T> {
    /// Create a new [`Subsurface`].
    pub(crate) fn new_inner(widget: Box<dyn Widget<T>>, callback_queue: CallbackQueueWeak) -> Self {
        let mut scene = Scene::new(Alloc::new());
        scene
            .builder()
            .push(scene::rect::Rect::default(), Shader::Clear); // We put a simple root shader so there's damage on the first frame.
        Self {
            widget,
            scene,
            callback_queue,
            size: Size::default(),
        }
    }
}

impl<T> Subsurface<T> {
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
        if flags.intersects(ChangeFlags::STYLE) {
            flags |=
                self.widget
                    .lifecycle(&sntk_core::LifeCycle::Style, &Identifiers::new(), cx, data)
        }
        if flags.contains(ChangeFlags::LAYOUT) {
            let Size { w, h } = self.size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.widget.layout(&bc, cx).to_int();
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
            self.widget.layout(&bc, cx).to_int();
        }
        flags
    }
}

impl<T> SubsurfaceHandler<WaylandContext<T>> for Subsurface<T> {
    fn configure(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::shell::subsurface::SubsurfaceHandle,
        configure: vanilla::event::SubsurfaceConfigure,
    ) {
        subsurface.wl_subsurface.set_sync();

        if let Some((x, y)) = configure.position {
            subsurface.wl_subsurface.set_position(x, y);
        }

        self.size = configure.new_size.unwrap_or(self.size.into()).into();

        let handle = SntkSubsurfaceHandle {
            subsurface,
            adapter: &cx.adapter,
        };

        let mut context = Context::new(
            sntk_core::platform::ShellType::Subsurface(&handle),
            &mut cx.fonts,
        );

        let mut flags = self.event(
            sntk_core::Event::Configure(WindowState::empty()),
            ChangeFlags::LAYOUT | ChangeFlags::PAINT,
            &mut context,
            &mut cx.data,
        );

        if configure.new_size.is_none() {
            flags |= self.lifecycle(
                sntk_core::LifeCycle::WidgetAdded,
                ChangeFlags::empty(),
                &mut context,
                &mut cx.data,
            );
        };

        if configure.new_size.is_none() {
            return;
        }

        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, subsurface)
        }
        // TO-DO: Properly implement animation
        if flags.contains(ChangeFlags::ANIMATE) {
            subsurface.callback_queue.request_frame()
        }
        subsurface.callback_queue.request_commit();
    }
    fn paint(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::shell::subsurface::SubsurfaceHandle,
    ) {
        let Size { w, h } = self.size;

        let mut scene = self.scene.builder();

        let root = scene::rect::Rect::new(0., 0., w as f32, h as f32);

        scene.push(root, Shader::Clear);

        self.widget.paint(&root, &mut scene.fork());

        if w * h == 0 {
            subsurface.surface_state.attach(None, 0, 0);
            subsurface.wl_surface().commit();
            return;
        } else if !scene.is_dirty() && subsurface.surface_state.wl_buffer.borrow().is_some() {
            subsurface.wl_surface().commit();
            return;
        }

        match cx.pool.create_buffer(
            w as i32,
            w as i32 * 4,
            h as i32,
            &subsurface.surface_state.surface_id(),
            vanilla::smithay_client_toolkit::reexports::client::protocol::wl_shm::Format::Abgr8888,
        ) {
            Ok((_, wl_buffer, buf)) => {
                let pixmap = PixmapMut::from_bytes(buf, w, h).unwrap();
                let mut canvas = Canvas::new(pixmap, Some(&mut cx.fonts));

                if subsurface.surface_state.wl_buffer.borrow().as_ref() != Some(wl_buffer) {
                    self.scene.full_paint(&mut canvas);
                } else {
                    self.scene.clear(&mut canvas);
                    self.scene.paint(&mut canvas);
                }

                for rect in self.scene.drain_damage().map(|r| r.to_int()) {
                    subsurface
                        .wl_surface()
                        .damage(rect.x, rect.y, rect.w, rect.h);
                }

                subsurface.surface_state.attach(Some(wl_buffer), 0, 0);
                subsurface.wl_surface().commit();
            }
            Err(err) => match err {
                vanilla::smithay_client_toolkit::shm::multi::PoolError::Overlap => {
                    cx.pool.remove(&subsurface.surface_state.surface_id());
                    self.paint(cx, subsurface);
                }
                vanilla::smithay_client_toolkit::shm::multi::PoolError::InUse => {
                    subsurface.callback_queue.request_paint(); // Request a new frame event.
                }
                _ => {}
            },
        }
    }
    fn pointer(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::shell::subsurface::SubsurfaceHandle,
        pointer: vanilla::event::Pointer,
    ) {
        subsurface.wl_subsurface.set_desync();

        let x = pointer.position.0 as f32;
        let y = pointer.position.1 as f32;

        let kind = pointer.kind;

        let pointer: Pointer;

        let handle = SntkSubsurfaceHandle {
            subsurface,
            adapter: &cx.adapter,
        };

        match kind {
            PointerEventKind::Enter { serial } => {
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
            _ => {
                pointer = Pointer::Move;
            }
        }

        let mut context = Context::new(
            sntk_core::platform::ShellType::Subsurface(&handle),
            &mut cx.fonts,
        );

        let flags = self.event(
            sntk_core::Event::Pointer(Point::new(x, y), pointer),
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, subsurface)
        }
        if flags.contains(ChangeFlags::ANIMATE) {
            subsurface.callback_queue.request_frame()
        }
    }
    fn frame(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::shell::subsurface::SubsurfaceHandle,
        delay: u32,
    ) {
        if delay > 0 {
            subsurface.wl_subsurface.set_sync();
        } else {
            subsurface.wl_subsurface.set_desync();
        }

        let handle = SntkSubsurfaceHandle {
            subsurface,
            adapter: &cx.adapter,
        };

        let mut context = Context::new(
            sntk_core::platform::ShellType::Subsurface(&handle),
            &mut cx.fonts,
        );

        let flags = self.event(
            sntk_core::Event::Animate { delay },
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, subsurface);
        }
        if flags.contains(ChangeFlags::ANIMATE) {
            subsurface.callback_queue.request_frame()
        }
    }
}
