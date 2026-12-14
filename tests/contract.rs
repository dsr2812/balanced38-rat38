//! Public-contract tests for the wide rational crate.

use rat38::{Rat38, RatError};
use wide_b38::WideBalanced38;

fn pow38(k: usize) -> WideBalanced38 {
    let mut digits = vec![0i8; k];
    digits.push(1);
    WideBalanced38::try_from_digits(digits).expect("38^k")
}

#[test]
fn zero_contract() {
    let zero = Rat38::zero();
    assert!(zero.num_digits().is_empty());
    assert_eq!(zero.den_digits(), &[1i8]);
    assert!(zero.is_zero());
    assert_eq!(zero.signum(), 0);
}

#[test]
fn refusals() {
    assert_eq!(Rat38::from_i128(1, 0), Err(RatError::ZeroDenominator));
    assert_eq!(
        Rat38::from_i128(1, -1),
        Err(RatError::NegativeDenominator)
    );
    assert_eq!(
        Rat38::from_i128(1, 2).unwrap().checked_div(&Rat38::zero()),
        Err(RatError::DivisionByZero)
    );
    assert_eq!(
        Rat38::from_digits(&[1, 0], &[1]),
        Err(RatError::NonCanonical)
    );
}

#[test]
fn wide_roundtrip() {
    let x = Rat38::from_wides(pow38(20), pow38(19)).expect("wide");
    let y = Rat38::from_digits(x.num_digits(), x.den_digits()).expect("roundtrip");
    assert_eq!(x, y);
    assert_eq!(
        x,
        Rat38::from_i128(38, 1).expect("38/1")
    );
}

#[test]
fn text_roundtrip() {
    let half: Rat38 = "+1/+2".parse().expect("parse");
    assert_eq!(half.to_string(), "+1/+2");
    assert_eq!(Rat38::default(), Rat38::zero());
}
