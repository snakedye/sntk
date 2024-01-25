use renderer::{scene::rect::Size, tiny_skia::PixmapMut, Canvas};
use scene::{alloc::Alloc, rect::Point, Scene};
use sntk_core::{
    context::Context,
    shader::Shader,
    style::identity::Identifiers,
    widget::{Application, BoxConstraints, Widget},
    ChangeFlags, MouseButton, Pointer, WindowState,
};
use vanilla::{
    smithay_client_toolkit::{
        reexports::protocols::xdg::shell::client::xdg_toplevel::ResizeEdge,
        seat::pointer::PointerEventKind, shell::xdg::XdgSurface,
    },
    window::toplevel::TopLevelHandler,
};

const WINDOW_PADDING: u32 = 20;

use super::context::WaylandContext;

/// Top-level window representation.
pub struct TopLevel<T> {
    size: Size<u32>,
    buf_offset: usize,
    widget: Box<dyn Widget<T>>,
    pub(super) scene: Scene<Shader>,
}

impl<T> TopLevel<T> {
    /// Create a new [`TopLevel`].
    pub(crate) fn new_inner(widget: Box<dyn Widget<T>>) -> Self {
        let mut scene = Scene::new(Alloc::new());
        scene
            .builder()
            .insert(scene::rect::Rect::default(), Shader::Clear); // We put a simple root shader so there's damage on the first frame.
        Self {
            size: Size::new(500, 500),
            buf_offset: 0,
            widget,
            scene,
        }
    }
    /// Create a new [`TopLevel`].
    pub fn new<W>(widget: W) -> Self
    where
        W: Widget<T> + 'static,
        T: Application,
    {
        Self::new_inner(Box::new(widget))
    }
}

