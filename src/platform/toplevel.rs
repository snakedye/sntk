use renderer::{scene::rect::Size, tiny_skia::PixmapMut, Canvas};
use scene::rect::Point;
use sntk_core::{
    context::Context,
    style::identity::Identifiers,
    widget::{Application, BoxConstraints, Widget},
    ChangeFlags, LifeCycle, MouseButton, Pointer, WindowState,
};
use vanilla::{
    smithay_client_toolkit::{
        reexports::protocols::xdg::shell::client::xdg_toplevel::ResizeEdge,
        seat::pointer::PointerEventKind, shell::xdg::XdgSurface,
    },
    window::toplevel::TopLevelHandler,
};

pub const WINDOW_PADDING: u32 = 10;

use super::context::WaylandContext;

/// A **sntk** [`TopLevelHandler`].
pub struct TopLevel<T> {
    size: Size<u32>,
    buf_offset: usize,
    widget: Box<dyn Widget<T>>,
}

impl<T> TopLevel<T> {
    /// Create a new [`TopLevel`].
    pub(crate) fn new_inner(widget: Box<dyn Widget<T>>) -> Self {
        Self {
            size: Size::new(500, 500),
            buf_offset: 0,
            widget,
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
        let mut flags =
            sntk_core::Flags::from_change(flags) | self.widget.event(&event, cx, data).into();
        if flags.change().contains(ChangeFlags::UPDATE) {
            flags |= self.widget.update(&flags.other(), cx, data)
        }
        if flags.change().intersects(ChangeFlags::LIFECYCLE) {
            todo!("I'm not sure its possible after an event!")
            // flags = flags | self.widget.lifecycle(&flags.other(), &mut cx, data)
        }
        if flags.change().contains(ChangeFlags::LAYOUT) {
            let Size { w, h } = self.size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.size = self.widget.layout(&bc, cx).to_int();
            // if self.size != size {
            //     todo!("Add Paint Flag!")
            // }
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
        let mut flags = sntk_core::Flags::from_change(flags)
            | self
                .widget
                .lifecycle(&event, &Identifiers::new(), cx, data)
                .into();
        if flags.change().contains(ChangeFlags::UPDATE) {
            flags |= self.widget.update(&flags.other(), cx, data)
        }
        if flags.change().contains(ChangeFlags::LAYOUT) {
            let Size { w, h } = self.size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.size = self.widget.layout(&bc, cx).to_int();
            // if self.size != size {
            //     todo!("Add Paint Flag!")
            // }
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

        let handle = super::WaylandHandle::new(toplevel.handle.clone(), cx.adapter.clone());

        let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

        let state = WindowState::from_bits_retain(configure.state.bits());

        let size = Size::new(w, h);

        let flags;

        if configure.new_size.0.zip(configure.new_size.1).is_none() {
            self.size = size;
            flags = self.lifecycle(
                sntk_core::LifeCycle::WidgetAdded,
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
                            .window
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
            _ => {
                pointer = Pointer::Move;
            }
        }

        let handle = super::WaylandHandle::new(toplevel.handle.clone(), cx.adapter.clone());
        let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

        let flags = self.event(
            sntk_core::Event::Pointer(Point::new(x, y), pointer),
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.change().contains(ChangeFlags::PAINT) {
            self.paint(cx, toplevel)
        }
    }
    fn paint(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::window::toplevel::TopLevelHandle,
    ) {
        let Size { w, h } = self.size;
        let handle = super::WaylandHandle::new(toplevel.handle.clone(), cx.adapter.clone());
        match cx.pool.create_buffer(
            (w + 2 * WINDOW_PADDING) as i32,
            (w + 2 * WINDOW_PADDING) as i32 * 4,
            (h + 2 * WINDOW_PADDING) as i32,
            &toplevel.surface.id(),
            vanilla::smithay_client_toolkit::reexports::client::protocol::wl_shm::Format::Abgr8888,
        ) {
            Ok((offset, wl_buf, buf)) => {
                let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

                let mut scene = cx.scene.builder();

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
                    &mut context,
                    &mut scene,
                );

                let pixmap =
                    PixmapMut::from_bytes(buf, w + 2 * WINDOW_PADDING, h + 2 * WINDOW_PADDING)
                        .unwrap();
                let mut canvas = Canvas::new(pixmap, Some(&mut cx.fonts));

                if offset != self.buf_offset {
                    self.buf_offset = offset;
                    cx.scene.full_paint(&mut canvas);
                } else {
                    cx.scene.clear(&mut canvas);
                    cx.scene.paint(&mut canvas);
                }

                for rect in cx.scene.get_damage().map(|r| r.to_int()) {
                    toplevel.surface().damage(rect.x, rect.y, rect.w, rect.h);
                }

                toplevel
                    .window
                    .set_window_geometry(WINDOW_PADDING, WINDOW_PADDING, w, h);
                toplevel.surface().attach(Some(wl_buf), 0, 0);
                toplevel.surface().commit();
            }
            Err(err) => match err {
                vanilla::smithay_client_toolkit::shm::multi::PoolError::Overlap => {
                    cx.pool.remove(&toplevel.surface.id());
                    self.paint(cx, toplevel);
                }
                vanilla::smithay_client_toolkit::shm::multi::PoolError::InUse => {
                    toplevel.handle.frame(); // Request a new frame event.
                }
                _ => {}
            },
        }
    }
    fn frame(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::window::toplevel::TopLevelHandle,
        time: u32, // The delay between the previous and the current frame.
    ) {
        self.paint(cx, toplevel)
    }
    fn visit(
        &mut self,
        cx: &mut WaylandContext<T>,
        toplevel: &vanilla::window::toplevel::TopLevelHandle,
    ) {
    }
}
