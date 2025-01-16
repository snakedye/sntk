use std::str::FromStr;

use renderer::{scene::rect::Size, tiny_skia::PixmapMut, Canvas};
use scene::{alloc::Alloc, rect::Point, Scene};
use sntk_core::{
    context::Context,
    platform::PlatformHandle,
    shader::SntkShader,
    style::identity::Identifiers,
    widget::{BoxConstraints, Widget},
    ChangeFlags, LifeCycle, MouseButton, Pointer, WindowState,
};
use vanilla::{
    shell::toplevel::TopLevelHandler,
    smithay_client_toolkit::{
        reexports::{
            csd_frame::WindowState as XdgWindowState,
            protocols::xdg::shell::client::xdg_toplevel::ResizeEdge,
        },
        seat::pointer::{CursorIcon, PointerEventKind},
        shell::xdg::XdgSurface,
    },
};

const WINDOW_PADDING: u32 = 20;

use super::context::WaylandContext;

/// Top-level window representation.
pub struct TopLevel<T> {
    size: Size<u32>,
    widget: Box<dyn Widget<T>>,
    pub(super) scene: Scene<SntkShader>,
}

struct SntkToplevelHandle<'a, T> {
    toplevel: &'a vanilla::shell::toplevel::TopLevelHandle<'a>,
    adapter: &'a super::WindowAdapter<T>,
}

impl<T> PlatformHandle<T> for SntkToplevelHandle<'_, T> {
    fn close(&self) {
        self.toplevel.callback_queue.request_close()
    }
    fn hide(&self) {
        self.toplevel
            .callback_queue
            .request(vanilla::shell::Command::Unmap)
    }
    fn set_cursor(&self, cursor: &str) {
        if let Ok(cursor_icon) = CursorIcon::from_str(cursor) {
            if let Some(cursor) = self.toplevel.globals.cursor.as_ref() {
                if let Err(err) = cursor.set_cursor(&self.toplevel.globals.conn, cursor_icon) {
                    eprintln!("{:?}", err)
                }
            }
        }
    }
    fn spawn_window(&self, params: &dyn std::any::Any, widget: Box<dyn Widget<T>>) {
        if let Some(subsurface) = params.downcast_ref() {
            super::spawn_subsurface(self.adapter, subsurface, self.toplevel.wl_surface(), widget)
        } else if let Some(toplevel) = params.downcast_ref() {
            super::spawn_toplevel(self.adapter, toplevel, widget)
        } else if let Some(popup) = params.downcast_ref() {
            super::spawn_popup(self.adapter, self.toplevel, popup, widget)
        }
    }
    fn raw_handle(&self) -> &dyn std::any::Any {
        self.toplevel.toplevel_state
    }
}

impl<T> sntk_core::platform::ToplevelHandle<T> for SntkToplevelHandle<'_, T> {
    fn fullscreen(&self) {
        if self.toplevel.xdg_state.contains(XdgWindowState::FULLSCREEN) {
            self.toplevel.xdg_window.xdg_toplevel().unset_fullscreen();
        } else {
            self.toplevel.xdg_window.xdg_toplevel().set_fullscreen(None);
        }
    }
    fn grab(&self, serial: u32) {
        self.toplevel
            .xdg_window
            .xdg_toplevel()
            ._move(&self.toplevel.globals.seat.seats().next().unwrap(), serial)
    }
    fn maximize(&self) {
        if self.toplevel.xdg_state.contains(XdgWindowState::MAXIMIZED) {
            self.toplevel.xdg_window.xdg_toplevel().unset_maximized();
        } else {
            self.toplevel.xdg_window.xdg_toplevel().set_maximized();
        }
    }
    fn minimize(&self) {
        self.toplevel.xdg_window.xdg_toplevel().set_maximized();
    }
    fn set_title(&self, title: String) {
        self.toplevel.xdg_window.xdg_toplevel().set_title(title)
    }
    fn system_menu(&self, serial: u32, point: Point<i32>) {
        self.toplevel.xdg_window.xdg_toplevel().show_window_menu(
            &self.toplevel.globals.seat.seats().next().unwrap(),
            serial,
            point.x,
            point.y,
        );
    }
}

