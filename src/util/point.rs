use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A 2D point (or vector) with coordinates of any numeric type.
/// The fields are unnamed: read them as (x, y) or (i, j) depending on the puzzle.
///
/// Supports `p + q`, `p - q`, `p * k` and `p / k` where `k: T`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Point<T>(pub T, pub T);

impl<T: Neg<Output = T> + Copy> Point<T> {
    /// Flips around 0 axis
    pub fn flip0(&mut self) {
        self.0 = -self.0;
    }

    /// Flips around 1 axis
    pub fn flip1(&mut self) {
        self.1 = -self.1;
    }

    /// Rotates 90° in direction axis 0 -> axis 1
    pub fn rot(&mut self) {
        (self.0, self.1) = (-self.1, self.0)
    }
}

impl<T: Add<Output = T>> Add for Point<T> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Point(self.0 + other.0, self.1 + other.1)
    }
}

impl<T: Sub<Output = T>> Sub for Point<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Point(self.0 - other.0, self.1 - other.1)
    }
}

/// Scaling: `p * k`
impl<T: Mul<Output = T> + Copy> Mul<T> for Point<T> {
    type Output = Self;

    fn mul(self, k: T) -> Self {
        Point(self.0 * k, self.1 * k)
    }
}

/// Scaling: `p / k`
impl<T: Div<Output = T> + Copy> Div<T> for Point<T> {
    type Output = Self;

    fn div(self, k: T) -> Self {
        Point(self.0 / k, self.1 / k)
    }
}

impl<T: SubAssign> SubAssign for Point<T> {
    fn sub_assign(&mut self, other: Self) {
        self.0 -= other.0;
        self.1 -= other.1;
    }
}

impl<T: AddAssign> AddAssign for Point<T> {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
        self.1 += other.1;
    }
}

impl<T> Point<T>
where
    T: Copy + PartialOrd + Sub<Output = T> + Add<Output = T>,
{
    pub fn manhattan_dist(self, other: Self) -> T {
        fn abs_diff<T: PartialOrd + Sub<Output = T>>(a: T, b: T) -> T {
            if a > b {
                a - b
            } else {
                b - a
            }
        }
        abs_diff(self.0, other.0) + abs_diff(self.1, other.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ops() {
        let p = Point(3, -4);
        let q = Point(1, 2);
        assert_eq!(p + q, Point(4, -2));
        assert_eq!(p - q, Point(2, -6));
        assert_eq!(p * 2, Point(6, -8));
        assert_eq!(p / 2, Point(1, -2));

        let f = Point(1.5, 2.0);
        assert_eq!(f * 2.0, Point(3.0, 4.0));

        let mut r = p;
        r -= q;
        assert_eq!(r, p - q);

        let mut s = p;
        s += q;
        assert_eq!(s, p + q);

        assert_eq!(p.manhattan_dist(q), 8);
        assert_eq!(p.manhattan_dist(p), 0);
    }
}
