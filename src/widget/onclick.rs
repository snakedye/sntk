use super::*;
use sntk_core::{ChangeFlags, MouseButton};

/// A wrapper widget that triggers a callback function on a specific mouse click event.
///
/// The `OnClick` widget is designed to execute a specified callback function when a
/// mouse click event occurs on its child widget. The specific mouse button triggering
/// the event is configurable, providing flexibility for different interaction scenarios.
///
/// # Examples
///
/// ```
/// // Create a widget that triggers a callback on left mouse button clicks.
/// let click_handling_widget = OnClick::new(child_widget, MouseButton::Left, |cx, data| {
///     // Handle the click event and update application state.
///     // ...
/// });
/// ```
///
/// In the example above, the `click_handling_widget` will invoke the provided callback
/// function when a left mouse button click event occurs on its child widget.
pub struct OnClick<F, W> {
    f: F,
    button: MouseButton,
    widget: W,
}

impl<F, W> OnClick<F, W> {
    pub fn right_click(widget: W, f: F) -> Self {
        OnClick {
            f,
            button: MouseButton::Right,
            widget,
        }
    }
    pub fn left_click(widget: W, f: F) -> Self {
        OnClick {
            f,
            button: MouseButton::Left,
            widget,
        }
    }
}

impl<T, F, W> Widget<T> for OnClick<F, W>
where
    T: Application,
    W: Widget<T>,
    F: FnMut(&mut Context<T>, u32, &mut T),
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> sntk_core::Flags<<T as Application>::Flags> {
        let mut flags = ChangeFlags::empty();
        if let Event::Pointer(_, sntk_core::Pointer::Press { serial, button }) = event {
            if self.button.eq(button) {
                (self.f)(cx, *serial, data);
                flags |= ChangeFlags::UPDATE;
            }
        }
        self.widget.event(event, cx, data) | sntk_core::Flags::from_change(flags)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> sntk_core::Flags<<T as Application>::Flags> {
        self.widget.update(flags, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> sntk_core::Flags<<T as Application>::Flags> {
        self.widget.lifecycle(event, idents, cx, data)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