impl<T> TopLevel<T> {
    /// Create a new [`TopLevel`].
    pub(crate) fn new_inner(widget: Box<dyn Widget<T>>) -> Self {
        let scene = Scene::new(Alloc::new());
        Self {
            size: Size::new(500, 500),
            widget,
            scene,
        }
    }
    /// Create a new [`TopLevel`].
    pub fn new<W>(widget: W) -> Self
    where
        W: Widget<T> + 'static,
    {
        Self::new_inner(Box::new(widget))
    }
}

impl<T> TopLevel<T> {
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

impl<T> TopLevelHandler<WaylandContext<T>> for TopLevel<T> {
    fn configure(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::shell::toplevel::TopLevelHandle,
        configure: vanilla::smithay_client_toolkit::shell::xdg::window::WindowConfigure,
    ) {
        let mut w = configure.new_size.0.map(|w| w.get()).unwrap_or(self.size.w);
        let mut h = configure.new_size.1.map(|h| h.get()).unwrap_or(self.size.h);

        if configure.is_fullscreen() {
            (w, h) = configure.suggested_bounds.unwrap();
        }

        toplevel.xdg_window.set_max_size(configure.suggested_bounds);

        let handle = SntkToplevelHandle {
            toplevel,
            adapter: &cx.adapter,
        };

        let mut context = Context::new(
            sntk_core::platform::ShellType::Toplevel(&handle),
            &mut cx.fonts,
        );

        let state = WindowState::from_bits_retain(configure.state.bits());

        let size = Size::new(w, h);

        let flags;

        if configure.new_size.0.zip(configure.new_size.1).is_none() {
            self.size = size;
            flags = self.lifecycle(
                sntk_core::LifeCycle::all(),
                ChangeFlags::LAYOUT | ChangeFlags::PAINT,
                &mut context,
                &mut cx.data,
            );
        } else {
            let c_flags = self
                .size
                .ne(&size)
                .then(|| {
                    self.size = size;
                    ChangeFlags::PAINT | ChangeFlags::LAYOUT
                })
                .unwrap_or(ChangeFlags::empty());
            flags = self.event(
                sntk_core::Event::Configure(state),
                c_flags,
                &mut context,
                &mut cx.data,
            );
        }

        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, toplevel);
        }

