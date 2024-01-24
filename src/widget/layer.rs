use std::{cell::RefCell, rc::Rc};

use sntk_core::window::WindowParams;

use super::*;

type SurfaceState = Rc<RefCell<sntk_core::window::Subsurface>>;

/// Represents a layer in the windowing system, allowing the creation of subsurfaces
/// using a builder function.
pub struct Layer<F> {
    /// The optional builder function used to create subsurfaces.
    pub builder: Option<F>,

    /// The state of the surface associated with the layer.
    pub state: SurfaceState,
}

impl<F> Layer<F> {
    /// Creates a new layer with the provided builder function.
    ///
    /// # Parameters
    ///
    /// - `builder`: A function that takes a mutable reference to a generic type `T` and returns
    ///              a boxed trait object implementing the `Widget` trait for `T`.
    ///
    /// # Returns
    ///
    /// A new `Layer` with the specified builder function and default subsurface state.
    pub fn new<T>(builder: F) -> Self
    where
        F: FnOnce(&mut T) -> Box<dyn Widget<T>>,
    {
        Self {
            // Store the provided builder function for creating subsurfaces.
            builder: Some(builder),

            // Initialize the state with the default subsurface state wrapped in an `Rc<RefCell>`.
            state: Rc::new(RefCell::new(sntk_core::window::Subsurface::default())),
        }
    }
}

impl<T, F> Widget<T> for Layer<F>
where
    T: Application,
    F: FnOnce(&mut T) -> Box<dyn Widget<T>>,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        if let Some(f) = self.builder.take() {
            let widget = f(data);
            cx.platform()
                .create_window(WindowParams::Subsurface(self.state.clone()), widget)
        }
        Flags::default()
    }
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        Flags::default()
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        Flags::default()
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.state.borrow_mut().size = Size::new(bc.max.w as u32, bc.max.h as u32);
        bc.max
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.state.borrow_mut().position = Vec2D::new(rect.x as i32, rect.y as i32);
    }
}
