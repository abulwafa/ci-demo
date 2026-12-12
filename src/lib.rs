use std::fmt;

#[must_use]
pub fn add(a: f64, b: f64) -> f64 {
    a + b
}

#[must_use]
pub fn sub(a: f64, b: f64) -> f64 {
    a - b
}

#[must_use]
pub fn mul(a: f64, b: f64) -> f64 {
    a * b
}

/// Divides `a` by `b`.
///
/// # Errors
///
/// Returns [`CalcError::DivisionByZero`] if `b` is zero.
pub fn div(a: f64, b: f64) -> Result<f64, CalcError> {
    if b == 0.0 {
        Err(CalcError::DivisionByZero)
    } else {
        Ok(a / b)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum CalcError {
    DivisionByZero,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("division by zero")
    }
}

impl std::error::Error for CalcError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_signed_values_and_zero() {
        assert_eq!(add(-3.0, 5.0), 2.0);
        assert_eq!(add(4.0, 0.0), 4.0);
    }

    #[test]
    fn subtracts_in_operand_order() {
        assert_eq!(sub(0.0, 3.0), -3.0);
        assert_eq!(sub(-2.0, -5.0), 3.0);
    }

    #[test]
    fn multiplies_signed_values_and_zero() {
        assert_eq!(mul(-2.0, 3.0), -6.0);
        assert_eq!(mul(4.0, 0.0), 0.0);
    }

    #[test]
    fn divides_signed_values_and_zero_numerators() {
        assert_eq!(div(-7.0, 2.0), Ok(-3.5));
        assert_eq!(div(0.0, 2.0), Ok(0.0));
    }

    #[test]
    fn rejects_both_signs_of_zero_divisor() {
        assert_eq!(div(1.0, 0.0), Err(CalcError::DivisionByZero));
        assert_eq!(div(0.0, -0.0), Err(CalcError::DivisionByZero));
    }
}
