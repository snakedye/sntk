use renderer::FontCache;

use crate::{
    platform::{PlatformHandle, ToplevelHandle, WindowType},
    widget::Application,
};

/// Context passed down the widget tree.
pub struct Context<'a, T: Application> {
    /// Platform-specific window handle.
    window_type: WindowType<'a, T>,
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
        window_type: WindowType<'a, T>,
        stylesheet: &'a T::Theme,
        fonts: &'a mut FontCache,
    ) -> Self {
        Self {
            window_type,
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

    pub fn toplevel(&self) -> Option<&dyn ToplevelHandle<T>> {
        match self.window_type {
            WindowType::Toplevel(toplevel) => Some(toplevel),
            _ => None,
        }
    }

    /// Gets a reference to the platform-specific window handle.
    pub fn platform(&self) -> &dyn PlatformHandle<T> {
        &self.window_type
    }
}
