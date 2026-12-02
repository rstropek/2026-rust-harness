//! Business logic. Deliberately free of web, CLI and serialization dependencies.

use std::fmt;
use std::num::NonZeroI32;

/// Errors that remain possible once the type system has ruled out division by zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DivideError {
    /// `i32::MIN / -1` does not fit into an `i32`.
    Overflow,
}

impl fmt::Display for DivideError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DivideError::Overflow => write!(f, "result does not fit into a 32-bit integer"),
        }
    }
}

impl std::error::Error for DivideError {}

/// Integer division (rounds toward zero).
///
/// The divisor is a `NonZeroI32`: a zero divisor cannot even be passed in.
/// The only remaining error case is overflow.
pub fn divide(dividend: i32, divisor: NonZeroI32) -> Result<i32, DivideError> {
    dividend
        .checked_div(divisor.get())
        .ok_or(DivideError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nz(value: i32) -> NonZeroI32 {
        NonZeroI32::new(value).expect("test divisor must not be zero")
    }

    #[test]
    fn divides() {
        assert_eq!(divide(10, nz(2)), Ok(5));
    }
}
