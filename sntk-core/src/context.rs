use renderer::FontCache;

use crate::{widget::Application, window::WindowHandle};

/// Context passed down the widget tree.
pub struct Context<'a, T: Application> {
    /// Platform-specific window handle.
    platform: &'a dyn WindowHandle<T>,
    /// [`Stylesheet`] associated with the application.
    stylesheet: &'a T::Theme,
    /// Font cache for managing fonts in the application.
    fonts: &'a mut FontCache,
}

impl<'a, T: Application> Context<'a, T> {
    /// Creates a new `Context` with the specified parameters.
    ///
    /// # Parameters
    ///
    /// - `platform`: Platform-specific window handle.
    /// - `stylesheet`: [`Stylesheet`] associated with the application.
    /// - `fonts`: Font cache for managing fonts in the application.
    pub fn new(
        platform: &'a dyn WindowHandle<T>,
        stylesheet: &'a T::Theme,
        fonts: &'a mut FontCache,
    ) -> Self {
        Self {
            platform,
            stylesheet,
            fonts,
        }
    }

    /// Gets a mutable reference to the font cache.
    pub fn fonts(&mut self) -> &mut FontCache {
        self.fonts
    }

    /// Gets a reference to the stylesheet.
    pub fn theme(&self) -> &T::Theme {
        self.stylesheet
    }

    /// Gets a reference to the platform-specific window handle.
    pub fn platform(&self) -> &dyn WindowHandle<T> {
        self.platform
    }
}
