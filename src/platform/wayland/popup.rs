use renderer::{scene::rect::Size, tiny_skia::PixmapMut, Canvas};
use scene::{alloc::Alloc, rect::Point, Scene};
use sntk_core::{
    context::Context,
    shader::Shader,
    style::identity::Identifiers,
    widget::{Application, BoxConstraints, Widget},
    ChangeFlags, MouseButton, Pointer,
};
use vanilla::{
    smithay_client_toolkit::{seat::pointer::PointerEventKind, shell::xdg::popup::ConfigureKind},
    window::popup::PopupHandler,
};

use super::context::WaylandContext;

/// A window popup.
pub struct Popup<T> {
    size: Size<u32>,
    buf_offset: usize,
    widget: Box<dyn Widget<T>>,
    pub(super) scene: Scene<Shader>,
}

impl<T> Popup<T> {
    /// Create a new [`Popup`].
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
    /// Create a new [`Popup`].
    pub fn new<W>(widget: W) -> Self
    where
        W: Widget<T> + 'static,
        T: Application,
    {
        Self::new_inner(Box::new(widget))
    }
}

impl<T: Application> Popup<T> {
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

impl<T: Application> PopupHandler<WaylandContext<T>> for Popup<T> {
    fn configure(
        &mut self,
        cx: &mut WaylandContext<T>,
        popup: &vanilla::window::popup::PopupHandle,
        configure: vanilla::smithay_client_toolkit::shell::xdg::popup::PopupConfigure,
    ) {
        let w = configure.width;
        let h = configure.height;

        let handle = super::WaylandWindowHandle {
            handle: &popup.handle,
            adapter: &cx.adapter,
            xdg_surface: Some(popup.xdg_popup.xdg_surface()),
            wl_surface: &popup.wl_surface(),
            size: self.size,
        };

        let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

        let size = Size::new(w.max(0) as u32, h.max(0) as u32);

        let mut flags;

        if let ConfigureKind::Initial = configure.kind {
            self.size = size;
            flags = self.lifecycle(
                sntk_core::LifeCycle::WidgetAdded,
                ChangeFlags::LAYOUT | ChangeFlags::PAINT,
                &mut context,
                &mut cx.data,
            );
            flags |= self.lifecycle(
                sntk_core::LifeCycle::Style,
                ChangeFlags::empty(),
                &mut context,
                &mut cx.data,
            );
        } else {
            let Size { w, h } = self.size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.size = self.widget.layout(&bc, &mut context).to_int();
            flags = sntk_core::Flags::new(ChangeFlags::PAINT);
        }

        if flags.change().contains(ChangeFlags::PAINT) {
            self.paint(cx, popup)
        }
        // TO-DO: Properly implement animation
        if flags.change().contains(ChangeFlags::ANIMATE) {
            popup.handle.frame()
        }
    }
    fn pointer(
        &mut self,
        cx: &mut WaylandContext<T>,
        popup: &vanilla::window::popup::PopupHandle,
        pointer: vanilla::event::Pointer,
    ) {
        let x = pointer.position.0 as f32;
        let y = pointer.position.1 as f32;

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
            handle: &popup.handle,
            adapter: &cx.adapter,
            wl_surface: &popup.wl_surface(),
            xdg_surface: Some(popup.xdg_popup.xdg_surface()),
            size: self.size,
        };

        let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

        let flags = self.event(
            sntk_core::Event::Pointer(Point::new(x, y), pointer),
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.change().contains(ChangeFlags::PAINT) {
            self.paint(cx, popup)
        }
    }
    fn paint(&mut self, cx: &mut WaylandContext<T>, popup: &vanilla::window::popup::PopupHandle) {
        let Size { w, h } = self.size;

        let mut scene = self.scene.builder();

        scene.insert(
            scene::rect::Rect::new(0., 0., w as f32, h as f32),
            renderer::shader::ClearShader.into(),
        );

        self.widget.paint(
            &scene::rect::Rect::new(0., 0., w as f32, h as f32),
            &mut scene.fork(),
        );

        if !scene.is_dirty() {
            return;
        }

        match cx.pool.create_buffer(
            w as i32,
            w as i32 * 4,
            h as i32,
            &popup.surface_state.id(),
            vanilla::smithay_client_toolkit::reexports::client::protocol::wl_shm::Format::Abgr8888,
        ) {
            Ok((offset, wl_buf, buf)) => {
                let pixmap = PixmapMut::from_bytes(buf, w, h).unwrap();
                let mut canvas = Canvas::new(pixmap, Some(&mut cx.fonts));

                if offset != self.buf_offset {
                    self.buf_offset = offset;
                    self.scene.full_paint(&mut canvas);
                } else {
                    self.scene.clear(&mut canvas);
                    self.scene.paint(&mut canvas);
                }

                for rect in self.scene.drain_damage().map(|r| r.to_int()) {
                    popup.wl_surface().damage(rect.x, rect.y, rect.w, rect.h);
                }

                popup.wl_surface().attach(Some(wl_buf), 0, 0);
                popup.wl_surface().commit();
            }
            Err(err) => match err {
                vanilla::smithay_client_toolkit::shm::multi::PoolError::Overlap => {
                    cx.pool.remove(&popup.surface_state.id());
                    self.paint(cx, popup);
                }
                vanilla::smithay_client_toolkit::shm::multi::PoolError::InUse => {
                    popup.handle.paint(); // Request a new frame event.
                }
                _ => {}
            },
        }
    }
    fn frame(
        &mut self,
        cx: &mut WaylandContext<T>,
        popup: &vanilla::window::popup::PopupHandle,
        delay: u32, // The delay between the previous and the current frame.
    ) {
        let handle = super::WaylandWindowHandle {
            handle: &popup.handle,
            adapter: &cx.adapter,
            xdg_surface: None,
            wl_surface: &popup.wl_surface(),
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
            self.paint(cx, popup)
        }
        if flags.change().contains(ChangeFlags::ANIMATE) {
            popup.handle.frame()
        }    }
    fn enter(&mut self, cx: &mut WaylandContext<T>, popup: &vanilla::window::popup::PopupHandle) {}
}
