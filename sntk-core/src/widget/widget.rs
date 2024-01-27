use super::*;

/// Represents an application
pub trait Application {
    type State;
    /// The application's theme.
    type Theme;
}

/// Represents a GUI widget
pub trait Widget<T: Application> {
    /// Handles events and returns flags representing changes in the widget.
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags;

    /// Updates the widget based on external flags and application context.
    fn update(&mut self, state: &T::State, cx: &mut Context<T>, data: &T) -> ChangeFlags;

    /// Manages the lifecycle events of the widget.
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> ChangeFlags;

    /// Performs layout for the widget based on given box constraints.
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size;

    /// Paints the widget on the rendering scene.
    fn paint(&self, rect: &Rect, scene: &mut Scene);
}

impl Application for () {
    type State = ();
    type Theme = ();
}

impl<T> Widget<T> for Box<dyn Widget<T>>
where
    T: Application,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        self.as_mut().event(event, cx, data)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::State,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> ChangeFlags {
        self.as_mut().update(flags, cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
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

impl<T> widget::Widget<T> for ()
where
    T: widget::Application,
{
    fn event(&mut self, _event: &Event, _cx: &mut Context<T>, _data: &mut T) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn update(
        &mut self,
        _flags: &<T as widget::Application>::State,
        _cx: &mut Context<T>,
        _data: &mut T,
    ) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn lifecycle(
        &mut self,
        _event: &LifeCycle,
        _idents: &Identifiers,
        _cx: &mut Context<T>,
        _data: &mut T,
    ) -> ChangeFlags {
        ChangeFlags::empty()
    }
    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, _: &Rect, _: &mut Scene) {}
}
