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
    use proptest::prelude::*;

    fn nz(value: i32) -> NonZeroI32 {
        NonZeroI32::new(value).expect("test divisor must not be zero")
    }

    #[test]
    fn divides() {
        assert_eq!(divide(10, nz(3)), Ok(3));
    }

    #[test]
    fn rounds_toward_zero() {
        assert_eq!(divide(-7, nz(2)), Ok(-3));
    }

    #[test]
    fn reports_overflow() {
        assert_eq!(divide(i32::MIN, nz(-1)), Err(DivideError::Overflow));
    }

    // Edge values are rare in random data, so we mix them in explicitly.
    fn dividends() -> impl Strategy<Value = i32> {
        prop_oneof![Just(i32::MIN), Just(i32::MAX), Just(0), any::<i32>()]
    }

    fn divisors() -> impl Strategy<Value = NonZeroI32> {
        prop_oneof![Just(nz(-1)), Just(nz(1)), any::<NonZeroI32>()]
    }

    proptest! {
        /// Oracle: compute the same division in a wider type (i64), where it cannot overflow.
        #[test]
        fn matches_wide_integer_division(dividend in dividends(), divisor in divisors()) {
            let wide = i64::from(dividend).checked_div(i64::from(divisor.get()));
            let expected = wide.and_then(|q| i32::try_from(q).ok());
            prop_assert_eq!(divide(dividend, divisor).ok(), expected);
        }
    }
}
