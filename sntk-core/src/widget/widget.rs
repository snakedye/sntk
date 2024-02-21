use std::any::Any;

use super::*;

/// Represents a GUI widget
pub trait Widget<T> {
    /// Handles events and returns flags representing changes in the widget.
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags;

    /// Updates the widget based on external flags and application context.
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags;

    /// Manages the lifecycle events of the widget.
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags;

    /// Performs layout for the widget based on given box constraints.
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size;

    /// Paints the widget on the rendering scene.
    fn paint(&self, rect: &Rect, scene: &mut Scene);
}

pub trait AnyWidget {
    /// Handles events and returns flags representing changes in the widget.
    fn any_event(
        &mut self,
        event: &Event,
        cx: &mut Context<dyn Any>,
        data: &mut dyn Any,
    ) -> ChangeFlags;

    /// Updates the widget based on external flags and application context.
    fn any_update(&mut self, cx: &mut Context<dyn Any>, data: &dyn Any) -> ChangeFlags;

    /// Manages the lifecycle events of the widget.
    fn any_lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<dyn Any>,
        data: &dyn Any,
    ) -> ChangeFlags;

    /// Performs layout for the widget based on given box constraints.
    fn any_layout(&mut self, bc: &BoxConstraints, cx: &mut Context<dyn Any>) -> Size;

    /// Paints the widget on the rendering scene.
    fn any_paint(&self, rect: &Rect, scene: &mut Scene);
}

impl<T> Widget<T> for Box<dyn Widget<T>> {
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        self.as_mut().event(event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.as_mut().update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.as_mut().lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.as_mut().layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.as_ref().paint(rect, scene)
    }
}

impl<T> widget::Widget<T> for () {
    fn event(&mut self, _event: &Event, _cx: &mut Context<T>, _data: &mut T) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn update(&mut self, _cx: &mut Context<T>, _data: &T) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn lifecycle(
        &mut self,
        _event: &LifeCycle,
        _idents: &Identifiers,
        _cx: &mut Context<T>,
        _data: &T,
    ) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, _: &Rect, _: &mut Scene) {}
}
