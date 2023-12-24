use super::*;

/// Represents an application
pub trait Application {
    /// The application flags, must implement `bitflags::Flags`, `Clone`, and `Copy`.
    type Flags: bitflags::Flags + Clone + Copy;
    /// The application's style sheet.
    type StyleSheet;
}

/// Represents a GUI widget
pub trait Widget<T: Application> {
    /// Handles events and returns flags representing changes in the widget.
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> Flags<T::Flags>;

    /// Updates the widget based on external flags and application context.
    fn update(&mut self, flags: &T::Flags, cx: &mut Context<T>, data: &mut T) -> Flags<T::Flags>;

    /// Manages the lifecycle events of the widget.
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<T::Flags>;

    /// Performs layout for the widget based on given box constraints.
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size;

    /// Paints the widget on the rendering scene.
    fn paint(&self, rect: &Rect, scene: &mut Scene);
}

impl Application for () {
    type Flags = crate::flags::DummyFlags;
    type StyleSheet = crate::style::DefaultStyleSheet;
}

impl<T> Widget<T> for Box<dyn Widget<T>>
where
    T: Application,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.as_mut().event(event, cx, data)
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.as_mut().update(flags, cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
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
    fn event(
        &mut self,
        _event: &Event,
        _cx: &mut Context<T>,
        _data: &mut T,
    ) -> Flags<<T as widget::Application>::Flags> {
        Flags::default()
    }
    fn update(
        &mut self,
        _flags: &<T as widget::Application>::Flags,
        _cx: &mut Context<T>,
        _data: &mut T,
    ) -> Flags<<T as widget::Application>::Flags> {
        Flags::default()
    }
    fn lifecycle(
        &mut self,
        _event: &LifeCycle,
        _idents: &Identifiers,
        _cx: &mut Context<T>,
        _data: &mut T,
    ) -> Flags<<T as widget::Application>::Flags> {
        Flags::default()
    }
    fn layout(&mut self, bc: &BoxConstraints, _cx: &mut Context<T>) -> Size {
        bc.max
    }
    fn paint(&self, _: &Rect, _: &mut Scene) {}
}
