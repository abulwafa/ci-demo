use calc::{add, div, mul, sub, CalcError};

#[test]
fn divides_a_sum_by_a_difference() {
    assert_eq!(div(add(5.0, 2.0), sub(1.0, 3.0)), Ok(-3.5));
}

#[test]
fn scales_a_quotient_and_adds_an_offset() -> Result<(), CalcError> {
    let half = div(3.0, 6.0)?;
    assert_eq!(add(mul(half, 8.0), 1.0), 5.0);
    Ok(())
}

#[test]
fn computed_zero_divisor_has_a_readable_error() {
    let error = div(5.0, sub(4.0, 4.0)).unwrap_err();
    assert_eq!(error, CalcError::DivisionByZero);
    assert_eq!(error.to_string(), "division by zero");
}
