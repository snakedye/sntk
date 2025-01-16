use std::{cell::Cell, marker::PhantomData};

use super::*;
use crate::platform::wayland::popup::PopupParams;
use sntk_core::{platform::Popup as PopupConfig, ChangeFlags, MouseButton, Pointer};

/// Represents a popup widget that can be triggered by specific events.
pub struct Popup<F, W, P> {
    f: F,
    widget: W,
    size: Size<i32>,
    rect: Cell<Rect>,
    trigger: Trigger,
    _popup: PhantomData<P>,
    callback_queue: vanilla::shell::CallbackQueueHandle,
}

impl<F, W, P> Popup<F, W, P> {
    /// Closes the popup by resetting the callback queue.
    fn close(&mut self) {
        if let Some(callback_queue) = self.callback_queue.get() {
            callback_queue.request_close();
        }
        self.callback_queue = vanilla::shell::CallbackQueueHandle::new();
    }

    /// Creates a new popup triggered by a mouse button click.
    pub fn new_click(widget: W, button: MouseButton, size: Size<i32>, f: F) -> Self {
        Self {
            f,
            widget,
            size,
            rect: Cell::default(),
            trigger: Trigger::Click(button),
            _popup: PhantomData,
            callback_queue: vanilla::shell::CallbackQueueHandle::new(),
        }
    }

    /// Creates a new popup triggered by hovering.
    pub fn new_hover(widget: W, size: Size<i32>, f: F) -> Self {
        Self {
            f,
            widget,
            size,
            rect: Cell::default(),
            trigger: Trigger::Hover,
            _popup: PhantomData,
            callback_queue: vanilla::shell::CallbackQueueHandle::new(),
        }
    }

    /// Checks if the popup is currently active.
    fn is_active(&self) -> bool {
        self.callback_queue.weak_count() > 0 || self.callback_queue.get().is_some()
    }
}

/// Specifies the trigger type for the popup.
enum Trigger {
    Click(MouseButton),
    Hover,
}

impl Trigger {
    /// Checks if the trigger matches the given pointer event.
    fn matches(&self, pointer: &Pointer) -> bool {
        match (self, pointer) {
            (Self::Hover, Pointer::Move) => true,
            (Self::Click(trigger_button), Pointer::Press { button, .. }) => {
                trigger_button == button
            }
            _ => false,
        }
    }

    /// Checks if the trigger should cancel the popup based on the pointer event.
    fn should_cancel(&self, pointer: &Pointer) -> bool {
        match (self, pointer) {
            (Self::Hover, Pointer::Leave) => true,
            (Self::Click(trigger_button), Pointer::Press { button, .. }) => {
                trigger_button == button
            }
            _ => false,
        }
    }
}

pub struct PopupInner<W> {
    widget: W,
    callback_queue: vanilla::shell::CallbackQueueHandle,
}

impl<T, W: Widget<T>> Widget<T> for PopupInner<W> {
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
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
        if event.contains(LifeCycle::WIDGET_ADDED) {
            if let Some(popup) = cx
                .platform()
                .raw_handle()
                .downcast_ref::<vanilla::shell::popup::PopupState>()
            {
                self.callback_queue
                    .set(popup.callback_queue.clone())
                    .expect("Failed to set callback queue.");
            }
        }
        self.widget.lifecycle(event, idents, cx, data)
    }

    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }

    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}

impl<T, F, W, P> Widget<T> for Popup<F, W, P>
where
    T: 'static,
    W: Widget<T>,
    P: Widget<T> + 'static,
    F: FnMut(&mut T) -> P,
{
    /// Handles events and determines whether to show or hide the popup.
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        match event {
            Event::Pointer(_, pointer) => {
                let rect = self.rect.get();
                let pointer = *pointer;

                // Show the popup if the trigger matches and it's not already active.
                if self.trigger.matches(&pointer) && !self.is_active() {
                    let widget = (self.f)(data);
                    let serial = if let Pointer::Press { serial, .. } = pointer {
                        Some(serial)
                    } else {
                        None
                    };
                    cx.platform().spawn_window(
                        &PopupParams {
                            config: PopupConfig {
                                offset: Vec2D::new(0, self.size.h / 2),
                                size: Some(Size::new(self.size.w as u32, self.size.h as u32)),
                                grab: serial,
                                gravity: Vec2D::new(Alignment::Center, Alignment::End),
                                anchor_rect: Rect::new(
                                    rect.x as i32,
                                    rect.y as i32,
                                    rect.w as i32,
                                    rect.h as i32,
                                ),
                            },
                        },
                        Box::new(PopupInner {
                            widget,
                            callback_queue: self.callback_queue.clone(),
                        }),
                    );
                }
                // Hide the popup if the trigger should cancel and it's currently active.
                else if self.trigger.should_cancel(&pointer) && self.is_active() {
                    self.close();
                }
            }
            Event::Animate { delay } => {
                if self.is_active() && *delay == 0 {
                    self.close();
                    return self.widget.event(
                        &Event::Pointer(Vec2D::default(), Pointer::Leave),
                        cx,
                        data,
                    );
                }
            }
            // Hide the popup on configure events.
            Event::Configure(_) => {
                if self.is_active() {
                    self.close();
                }
            }
        }

        // Pass the event to the wrapped widget and update the change flags if the popup is active.
        self.widget.event(event, cx, data)
            | if self.is_active() {
                ChangeFlags::POINTER_FOCUS
            } else {
                ChangeFlags::empty()
            }
    }

    /// Updates the widget based on external flags and application context.
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.widget.update(cx, data)
    }

    /// Performs layout for the widget based on given box constraints.
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }

    /// Manages the lifecycle events of the widget.
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.widget.lifecycle(event, idents, cx, data)
    }

    /// Paints the widget on the rendering scene.
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.rect.set(*rect);
        self.widget.paint(rect, scene)
    }
}
