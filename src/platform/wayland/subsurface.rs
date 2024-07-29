use std::str::FromStr;

use renderer::{tiny_skia::PixmapMut, Canvas};
use sntk_core::{
    context::Context,
    platform::{PlatformHandle, SubsurfaceHandle},
    shader::SntkShader,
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
    smithay_client_toolkit::seat::pointer::{CursorIcon, PointerEventKind},
    surface::SurfaceId,
};

use super::WaylandContext;

/// A window popup.
pub struct Subsurface<T> {
    widget: Box<dyn Widget<T>>,
    size: Size<u32>,
    surface_size: Size<u32>,
    pub(super) scene: Scene<SntkShader>,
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
        self.subsurface.callback_queue.request_commit();
        self.subsurface
            .callback_queue
            .request(vanilla::shell::Command::Unmap);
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
        if let Some(subsurface) = params.downcast_ref() {
            super::spawn_subsurface(
                self.adapter,
                subsurface,
                self.subsurface.wl_surface(),
                widget,
            )
        } else if let Some(toplevel) = params.downcast_ref() {
            super::spawn_toplevel(self.adapter, toplevel, widget)
        }
    }
}

impl<T> sntk_core::platform::SubsurfaceHandle<T> for SntkSubsurfaceHandle<'_, T> {
    fn configure(&self, configure: sntk_core::platform::Subsurface) {
        self.subsurface
            .callback_queue
            .request(vanilla::shell::Command::Subsurface(
                vanilla::shell::SubsurfaceCommand::Configure(vanilla::event::SubsurfaceConfigure {
                    position: Some(configure.position.into()),
                    new_size: Some(configure.size.into()),
                    parent_size: (None, None),
                }),
            ));
    }
    fn sync(&self) {
        self.subsurface
            .callback_queue
            .map(SurfaceId::new(&self.subsurface.parent_surface))
            .request_sync();
    }

    fn transform(&self, source: scene::rect::Rect<i32>, destination: Size<i32>) {
        let surface_scale = self.subsurface.surface_state.scale_factor as i32;
        self.subsurface.viewport.set_source(
            source.x as f64,
            source.y as f64,
            source.w.max(destination.w) as f64,
            source.h.max(destination.h) as f64,
        );
        self.subsurface
            .viewport
            .set_destination(destination.w, destination.h);
        self.subsurface.wl_surface().damage_buffer(
            0,
            0,
            destination.w * surface_scale,
            destination.h * surface_scale,
        );
        self.subsurface.callback_queue.request_commit();
        // self.subsurface.wl_surface().commit();
    }
}

impl<T> Subsurface<T> {
    /// Create a new [`Subsurface`].
    pub(crate) fn new_inner(widget: Box<dyn Widget<T>>) -> Self {
        Self {
            widget,
            scene: Scene::new(Alloc::new()),
            size: Size::default(),
            surface_size: Size::default(),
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
            let Size { w, h } = self.surface_size;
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
            let Size { w, h } = self.surface_size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.size = self.widget.layout(&bc, cx).to_int();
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
        if let Some((x, y)) = configure.position {
            subsurface.wl_subsurface.set_position(x, y);
        }

        let new_size = configure
            .new_size
            .unwrap_or(self.surface_size.into())
            .into();

        self.surface_size = new_size;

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
            // This is a hack to avoid artifacts.
            handle.configure(sntk_core::platform::Subsurface {
                position: configure
                    .position
                    .map(|(x, y)| Point::new(x, y))
                    .unwrap_or_default(),
                // The size needs to be non-nil.
                size: Size::new(2, 2),
            });
            subsurface.callback_queue.request_paint();
            return;
        };

        subsurface.wl_subsurface.set_sync();

        // TO-DO: Properly implement animation
        if flags.contains(ChangeFlags::ANIMATE) {
            // subsurface.callback_queue.request_frame()
        }
        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, subsurface);
        }
    }
    fn paint(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::shell::subsurface::SubsurfaceHandle,
    ) {
        let Size { w, h } = self.surface_size;

        let surface_scale = subsurface.surface_state.scale_factor;

        let mut scene = self.scene.builder();

        let root = scene::rect::Rect::new(
            0.,
            0.,
            self.surface_size.w as f32,
            self.surface_size.h as f32,
        );

        scene.push(root, SntkShader::clear());

        self.widget.paint(&root, &mut scene.fork());

        scene.finish();

        if w * h == 0 {
            subsurface.surface_state.attach(None, 0, 0);
            subsurface.callback_queue.request_commit();
            return;
        } else if !self.scene.has_damage() {
            subsurface.wl_surface().commit();
            return;
        }

        let (buffer_width, buffer_height) = (w * surface_scale, h * surface_scale);

        match cx.pool.create_buffer(
            buffer_width as i32,
            buffer_width as i32 * 4,
            buffer_height as i32,
            &subsurface.surface_state.surface_id(),
            vanilla::smithay_client_toolkit::reexports::client::protocol::wl_shm::Format::Abgr8888,
        ) {
            Ok((_, wl_buffer, buf)) => {
                let pixmap = PixmapMut::from_bytes(buf, buffer_width, buffer_height).unwrap();
                let mut canvas = Canvas::new(pixmap, Some(&mut cx.fonts));

                canvas.set_transform(renderer::tiny_skia::Transform::from_scale(
                    surface_scale as f32,
                    surface_scale as f32,
                ));

                if subsurface.surface_state.wl_buffer.borrow().as_ref() != Some(wl_buffer) {
                    self.scene.full_paint(&mut canvas);
                } else {
                    self.scene.clear(&mut canvas);
                    self.scene.paint(&mut canvas);
                }

                for rect in self.scene.drain_damage().map(|r| r.to_int()) {
                    subsurface.wl_surface().damage_buffer(
                        rect.x * surface_scale as i32,
                        rect.y * surface_scale as i32,
                        rect.w * surface_scale as i32,
                        rect.h * surface_scale as i32,
                    );
                }

                subsurface
                    .wl_surface()
                    .set_buffer_scale(surface_scale as i32);
                subsurface.surface_state.attach(Some(wl_buffer), 0, 0);
                subsurface.wl_surface().commit();
                if !canvas.is_defered() {
                    subsurface.callback_queue.request_commit();
                }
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
        let x = pointer.position.0 as f32;
        let y = pointer.position.1 as f32;

        let kind = pointer.kind;

        let pointer: Pointer;

        let handle = SntkSubsurfaceHandle {
            subsurface,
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
                if !vertical.is_none() {
                    pointer = Pointer::YAxisScroll {
                        absolute: vertical.absolute as f32,
                        discrete: vertical.discrete,
                    }
                } else if !horizontal.is_none() {
                    pointer = Pointer::XAxisScroll {
                        absolute: horizontal.absolute as f32,
                        discrete: horizontal.discrete,
                    }
                } else {
                    pointer = Pointer::Move
                }
            } // _ => {
              //     pointer = Pointer::Move;
              // }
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
            self.paint(cx, subsurface);
            // subsurface.callback_queue.request_commit();
        }
        if flags.contains(ChangeFlags::ANIMATE) {
            subsurface.callback_queue.request_frame();
        }
    }
    fn frame(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::shell::subsurface::SubsurfaceHandle,
        delay: u32,
    ) {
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

        if flags.contains(ChangeFlags::ANIMATE) {
            subsurface.callback_queue.request_frame()
        }
        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, subsurface);
        }
    }

    fn close(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::shell::subsurface::SubsurfaceHandle,
    ) {
        cx.pool.remove(&subsurface.surface_state.surface_id());
    }
}