impl<T: Application> TopLevel<T> {
    /// Propagate incomming event to the [`Widget`] tree.
    fn event(
        &mut self,
        event: sntk_core::Event,
        flags: ChangeFlags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> sntk_core::Flags<T::Flags> {
        let mut flags = sntk_core::Flags::new(flags) | self.widget.event(&event, cx, data);
        if flags.change().contains(ChangeFlags::UPDATE) {
            flags |= self.widget.update(&flags.other(), cx, data)
        }
        if flags.change().intersects(ChangeFlags::STYLE) {
            flags |=
                self.widget
                    .lifecycle(&sntk_core::LifeCycle::Style, &Identifiers::new(), cx, data)
        }
        if flags.change().contains(ChangeFlags::LAYOUT) {
            let Size { w, h } = self.size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.size = self.widget.layout(&bc, cx).to_int();
        }
        flags
    }
    fn lifecycle(
        &mut self,
        event: sntk_core::LifeCycle,
        flags: ChangeFlags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> sntk_core::Flags<T::Flags> {
        let mut flags = sntk_core::Flags::new(flags)
            | self.widget.lifecycle(&event, &Identifiers::new(), cx, data);
        if flags.change().contains(ChangeFlags::UPDATE) {
            flags |= self.widget.update(&flags.other(), cx, data)
        }
        if flags.change().contains(ChangeFlags::LAYOUT) {
            let Size { w, h } = self.size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.size = self.widget.layout(&bc, cx).to_int();
        }
        flags
    }
}

impl<T: Application> TopLevelHandler<WaylandContext<T>> for TopLevel<T> {
    fn configure(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::window::toplevel::TopLevelHandle,
        configure: vanilla::smithay_client_toolkit::shell::xdg::window::WindowConfigure,
    ) {
        let w = configure.new_size.0.map(|w| w.get()).unwrap_or(self.size.w);
        let h = configure.new_size.1.map(|h| h.get()).unwrap_or(self.size.h);

        toplevel.xdg_window.set_max_size(configure.suggested_bounds);

        let handle = super::WaylandWindowHandle {
            handle: &toplevel.handle,
            adapter: &cx.adapter,
            xdg_surface: Some(toplevel.xdg_window.xdg_surface()),
            wl_surface: &toplevel.wl_surface(),
            size: self.size,
        };

        let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

        let state = WindowState::from_bits_retain(configure.state.bits());

        let size = Size::new(w, h);

        let mut flags;

        if configure.new_size.0.zip(configure.new_size.1).is_none() {
            self.size = size;
            flags = self.lifecycle(
                sntk_core::LifeCycle::WidgetAdded,
                ChangeFlags::LAYOUT | ChangeFlags::PAINT,
                &mut context,
                &mut cx.data,
            );
            flags |= self.lifecycle(
                sntk_core::LifeCycle::Style,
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

        if flags.change().contains(ChangeFlags::PAINT) {
            self.paint(cx, toplevel)
        }
        // TO-DO: Properly implement animation
        if flags.change().contains(ChangeFlags::ANIMATE) {
            toplevel.handle.frame()
        }
    }
    fn pointer(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::window::toplevel::TopLevelHandle,
        pointer: vanilla::event::Pointer,
    ) {
        let x = pointer.position.0 as f32;
        let y = pointer.position.1 as f32;
        let w = self.size.w as f32;
        let h = self.size.h as f32;

        let kind = pointer.kind;

        let pointer: Pointer;

        match kind {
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
                    } else if x > w {
                        if y < padding {
                            edges = Some(ResizeEdge::TopRight);
                        } else if y > h + padding {
                            edges = Some(ResizeEdge::BottomRight);
                        } else {
                            edges = Some(ResizeEdge::Right);
                        }
                    } else if y < padding {
                        edges = Some(ResizeEdge::Top);
                    } else if y > h {
                        edges = Some(ResizeEdge::Bottom);
                    }
                    if let Some(edges) = edges {
                        toplevel
                            .xdg_window
                            .resize(cx.seat.as_ref().unwrap(), serial, edges)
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
            PointerEventKind::Leave { serial } => pointer = Pointer::Leave,
            _ => {
                pointer = Pointer::Move;
            }
        }

        let handle = super::WaylandWindowHandle {
            handle: &toplevel.handle,
            adapter: &cx.adapter,
            xdg_surface: Some(toplevel.xdg_window.xdg_surface()),
            wl_surface: &toplevel.wl_surface(),
            size: self.size,
        };

        let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

        let flags = self.event(
            sntk_core::Event::Pointer(
                Point::new(x - WINDOW_PADDING as f32, y - WINDOW_PADDING as f32),
                pointer,
            ),
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.change().contains(ChangeFlags::PAINT) {
            self.paint(cx, toplevel)
        }
        if flags.change().contains(ChangeFlags::ANIMATE) {
            toplevel.handle.frame()
        }
    }
    fn paint(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::window::toplevel::TopLevelHandle,
    ) {
        let Size { w, h } = self.size;

        let mut scene = self.scene.builder();

        scene.insert(
            scene::rect::Rect::new(
                0.,
                0.,
                (w + 2 * WINDOW_PADDING) as f32,
                (h + 2 * WINDOW_PADDING) as f32,
            ),
            renderer::shader::ClearShader.into(),
        );

        self.widget.paint(
            &scene::rect::Rect::new(
                WINDOW_PADDING as f32,
                WINDOW_PADDING as f32,
                w as f32,
                h as f32,
            ),
            &mut scene.fork(),
        );

        if !scene.is_dirty() {
            return;
        }
        match cx.pool.create_buffer(
            (w + 2 * WINDOW_PADDING) as i32,
            (w + 2 * WINDOW_PADDING) as i32 * 4,
            (h + 2 * WINDOW_PADDING) as i32,
            &toplevel.surface_state.id(),
            vanilla::smithay_client_toolkit::reexports::client::protocol::wl_shm::Format::Abgr8888,
        ) {
            Ok((offset, wl_buf, buf)) => {
                let pixmap =
                    PixmapMut::from_bytes(buf, w + 2 * WINDOW_PADDING, h + 2 * WINDOW_PADDING)
                        .unwrap();
                let mut canvas = Canvas::new(pixmap, Some(&mut cx.fonts));

                if offset != self.buf_offset {
                    self.buf_offset = offset;
                    self.scene.full_paint(&mut canvas);
                } else {
                    self.scene.clear(&mut canvas);
                    self.scene.paint(&mut canvas);
                }

                for rect in self.scene.drain_damage().map(|r| r.to_int()) {
                    toplevel.wl_surface().damage(rect.x, rect.y, rect.w, rect.h);
                }

                toplevel
                    .xdg_window
                    .set_window_geometry(WINDOW_PADDING, WINDOW_PADDING, w, h);
                toplevel.wl_surface().attach(Some(wl_buf), 0, 0);
                toplevel.wl_surface().commit();
            }
            Err(err) => match err {
                vanilla::smithay_client_toolkit::shm::multi::PoolError::Overlap => {
                    cx.pool.remove(&toplevel.surface_state.id());
                    self.paint(cx, toplevel);
                }
                vanilla::smithay_client_toolkit::shm::multi::PoolError::InUse => {
                    toplevel.handle.paint(); // Request a new frame event.
                }
                _ => {}
            },
        }
    }
    fn frame(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::window::toplevel::TopLevelHandle,
        delay: u32, // The delay between the previous and the current frame.
    ) {
        let handle = super::WaylandWindowHandle {
            handle: &toplevel.handle,
            adapter: &cx.adapter,
            xdg_surface: Some(toplevel.xdg_window.xdg_surface()),
            wl_surface: &toplevel.wl_surface(),
            size: self.size,
        };
        
        let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

        let flags = self.event(
            sntk_core::Event::Animate { delay },
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.change().contains(ChangeFlags::PAINT) {
            self.paint(cx, toplevel)
        }
        if flags.change().contains(ChangeFlags::ANIMATE) {
            toplevel.handle.frame()
        }
    }
    fn enter(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::window::toplevel::TopLevelHandle,
    ) {
    }
}
