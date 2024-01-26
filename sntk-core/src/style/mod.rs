pub mod identity;
mod list;
mod style;

pub use style::*;

use crate::shader::Shader;

impl<S> Styleable for S
where
    S: Into<Shader>,
{
    type Style<'a> = S;
    fn style<'a>(&mut self, style: Self::Style<'a>) {
        *self = style;
    }
}
