use renderer::FontCache;

use crate::platform::{PlatformHandle, ShellType, SubsurfaceHandle, ToplevelHandle};

/// Context passed down the widget tree.
pub struct Context<'a, T: ?Sized> {
    /// Platform-specific window handle.
    shell: ShellType<'a, T>,
    /// Font cache for managing fonts in the application.
    fonts: &'a mut FontCache,
}

impl<'a, T> Context<'a, T> {
    /// Creates a new `Context` with the specified parameters.
    ///
    /// # Parameters
    ///
    /// - `platform`: Platform-specific window handle.
    /// - `fonts`: Font cache for managing fonts in the application.
    pub fn new(shell: ShellType<'a, T>, fonts: &'a mut FontCache) -> Self {
        Self { shell, fonts }
    }

    /// Gets a mutable reference to the font cache.
    pub fn fonts(&mut self) -> &mut FontCache {
        self.fonts
    }

    pub fn toplevel(&self) -> Option<&dyn ToplevelHandle<T>> {
        match self.shell {
            ShellType::Toplevel(toplevel) => Some(toplevel),
            _ => None,
        }
    }

    pub fn subsurface(&self) -> Option<&dyn SubsurfaceHandle<T>> {
        match self.shell {
            ShellType::Subsurface(subsurface) => Some(subsurface),
            _ => None,
        }
    }

    /// Gets a reference to the platform-specific window handle.
    pub fn platform(&self) -> &dyn PlatformHandle<T> {
        &self.shell
    }
}
