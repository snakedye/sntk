use renderer::FontCache;

use crate::{
    style::DefaultStyleSheet,
    widget::Application,
    window::{DummyWindow, WindowHandle},
};

pub struct Context<'a, T: Application> {
    platform: &'a dyn WindowHandle<T>,
    stylesheet: &'a T::StyleSheet,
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
    pub(crate) fn transmute<U: Application<StyleSheet = T::StyleSheet>>(&mut self) -> Context<U> {
        Context {
            platform: &DummyWindow,
            stylesheet: self.stylesheet,
            fonts: self.fonts,
        }
    }
}
