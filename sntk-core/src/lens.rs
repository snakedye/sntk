pub trait Lens<T, U> {
    fn with<F: FnOnce(&U)>(&self, data: &T, f: F);

    fn with_mut<F: FnOnce(&mut U)>(&self, data: &mut T, f: F);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_ref() {
        // let data = ("hello", 1);

        // let get: Getter<(&str, i32), i32> = Getter::new(data.1);

        // get.as_ref();
    }
}
