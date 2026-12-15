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
fn extras_contract() {
    let two_thirds = Rat38::from_i128(2, 3).unwrap();
    assert_eq!(
        two_thirds.checked_pow(3).unwrap(),
        Rat38::from_i128(8, 27).unwrap()
    );
    assert_eq!(
        two_thirds.checked_pow(-3).unwrap(),
        Rat38::from_i128(27, 8).unwrap()
    );
    assert_eq!(
        Rat38::zero().checked_pow(0).unwrap(),
        Rat38::from_i128(1, 1).unwrap()
    );
    assert_eq!(
        Rat38::zero().checked_pow(-2),
        Err(RatError::DivisionByZero)
    );
    let neg = Rat38::from_i128(-7, 2).unwrap();
    assert_eq!(
        neg.checked_floor().unwrap(),
        WideBalanced38::from_i128(-4)
    );
    assert_eq!(
        neg.checked_ceil().unwrap(),
        WideBalanced38::from_i128(-3)
    );
    assert_eq!(
        neg.checked_trunc().unwrap(),
        WideBalanced38::from_i128(-3)
    );
}

#[test]
fn sqrt_contract() {
    let four_ninths = Rat38::from_i128(4, 9).unwrap();
    assert_eq!(
        four_ninths.checked_sqrt().unwrap(),
        Rat38::from_i128(2, 3).unwrap()
    );
    assert_eq!(
        Rat38::from_i128(1, 2).unwrap().checked_sqrt(),
        Err(RatError::NoRationalRoot)
    );
    assert_eq!(
        Rat38::from_i128(-1, 1).unwrap().checked_sqrt(),
        Err(RatError::NoRationalRoot)
    );
    assert_eq!(Rat38::zero().checked_sqrt().unwrap(), Rat38::zero());
}

#[test]
fn text_roundtrip() {
    let half: Rat38 = "+1/+2".parse().expect("parse");
    assert_eq!(half.to_string(), "+1/+2");
    assert_eq!(Rat38::default(), Rat38::zero());
}
