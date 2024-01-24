use std::marker::PhantomData;

use crate::widget::Application;

/// A generic lens for accessing and modifying a specific field or data in a type `T`.
pub struct Lens<T, U> {
    /// The data or field accessed by the lens.
    pub data: U,

    /// Phantom data to indicate the type relationship between `T` and `U`.
    _t: PhantomData<T>,
}

impl<T, U> Lens<T, U> {
    /// Creates a new lens with the provided data or field.
    pub fn new(data: U) -> Lens<T, U> {
        Self {
            data,
            _t: PhantomData,
        }
    }
}

impl<T, U, R> AsRef<R> for Lens<T, U>
where
    R: ?Sized,
    U: AsRef<R>,
{
    fn as_ref(&self) -> &R {
        self.data.as_ref()
    }
}

impl<T, U, R> AsMut<R> for Lens<T, U>
where
    R: ?Sized,
    U: AsMut<R>,
{
    fn as_mut(&mut self) -> &mut R {
        self.data.as_mut()
    }
}

impl<T, U> Application for Lens<T, U>
where
    T: Application,
{
    type Flags = T::Flags;
    type StyleSheet = T::StyleSheet;
}
