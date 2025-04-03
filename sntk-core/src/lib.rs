pub mod context;
mod event;
mod flags;
mod lens;
pub mod platform;
pub mod shader;
pub mod style;
pub mod widget;

pub use event::*;
pub use flags::*;
pub use lens::*;

#[cfg(test)]
mod tests {
    // fn test() {
    //     println!("Hello, world!");
    // }
}
