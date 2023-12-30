use renderer::scene::rect::{Rect, Size, Vec2D};
use renderer::scene::SceneBuilder;

use crate::context::Context;
use crate::{event::Event, flags::Flags, lifecycle::LifeCycle, style::identity::Identifiers};

use bitflags::Flags as BitFlags;

mod column;
// mod div;
mod map;
mod padding;
mod pod;
mod row;
mod widget;

pub use {column::Column, map::Map, padding::Padding, pod::Pod, row::Row, widget::*};

pub type Scene<'a> = SceneBuilder<'a, crate::shader::Shader>;

#[derive(Debug, PartialEq, Eq, Default, Clone, Copy)]
/// The different alignment options for widgets in a layout.
pub enum Alignment {
    /// Align at the start of the available space.
    Start,
    /// Default alignment, centering the widget within the available space.
    #[default]
    Center,
    /// Align at the end of the available space.
    End,
}

#[derive(Clone, Copy, PartialEq, Debug)]
/// Constraints to limit the size of a box, inspired by the Flutter box model.
pub struct BoxConstraints {
    pub min: Size,
    pub max: Size,
}

impl BoxConstraints {
    /// Create tight constraints with equal minimum and maximum sizes.
    pub fn tight(w: f32, h: f32) -> Self {
        let size = Size::new(w, h);
        Self {
            min: size,
            max: size,
        }
    }
    /// Crop the constraints based on the specified width and height.
    pub fn crop(&self, w: f32, h: f32) -> Self {
        let width = (self.max.w - w).max(0.).round();
        let height = (self.max.h - h).max(0.).round();
        BoxConstraints {
            min: Size::new(self.min.w.min(width), self.min.h.min(height)),
            max: Size::new(width, height),
        }
    }
    /// Creates a new box constraints with the given maximum dimensions.
    pub fn with_max(&self, mut w: f32, mut h: f32) -> Self {
        w = w.max(0.);
        h = h.max(0.);
        BoxConstraints {
            min: Size::new(w.min(self.min.w), h.min(self.min.h)),
            max: Size::new(w, h),
        }
    }
    /// Creates a new box constraints with the given minimum dimensions.
    pub fn with_min(&self, w: f32, h: f32) -> Self {
        let w = w.round().max(0.);
        let h = h.round().max(0.);
        BoxConstraints {
            min: Size::new(w, h),
            max: Size::new(w.max(self.max.w), h.max(self.max.h)),
        }
    }
}

impl<T, S> widget::Widget<T> for S
where
    T: widget::Application,
    S: Into<crate::shader::Shader> + Clone,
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
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        scene.insert(*rect, self.clone().into());
    }
}
