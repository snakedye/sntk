use std::{cell::RefCell, rc::Rc};

use renderer::{tiny_skia::PixmapMut, Canvas};
use sntk_core::{
    context::Context,
    shader::Shader,
    style::identity::Identifiers,
    widget::{Application, BoxConstraints, Widget},
    ChangeFlags, MouseButton, Pointer,
};

use scene::{
    alloc::Alloc,
    rect::{Point, Size},
    Scene,
};
use vanilla::{
    smithay_client_toolkit::seat::pointer::PointerEventKind, window::subsurface::ViewportHandler,
};

use super::WaylandContext;

type SurfaceState = Rc<RefCell<sntk_core::window::Subsurface>>;

/// A window popup.
pub struct Subsurface<T> {
    buf_offset: usize,
    surface_state: SurfaceState,
    widget: Box<dyn Widget<T>>,
    pub(super) scene: Scene<Shader>,
}

impl<T> Subsurface<T> {
    /// Create a new [`Subsurface`].
    pub(crate) fn new_inner(widget: Box<dyn Widget<T>>, state: SurfaceState) -> Self {
        let mut scene = Scene::new(Alloc::new());
        scene
            .builder()
            .insert(scene::rect::Rect::default(), Shader::Clear); // We put a simple root shader so there's damage on the first frame.
        Self {
            widget,
            scene,
            buf_offset: 0,
            surface_state: state,
        }
    }
}

impl<T: Application> Subsurface<T> {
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
            let Size { w, h } = self.surface_state.borrow().size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.widget.layout(&bc, cx).to_int();
        }
        flags
    }
    /// Propagate lifecycle event to the [`Widget`] tree.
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
            let Size { w, h } = self.surface_state.borrow().size;
            let bc = BoxConstraints::tight(w as f32, h as f32);
            self.widget.layout(&bc, cx).to_int();
        }
        flags
    }
}

impl<T: Application> ViewportHandler<WaylandContext<T>> for Subsurface<T> {
    fn configure(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::window::subsurface::SubsurfaceHandle,
        configure: vanilla::event::SimpleConfigure,
    ) {
        let Point { x, y } = self.surface_state.borrow().position;
        subsurface.set_position(x, y);

        if let Some((w, h)) = configure.new_size {
            self.surface_state.borrow_mut().size = Size::new(w, h)
        }

        let handle = super::WaylandWindowHandle {
            handle: &subsurface.handle,
            adapter: &cx.adapter,
            xdg_surface: None,
            wl_surface: &subsurface.wl_surface(),
            size: self.surface_state.borrow().size,
        };

        let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

        let lifecycle = if self.scene.alloc().len() == 1 {
            sntk_core::LifeCycle::WidgetAdded
        } else {
            sntk_core::LifeCycle::Style
        };

        let flags = self.lifecycle(
            lifecycle,
            ChangeFlags::LAYOUT | ChangeFlags::PAINT,
            &mut context,
            &mut cx.data,
        );

        if flags.change().contains(ChangeFlags::PAINT) {
            self.paint(cx, subsurface)
        }
        // TO-DO: Properly implement animation
        if flags.change().contains(ChangeFlags::ANIMATE) {
            subsurface.handle.frame()
        }
    }
    fn paint(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::window::subsurface::SubsurfaceHandle,
    ) {
        let Size { w, h } = self.surface_state.borrow().size;

        let mut scene = self.scene.builder();

        let root = scene::rect::Rect::new(0., 0., w as f32, h as f32);

        scene.insert(root, renderer::shader::ClearShader.into());

        self.widget.paint(&root, &mut scene.fork());

        if !scene.is_dirty() {
            return;
        }

        match cx.pool.create_buffer(
            w as i32,
            w as i32 * 4,
            h as i32,
            &subsurface.surface_state.id(),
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
                    subsurface
                        .wl_surface()
                        .damage(rect.x, rect.y, rect.w, rect.h);
                }

                subsurface.wl_surface().attach(Some(wl_buf), 0, 0);
                subsurface.wl_surface().commit();
            }
            Err(err) => match err {
                vanilla::smithay_client_toolkit::shm::multi::PoolError::Overlap => {
                    cx.pool.remove(&subsurface.surface_state.id());
                    self.paint(cx, subsurface);
                }
                vanilla::smithay_client_toolkit::shm::multi::PoolError::InUse => {
                    subsurface.handle.paint(); // Request a new frame event.
                }
                _ => {}
            },
        }
    }
    fn pointer(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::window::subsurface::SubsurfaceHandle,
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
            handle: &subsurface.handle,
            adapter: &cx.adapter,
            wl_surface: &subsurface.wl_surface(),
            xdg_surface: None,
            size: self.surface_state.borrow().size,
        };

        let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

        let flags = self.event(
            sntk_core::Event::Pointer(Point::new(x, y), pointer),
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.change().contains(ChangeFlags::PAINT) {
            self.paint(cx, subsurface)
        }
    }
    fn frame(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::window::subsurface::SubsurfaceHandle,
        delay: u32,
    ) {
        let handle = super::WaylandWindowHandle {
            handle: &subsurface.handle,
            adapter: &cx.adapter,
            xdg_surface: None,
            wl_surface: &subsurface.wl_surface(),
            size: self.surface_state.borrow().size,
        };
        
        let mut context = Context::new(&handle, &cx.stylesheet, &mut cx.fonts);

        let flags = self.event(
            sntk_core::Event::Animate { delay },
            ChangeFlags::empty(),
            &mut context,
            &mut cx.data,
        );

        if flags.change().contains(ChangeFlags::PAINT) {
            self.paint(cx, subsurface)
        }
        if flags.change().contains(ChangeFlags::ANIMATE) {
            subsurface.handle.frame()
        }
    }
    fn enter(
        &mut self,
        cx: &mut WaylandContext<T>,
        subsurface: &vanilla::window::subsurface::SubsurfaceHandle,
    ) {
    }
}
