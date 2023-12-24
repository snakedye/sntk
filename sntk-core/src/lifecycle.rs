#[derive(Debug, Clone, Copy, PartialEq)]
/// A [`Widget::lifecycle`] event.
pub enum LifeCycle {
    /// Apply the [`StyleSheet`].
    Style,
    /// Indicates that the widget has been added to the application.
    WidgetAdded,
}
