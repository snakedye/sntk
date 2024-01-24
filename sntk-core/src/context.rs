use renderer::FontCache;

use crate::{
    widget::Application,
    window::{DummyWindow, WindowHandle},
};

/// Context passed down the widget tree.
pub struct Context<'a, T: Application> {
    /// Platform-specific window handle.
    platform: &'a dyn WindowHandle<T>,
    /// [`Stylesheet`] associated with the application.
    stylesheet: &'a T::StyleSheet,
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
        stylesheet: &'a T::StyleSheet,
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
    pub fn stylesheet(&self) -> &T::StyleSheet {
        self.stylesheet
    }

    /// Gets a reference to the platform-specific window handle.
    pub fn platform(&self) -> &dyn WindowHandle<T> {
        self.platform
    }

    /// Transmutes the context into a new context with a different application type.
    pub(crate) fn transmute<U: Application<StyleSheet = T::StyleSheet>>(&mut self) -> Context<U> {
        Context {
            platform: &DummyWindow,
            stylesheet: self.stylesheet,
            fonts: self.fonts,
        }
    }
}

