use sntk_core::{
    style::{Theme, ThemeProvider, Themeable},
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
/// - `onclick`: Applied when a mouse button is pressed.
/// - `release`: Applied when a mouse button is released.
/// - `leave`: Applied when the pointer leaves the widget.
pub struct Button<W> {
    widget: Div<W>,
    pointer: Pointer,
}

pub struct ButtonStyle(pub DivStyle);

impl<W> Button<W> {
    pub fn new(widget: W) -> Pod<Self> {
        Pod::new(Self {
            widget: DivStyle::default().finish(widget),
            pointer: Pointer::Leave,
        })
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

impl<W> Themeable for Button<W> {
    type Style<'a> = ButtonStyle;
    fn id(&self) -> &'static str {
        "Button"
    }
    fn is_node(&self) -> bool {
        true
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {
        self.widget.style(style.0)
    }
}

impl<T, W> Widget<T> for Button<W>
where
    T: Application,
    W: Widget<T>,
    for<'a> T: ThemeProvider<ButtonStyle>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        match event {
            Event::Pointer(_, pointer) => {
                if self.pointer.ne(pointer) {
                    self.pointer = *pointer;
                    return self.widget.event(event, cx, data)
                        | ChangeFlags::STYLE
                        | ChangeFlags::PAINT;
                }
            }
            Event::Configure(state) => {
                if !state.contains(WindowState::ACTIVATED) {
                    // If the window is no longer activated it means it left focus.
                    // Not sure what to do yet, changing to leave doesn't work as expected
                    // self.pointer = Pointer::Leave;
                    // return self.widget.event(event, cx, data)
                    //     | ChangeFlags::STYLE
                    //     | ChangeFlags::PAINT;
                }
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
        let id = self.id();
        let class = pointer_to_class(&self.pointer);
        if let LifeCycle::Style = event {
            if let Some(style) = data
                .get_theme()
                .get_style(&idents.push_class(class).push_id(id))
            {
                self.style(style);
            }
        }

        self.widget.lifecycle(
            event,
            &idents.push_class(class).push_id(id).quote(),
            cx,
            data,
        )
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.widget.paint(rect, scene)
    }
}
