use sntk_core::WindowState;
use vanilla::shell::ToplevelCommand;

use super::*;

/// A header bar, typically placed at the top of a window.
pub struct Headerbar<W> {
    /// The underlying widget contained within the header bar.
    widget: Layer<HeaderbarInner<W>>,
}

impl<W> Headerbar<W> {
    pub fn new(widget: W) -> Self {
        Headerbar {
            widget: Layer::new(HeaderbarInner { widget }),
        }
    }
}

impl<T, W> Widget<T> for Headerbar<W>
where
    W: Widget<T> + 'static,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        if let Event::Configure(flags) = event {
            if !flags.contains(WindowState::RESIZING) {
                return self.widget.event(event, cx, data) | ChangeFlags::UPDATE;
            }
        }
        self.widget.event(event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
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

/// A header bar, typically placed at the top of a window.
struct HeaderbarInner<W> {
    /// The underlying widget contained within the header bar.
    widget: W,
}

impl<T, W> Widget<T> for HeaderbarInner<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        match event {
            Event::Pointer(position, sntk_core::Pointer::Press { serial, button }) => {
                if let Some(state) = cx
                    .platform()
                    .raw_handle()
                    .downcast_ref::<vanilla::shell::subsurface::SubsurfaceState>()
                {
                    match button {
                        MouseButton::Left => {
                            let command = ToplevelCommand::Move(*serial);
                            state
                                .callback_queue
                                .request(vanilla::shell::Command::Toplevel(command));
                        }
                        MouseButton::Right => {
                            let command = ToplevelCommand::SystemMenu {
                                serial: *serial,
                                position: (position.x as i32, position.y as i32),
                            };
                            state
                                .callback_queue
                                .request(vanilla::shell::Command::Toplevel(command));
                        }
                        _ => {}
                    }
                }
            }
            Event::Animate { delay: 0 } | Event::Configure(_) => {
                return ChangeFlags::STYLE | ChangeFlags::PAINT;
            }
            _ => {}
        }
        self.widget.event(event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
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
