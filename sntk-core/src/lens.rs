use std::{
    cell::Cell,
    hash::{Hash, Hasher},
    marker::PhantomData,
};

use fxhash::FxHasher64;

/// A generic utility struct 'Guard' that keeps track of changes based on a hash value.
pub struct Guard<F> {
    hash: Cell<u64>,
    func: F,
}

pub struct Map<L1, U, L2> {
    src: L1,
    dst: L2,
    _t: PhantomData<U>,
}

/// A trait representing a lens, a concept from computer science used for composing
/// functional updates on immutable data structures. Lenses provide a way to focus on
/// and manipulate a specific part ('U') within a larger structure ('T') while
/// preserving immutability.
///
/// # Overview
///
/// In the context of this trait:
/// - 'T' represents the larger data structure.
/// - 'U' represents the focused or zoomed-in part within 'T'.
///
/// # Methods
///
/// The trait defines two methods for working with lenses:
/// - `with`: Takes an immutable reference to 'T' and a closure 'f' that operates on
///           an immutable reference to 'U'. This method is used for read-only access.
/// - `with_mut`: Takes a mutable reference to 'T' and a closure 'f' that operates on
///               a mutable reference to 'U'. This method is used for mutable updates.
///
/// # Usage
///
/// Lenses provide a way to abstract over the access and modification of specific
/// fields or substructures within a larger data structure. By using lenses, it becomes
/// possible to compose updates and transformations in a modular and composable manner.
///
/// # Example
///
/// ```rust
/// // Example struct representing a person with a name and age.
/// #[derive(Debug)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// // Lens implementation for focusing on the 'name' field of the 'Person' struct.
/// struct NameLens;
///
/// impl Lens<Person, String> for NameLens {
///     fn with<F: FnOnce(&String) -> V, V>(&self, data: &Person, f: F) -> V {
///         f(&data.name)
///     }
///
///     fn with_mut<F: FnOnce(&mut String)>(&self, data: &mut Person, f: F) {
///         f(&mut data.name);
///     }
/// }
///
/// // Usage example:
/// let mut person = Person { name: "Alice".to_string(), age: 30 };
/// let name_lens = NameLens;
///
/// // Read the name using the lens.
/// name_lens.with(&person, |name| {
///     println!("Name: {}", name);
/// });
///
/// // Modify the name using the lens.
/// name_lens.with_mut(&mut person, |name| {
///     name.push_str(" Wonderland");
/// });
///
/// println!("Updated Person: {:?}", person);
/// ```
pub trait Lens<T, U>: LensRef<T, U> + LensMut<T, U> {}

pub trait LensRef<T, U: ?Sized> {
    /// Reads the focused part ('U') from the larger data structure ('T') using an immutable closure.
    fn with<F: FnOnce(&U)>(&self, data: &T, f: F);
}

pub trait LensMut<T, U: ?Sized> {
    /// Modifies the focused part ('U') within the larger data structure ('T') using a mutable closure.
    fn with_mut<F: FnOnce(&mut U)>(&self, data: &mut T, f: F);
}

impl<Func, T, U> LensRef<T, U> for Func
where
    Func: Fn(&T) -> U,
{
    fn with<F: FnOnce(&U)>(&self, data: &T, f: F) {
        f(&(self)(data))
    }
}

impl<L1, L2, T, U, V> LensRef<T, V> for Map<L1, U, L2>
where
    L1: LensRef<T, U>,
    L2: LensRef<U, V>,
{
    fn with<F: FnOnce(&V)>(&self, data: &T, f: F) {
        self.src.with(data, |src| self.dst.with(src, f))
    }
}

impl<L1, L2, T, U, V> LensMut<T, V> for Map<L1, U, L2>
where
    L1: LensMut<T, U>,
    L2: LensMut<U, V>,
{
    fn with_mut<F: FnOnce(&mut V)>(&self, data: &mut T, f: F) {
        self.src.with_mut(data, |src| self.dst.with_mut(src, f))
    }
}

impl<F> Guard<F> {
    /// A 'Guard' instance initialized with a hash value of zero.
    pub fn new(func: F) -> Self {
        Self {
            hash: Cell::new(0), // Initialize 'hash' with zero using a Cell for interior mutability.
            func,
        }
    }

    /// Reads the focused part ('U') from the larger data structure ('T') using a closure.
    pub fn with<T, U, V>(&self, t: &T, f: impl FnOnce(&U) -> V) -> Option<V>
    where
        U: Hash + ?Sized,
        F: LensRef<T, U>,
    {
        let mut out = None;

        // Use the Lens trait to access the focused part ('U') within the larger data structure ('T').
        self.func.with(t, |data| {
            let mut hasher = FxHasher64::default(); // Create a new hasher instance.
            data.hash(&mut hasher); // Hash the 'data' using the provided hasher.

            let hash = hasher.finish(); // Get the final hash value.

            // Check if the current 'hash' value is not equal to the new hash value.
            if self.hash.get() != hash {
                self.hash.set(hash); // Update 'hash' with the new hash value.

                out = Some(f(data)); // Call the provided closure with the focused part ('U').
            }
        });

        out
    }

    /// Reads the focused part ('U') from the larger data structure ('T') using a closure.
    pub fn with_mut<T, U, V>(&self, t: &mut T, f: impl FnOnce(&mut U) -> V) -> Option<V>
    where
        U: Hash + ?Sized,
        F: LensMut<T, U>,
    {
        let mut out = None;

        self.func.with_mut(t, |data| {
            let mut hasher = FxHasher64::default(); // Create a new hasher instance.

            data.hash(&mut hasher); // Hash the 'data' using the provided hasher.

            self.hash.set(hasher.finish()); // Get the final hash value.

            out = Some(f(data)); // Call the provided closure with the focused part ('U').
        });

        out
    }
}
