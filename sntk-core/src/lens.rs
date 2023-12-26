use std::marker::PhantomData;

use crate::widget::Application;

/// A lens for mapping and transforming data within the widget system.
pub struct Lens<T, U> {
    data: U,
    _t: PhantomData<T>,
}

impl<T, U> Lens<T, U> {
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
