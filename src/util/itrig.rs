//! This module implements [integer trigonometric functions](https://gist.github.com/sbalev/2b656bf35eb820245afad06d5ada5a82).
//! They can be useful in different situations, for example iterating over a von Neumann neighborhood of a cell:
//!
//! ```rust
//! // i, j is the current cell
//! for dir in 0..4 {
//!     let i_nbr = i + isin(dir);
//!     let j_nbr = j + icos(dir);
//!     // ...
//! }
//! ```

/// Returns `sin(PI / 2 * x)` without using any floating point operations
#[inline]
pub fn isin(mut x: i32) -> i32 {
    x &= 3;
    if x == 3 {
        -1
    } else {
        x & 1
    }
}

/// Returns `cos(PI / 2 * x)` without using any floating point operations
#[inline]
pub fn icos(mut x: i32) -> i32 {
    x &= 3;
    if x == 2 {
        -1
    } else {
        1 ^ x & 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        for k in -100..100 {
            assert_eq!(isin(4 * k), 0);
            assert_eq!(isin(1 + 4 * k), 1);
            assert_eq!(isin(2 + 4 * k), 0);
            assert_eq!(isin(3 + 4 * k), -1);

            assert_eq!(icos(4 * k), 1);
            assert_eq!(icos(1 + 4 * k), 0);
            assert_eq!(icos(2 + 4 * k), -1);
            assert_eq!(icos(3 + 4 * k), 0);
        }
    }
}
