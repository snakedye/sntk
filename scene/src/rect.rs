use std::ops::{Add, Sub};

/// A 2D vector.
pub type Vec2D<T = f32> = Point<T>;

/// A 2D point.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point<T = f32> {
    pub x: T,
    pub y: T,
}

impl<T> From<Point<T>> for Rect<T>
where
    T: Default,
{
    fn from(Point { x, y }: Point<T>) -> Self {
        Rect::new(x, y, T::default(), T::default())
    }
}

impl<T> Point<T> {
    pub const fn new(x: T, y: T) -> Point<T> {
        Self { x, y }
    }
}

impl<T> From<(T, T)> for Point<T> {
    fn from((x, y): (T, T)) -> Self {
        Point::new(x, y)
    }
}

impl<T> From<Point<T>> for (T, T) {
    fn from(Point { x, y }: Point<T>) -> Self {
        (x, y)
    }
}

impl<T> Add for Point<T>
where
    T: Add<Output = T>,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<T> Sub for Point<T>
where
    T: Sub<Output = T>,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

/// A 2D size.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Size<T = f32> {
    pub w: T,
    pub h: T,
}

impl<T> From<(T, T)> for Size<T> {
    fn from((w, h): (T, T)) -> Self {
        Size::new(w, h)
    }
}

impl<T> From<Size<T>> for (T, T) {
    fn from(Size { w, h }: Size<T>) -> Self {
        (w, h)
    }
}
impl<T> Size<T> {
    pub const fn new(w: T, h: T) -> Size<T> {
        Self { w, h }
    }
}

impl Size {
    pub fn to_int(&self) -> Size<u32> {
        Size::new(self.w.ceil() as u32, self.h.ceil() as u32)
    }

    pub fn is_nil(&self) -> bool {
        self.w * self.h == 0.
    }
}

/// A rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect<T = f32> {
    pub x: T,
    pub y: T,
    pub w: T,
    pub h: T,
}

impl Rect {
    pub const UNBOUNDED: Self = Rect {
        x: f32::NEG_INFINITY,
        y: f32::NEG_INFINITY,
        w: f32::INFINITY,
        h: f32::INFINITY,
    };

    pub fn ceil(&self) -> Rect {
        Rect::new(self.x.floor(), self.y.floor(), self.w.ceil(), self.h.ceil())
    }

    pub fn center(&self) -> Point {
        Point::new(self.x + self.w / 2., self.y + self.h / 2.)
    }

    pub fn to_int(&self) -> Rect<i32> {
        Rect::new(
            self.x.floor() as i32,
            self.y.floor() as i32,
            self.w.ceil() as i32,
            self.h.ceil() as i32,
        )
    }
}

impl<T> Rect<T> {
    pub const fn new(x: T, y: T, w: T, h: T) -> Self {
        Self { x, y, w, h }
    }
}

fn min<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

impl<T> Rect<T>
where
    T: PartialEq + Add<Output = T> + PartialOrd + Copy,
{
    // Checks if a [`Point`] fits in a [`Rect`].
    pub fn contains(&self, point: &Point<T>) -> bool {
        point.x > self.x
            && point.y > self.y
            && self.x + self.w > point.x
            && self.y + self.h > point.y
    }
    /// Combines two region into a single that occupies the space of both.
    pub fn merge(&self, other: &Self) -> Self
    where
        T: Sub<Output = T>,
    {
        let x = min(self.x, other.x);
        let y = min(self.y, other.y);
        let fx = max(self.x + self.w, other.x + other.w);
        let fy = max(self.y + self.h, other.y + other.h);

        Rect {
            x,
            y,
            w: fx - x,
            h: fy - y,
        }
    }
    /// The exclusive union of two [`Rect`].
    pub fn crop(&self, other: &Self) -> Self
    where
        T: Sub<Output = T>,
    {
        let x = max(self.x, other.x);
        let y = max(self.y, other.y);
        let w = min(self.x + self.w, other.x + other.w) - x;
        let h = min(self.y + self.h, other.y + other.h) - y;

        Self::new(x, y, w, h)
    }
    pub fn translate(&self, point: Point<T>) -> Self {
        Self::new(self.x + point.x, self.y + point.y, self.w, self.h)
    }
    pub fn pad(&self, padding: T) -> Self
    where
        T: Sub<Output = T>,
    {
        Self::new(
            self.x + padding,
            self.y + padding,
            self.w - padding - padding,
            self.h - padding - padding,
        )
    }
    pub fn points(&self) -> [Point<T>; 4] {
        [
            Point::new(self.x, self.y),
            Point::new(self.x + self.w, self.y),
            Point::new(self.x, self.y + self.h),
            Point::new(self.x + self.w, self.y + self.h),
        ]
    }
    /// The [`Point`] of the [`Rect`].
    pub fn point(&self) -> Point<T> {
        Point::new(self.x, self.y)
    }
    /// The [`Size`] of the [`Rect`].
    pub fn size(&self) -> Size<T> {
        Size::new(self.w, self.h)
    }
}
