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
    pub fn fonts(&mut self) -> &mut FontCache {
        self.fonts
    }
    pub fn stylesheet(&self) -> &T::StyleSheet {
        self.stylesheet
    }
    pub fn platform(&self) -> &dyn WindowHandle<T> {
        self.platform
    }
    pub(crate) fn transmute<U: Application<StyleSheet = T::StyleSheet>>(&mut self) -> Context<U> {
        Context {
            platform: &DummyWindow,
            stylesheet: self.stylesheet,
            fonts: self.fonts,
        }
    }
}
