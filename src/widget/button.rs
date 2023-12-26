use sntk_core::{
    style::{StyleSheet, Styleable},
    ChangeFlags, Pointer, WindowState,
};

use super::*;

/// Widget that applies classes corresponding to the pointer state without implementing callbacks.
///
/// The `Button` struct is used to wrap another widget and applies classes based on the pointer
/// state. It does not implement the callbacks itself but can be used with the `Class` or
/// `Element` widget for styling effects based on pointer interactions.
///
/// # Classes
///
/// The following classes are applied based on the pointer state:
///
/// - `hover`: Applied when the pointer is moving over the widget.
/// - `left_click`: Applied when the left mouse button is pressed.
/// - `right_click`: Applied when the right mouse button is pressed.
/// - `middle_click`: Applied when the middle mouse button is pressed.
/// - `other_click`: Applied when a non-standard mouse button is pressed.
/// - `left_release`: Applied when the left mouse button is released.
/// - `right_release`: Applied when the right mouse button is released.
/// - `middle_release`: Applied when the middle mouse button is released.
/// - `other_release`: Applied when a non-standard mouse button is released.
/// - `leave`: Applied when the pointer leaves the widget.
pub struct Button<W> {
    widget: W,
    pointer: Pointer,
}

impl<W> Button<W> {
    pub fn new(widget: W) -> Self {
        Self {
            widget,
            pointer: Pointer::Leave,
        }
    }
}

fn pointer_to_class(pointer: &Pointer) -> &'static str {
    match pointer {
        Pointer::Move => "hover",
        Pointer::Press { .. } => "onclick",
        Pointer::Release { .. } => "release",
        Pointer::Leave => "leave",
    }
}

impl<W: Styleable> Styleable for Button<W> {
    type Style<'a> = ();
    fn id(&self) -> &'static str {
        self.widget.id()
    }
    fn is_node(&self) -> bool {
        true
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {}
}

impl<T, W> Widget<T> for Button<W>
where
    T: Application,
    W: Widget<T> + Styleable,
    for<'a> T::StyleSheet: StyleSheet<W::Style<'a>>,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        match event {
            Event::Pointer(_, pointer) => {
                if self.pointer.ne(pointer) {
                    self.pointer = *pointer;
                    return self.widget.event(event, cx, data)
                        | Flags::from_change(ChangeFlags::STYLE | ChangeFlags::PAINT);
                }
            }
            Event::Configure(state) => {
                if !state.contains(WindowState::ACTIVATED) {
                    // If the window is no longer activated it means it left focus.
                    // Not sure what to do yet, changing to leave doesn't work as expected
                }
            }
        }
        self.widget.event(event, cx, data)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.widget.update(flags, cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        if let LifeCycle::Style = event {
            if self.widget.is_node() {
                self.widget.lifecycle(
                    event,
                    &idents.push_class(pointer_to_class(&self.pointer)),
                    cx,
                    data,
                )
            } else {
                let id = self.widget.id();
                let class = pointer_to_class(&self.pointer);
                if let Some(style) = cx.stylesheet().style(&idents.push_class(class).push_id(id)) {
                    self.widget.style(style);
                }
                self.widget.lifecycle(
                    event,
                    &idents.push_class(class).push_id(id).quote(),
                    cx,
                    data,
                )
            }
        } else {
            eprintln!("log::lifecycle: wondering how other events should use the identifiers!");
            self.widget.lifecycle(event, idents, cx, data)
        }
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