        // TO-DO: Properly implement animation
        if flags.contains(ChangeFlags::ANIMATE) {
            toplevel.callback_queue.request_frame()
        }
    }
    fn paint(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::shell::toplevel::TopLevelHandle,
    ) {
        let Size { w, h } = self.size;

        let surface_scale = toplevel.surface_state.scale_factor;

        let mut scene = self.scene.builder();

        scene.add(
            scene::rect::Rect::new(
                0.,
                0.,
                (w + 2 * WINDOW_PADDING) as f32,
                (h + 2 * WINDOW_PADDING) as f32,
            ),
            SntkShader::clear(),
        );

        self.widget.paint(
            &scene::rect::Rect::new(
                WINDOW_PADDING as f32,
                WINDOW_PADDING as f32,
                w as f32,
                h as f32,
            ),
            &mut scene.children(),
        );

        scene.finish();

        if !self.scene.has_damage() && toplevel.surface_state.wl_buffer.borrow().is_some() {
            return;
        }

        let (buffer_width, buffer_height) = (
            (w + 2 * WINDOW_PADDING) * surface_scale,
            (h + 2 * WINDOW_PADDING) * surface_scale,
        );

        match cx.pool.create_buffer(
            buffer_width as i32,
            buffer_width as i32 * 4,
            buffer_height as i32,
            &toplevel.surface_state.surface_id(),
            vanilla::smithay_client_toolkit::reexports::client::protocol::wl_shm::Format::Abgr8888,
        ) {
            Ok((_, wl_buffer, buf)) => {
                let pixmap = PixmapMut::from_bytes(buf, buffer_width, buffer_height).unwrap();
                let mut canvas = Canvas::new(pixmap, Some(&mut cx.fonts));

                canvas.set_transform(renderer::tiny_skia::Transform::from_scale(
                    surface_scale as f32,
                    surface_scale as f32,
                ));

                if toplevel.surface_state.wl_buffer.borrow().as_ref() != Some(wl_buffer) {
                    self.scene.full_paint(&mut canvas);
                } else {
                    self.scene.clear(&mut canvas);
                    self.scene.paint(&mut canvas);
                }

                for rect in self.scene.drain_damage().map(|r| r.to_int()) {
                    toplevel.wl_surface().damage(rect.x, rect.y, rect.w, rect.h);
                }

                toplevel.xdg_window.set_window_geometry(
                    WINDOW_PADDING * surface_scale,
                    WINDOW_PADDING * surface_scale,
                    w * surface_scale,
                    h * surface_scale,
                );
                toplevel.wl_surface().set_buffer_scale(surface_scale as i32);
                toplevel.surface_state.attach(Some(wl_buffer), 0, 0);

                if !canvas.is_defered() {
                    toplevel.wl_surface().commit();
                }
            }
            Err(err) => match err {
                vanilla::smithay_client_toolkit::shm::multi::PoolError::Overlap => {
                    cx.pool.remove(&toplevel.surface_state.surface_id());
                    self.paint(cx, toplevel);
                }
                vanilla::smithay_client_toolkit::shm::multi::PoolError::InUse => {
                    toplevel.callback_queue.request_paint(); // Request a new frame event.
                }
                _ => {}
            },
        }
    }
    fn pointer(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::shell::toplevel::TopLevelHandle,
        pointer: vanilla::event::Pointer,
    ) {
        let x = pointer.position.0 as f32;
        let y = pointer.position.1 as f32;
        let w = self.size.w as f32;
        let h = self.size.h as f32;

        let kind = pointer.kind;

        let pointer: Pointer;

        let handle = SntkToplevelHandle {
            toplevel,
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
                if let MouseButton::Left = button {
                    let padding = WINDOW_PADDING as f32;
                    let mut edges = None;
                    if x < padding {
                        if y < padding {
                            edges = Some(ResizeEdge::TopLeft);
                        } else if y > h + padding {
                            edges = Some(ResizeEdge::BottomLeft);
                        } else {
                            edges = Some(ResizeEdge::Left);
                        }
                    } else if x > w + padding {
                        if y < padding {
                            edges = Some(ResizeEdge::TopRight);
                        } else if y > h + padding {
                            edges = Some(ResizeEdge::BottomRight);
                        } else {
                            edges = Some(ResizeEdge::Right);
                        }
                    } else if y < padding {
                        edges = Some(ResizeEdge::Top);
                    } else if y > h + padding {
                        edges = Some(ResizeEdge::Bottom);
                    }
                    if let Some(edges) = edges {
                        toplevel.xdg_window.resize(
                            &toplevel.globals.seat.seats().next().unwrap(),
                            serial,
                            edges,
                        )
                    }
                }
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
            // To keep the popup button highlighted.
            PointerEventKind::Leave { serial: _ } => pointer = Pointer::Move,
            PointerEventKind::Axis {
                horizontal,
                vertical,
                ..
            } => {
                if horizontal.is_none() {
                    pointer = Pointer::YAxisScroll {
                        absolute: vertical.absolute as f32,
                        discrete: vertical.discrete,
                    }
                } else {
                    pointer = Pointer::XAxisScroll {
                        absolute: horizontal.absolute as f32,
                        discrete: horizontal.discrete,
                    }
                }
            }
        }

        let mut context = Context::new(
            sntk_core::platform::ShellType::Toplevel(&handle),
            &mut cx.fonts,
        );

        let flags = self.event(
            sntk_core::Event::Pointer(
                Point::new(x - WINDOW_PADDING as f32, y - WINDOW_PADDING as f32),
                pointer,
            ),
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.contains(ChangeFlags::ANIMATE) {
            toplevel.callback_queue.request_frame()
        }
        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, toplevel);
        }
    }

    fn frame(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::shell::toplevel::TopLevelHandle,
        delay: u32, // The delay between the previous and the current frame.
    ) {
        let handle = SntkToplevelHandle {
            toplevel,
            adapter: &cx.adapter,
        };

        let mut context = Context::new(
            sntk_core::platform::ShellType::Toplevel(&handle),
            &mut cx.fonts,
        );

        let flags = self.event(
            sntk_core::Event::Animate { delay },
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.contains(ChangeFlags::PAINT) {
            self.paint(cx, toplevel);
        }
        if flags.contains(ChangeFlags::ANIMATE) {
            toplevel.callback_queue.request_frame()
        }
    }

    fn close(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::shell::toplevel::TopLevelHandle,
    ) {
        cx.pool.remove(&toplevel.surface_state.surface_id());
    }
}
