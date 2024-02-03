use std::marker::PhantomData;

use crate::widget::Application;

/// A generic lens for accessing and modifying a specific field or data in a type `T`.
pub struct Data<T, U> {
    /// The data or field accessed by the lens.
    pub data: U,

    /// Phantom data to indicate the type relationship between `T` and `U`.
    _t: PhantomData<T>,
}

impl<T, U> Data<T, U> {
    /// Creates a new lens with the provided data or field.
    pub fn new(data: U) -> Data<T, U> {
        Self {
            data,
            _t: PhantomData,
        }
    }
}

pub trait Lens<T: ?Sized> {
    type Output: ?Sized;

    fn as_ref(&self, data: &T) -> &Self::Output;
    fn as_mut(&self, data: &mut T) -> &mut Self::Output;
}


impl<T, U, R> AsRef<R> for Data<T, U>
where
    R: ?Sized,
    U: AsRef<R>,
{
    fn as_ref(&self) -> &R {
        self.data.as_ref()
    }
}

impl<T, U, R> AsMut<R> for Data<T, U>
where
    R: ?Sized,
    U: AsMut<R>,
{
    fn as_mut(&mut self) -> &mut R {
        self.data.as_mut()
    }
}

impl<T, U> Application for Data<T, U>
where
    T: Application,
{
    type Message = T::Message;
    type Theme = T::Theme;
}
