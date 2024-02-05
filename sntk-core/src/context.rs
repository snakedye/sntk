use std::ops::Deref;

use renderer::FontCache;

use crate::{
    widget::Application,
    window::{WindowBuilder, WindowHandle},
};

/// Context passed down the widget tree.
pub struct Context<'a, T: Application + ?Sized> {
    /// Platform-specific window handle.
    platform: Platform<'a, T>,
    /// [`Theme`] associated with the application.
    theme: &'a T::Theme,
    /// Font cache for managing fonts in the application.
    fonts: &'a mut FontCache,
}

/// An enumeration representing different platforms for managing windows in a GUI application.
pub enum Platform<'a, T: ?Sized> {
    /// Platform variant that holds a reference to a window handle.
    Handle(&'a dyn WindowHandle),
    /// Platform variant that holds a reference to a window builder.
    Builder(&'a dyn WindowBuilder<T>),
}

impl<'a, T> Platform<'a, T> {
    pub fn builder(&self) -> Option<&'a dyn WindowBuilder<T>> {
        match self {
            Self::Builder(platform) => Some(*platform),
            _ => None,
        }
    }
}

impl<'a, T> AsRef<(dyn WindowHandle + 'a)> for Platform<'a, T> {
    fn as_ref(&self) -> &(dyn WindowHandle + 'a) {
        match self {
            Self::Builder(b) => b.handle(),
            Self::Handle(h) => *h,
        }
    }
}

impl<'a, T> Deref for Platform<'a, T> {
    type Target = dyn WindowHandle + 'a;

    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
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
        platform: &'a dyn WindowBuilder<T>,
        stylesheet: &'a T::Theme,
        fonts: &'a mut FontCache,
    ) -> Self {
        Self {
            platform: Platform::Builder(platform),
            theme: stylesheet,
            fonts,
        }
    }

    /// Gets a mutable reference to the font cache.
    pub fn fonts(&mut self) -> &mut FontCache {
        self.fonts
    }

    /// Gets a reference to the theme.
    pub fn theme(&self) -> &T::Theme {
        self.theme
    }

    /// Gets a reference to the platform-specific window handle.
    pub fn platform(&self) -> &Platform<'_, T> {
        &self.platform
    }

    /// Transmutes the context into a new context with a different application type.
    pub(crate) fn transmute<U: Application<Theme = T::Theme> + ?Sized>(&mut self) -> Context<U> {
        Context {
            platform: Platform::Handle(self.platform.as_ref()),
            theme: self.theme,
            fonts: self.fonts,
        }
    }
}
