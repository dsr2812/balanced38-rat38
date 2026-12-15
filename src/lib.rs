//! Wide exact rationals over native balanced base-38 integers.
//!
//! A [`Rat38`] is a reduced fraction `num / den` with a
//! [`WideBalanced38`] numerator and a strictly positive denominator. Zero is
//! `0/1`; the numerator spelling is the Void, the denominator is never the
//! Void. The constructor and the digit door are strict: a non-canonical
//! spelling is refused, not silently trimmed.
//!
//! This is a **research crate**. It is not the published `libb38` pair; the
//! Lean `Rat38` lane is a model, not a refinement of this code.
//!
//! # Example
//!
//! ```
//! use rat38::Rat38;
//!
//! let half: Rat38 = "+1/+2".parse().unwrap();
//! assert_eq!(half.to_string(), "+1/+2");
//! let third = Rat38::from_i128(1, 3).unwrap();
//! assert_eq!(half.checked_add(&third).unwrap().to_string(), "+5/+6");
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use core::cmp::Ordering;
use core::fmt;

use wide_b38::{ArithmeticError, WideBalanced38};

/// A reduced wide rational with a positive denominator.
#[must_use]
#[derive(Clone, Debug, Hash)]
pub struct Rat38 {
    num: WideBalanced38,
    den: WideBalanced38,
}

/// Why a rational construction or operation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatError {
    /// The denominator is zero; a rational needs a non-zero denominator.
    ZeroDenominator,
    /// The denominator is negative; the sign belongs on the numerator.
    NegativeDenominator,
    /// Division by a zero rational was requested.
    DivisionByZero,
    /// A digit spelling was not canonical (for example, a trailing zero).
    NonCanonical,
    /// An internal gcd division was not exact; this should not occur.
    NonExactDivision,
    /// A wide-integer operation failed.
    Arithmetic(ArithmeticError),
}

impl fmt::Display for RatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDenominator => f.write_str("zero denominator"),
            Self::NegativeDenominator => f.write_str("negative denominator"),
            Self::DivisionByZero => f.write_str("division by zero"),
            Self::NonCanonical => f.write_str("non-canonical digit spelling"),
            Self::NonExactDivision => f.write_str("non-exact gcd division"),
            Self::Arithmetic(error) => write!(f, "arithmetic error: {error}"),
        }
    }
}

impl std::error::Error for RatError {}

impl From<ArithmeticError> for RatError {
    fn from(error: ArithmeticError) -> Self {
        Self::Arithmetic(error)
    }
}

fn one() -> WideBalanced38 {
    WideBalanced38::from_i128(1)
}

fn exact_div(a: &WideBalanced38, b: &WideBalanced38) -> Result<WideBalanced38, RatError> {
    let (q, r) = a.try_div_rem_euclidean(b)?;
    if r.is_zero() {
        Ok(q)
    } else {
        Err(RatError::NonExactDivision)
    }
}

impl Rat38 {
    /// The rational zero, `0/1`.
    #[must_use]
    pub fn zero() -> Self {
        Self {
            num: WideBalanced38::zero(),
            den: one(),
        }
    }

    /// Construct from already-parsed integers.
    ///
    /// The denominator must be strictly positive; both operands are reduced
    /// by their gcd. Zero becomes `0/1`.
    pub fn from_wides(num: WideBalanced38, den: WideBalanced38) -> Result<Self, RatError> {
        if den.is_zero() {
            return Err(RatError::ZeroDenominator);
        }
        if den.is_negative() {
            return Err(RatError::NegativeDenominator);
        }
        if num.is_zero() {
            return Ok(Self::zero());
        }
        let ad = num.as_digits();
        if ad.len() == 1 && (ad[0] == 1 || ad[0] == -1) {
            return Ok(Self { num, den });
        }
        let g = num.try_gcd(&den)?;
        let num = exact_div(&num, &g)?;
        let den = exact_div(&den, &g)?;
        Ok(Self { num, den })
    }

    /// Construct from canonical little-endian balanced digit slices.
    ///
    /// `wide_b38::try_from_digits` trims trailing zeros; this door is strict
    /// and refuses a slice whose re-encoded spelling differs from the input.
    pub fn from_digits(num: &[i8], den: &[i8]) -> Result<Self, RatError> {
        let num_w =
            WideBalanced38::try_from_digits(num.to_vec()).map_err(|_| RatError::NonCanonical)?;
        let den_w =
            WideBalanced38::try_from_digits(den.to_vec()).map_err(|_| RatError::NonCanonical)?;
        if num_w.as_digits() != num || den_w.as_digits() != den {
            return Err(RatError::NonCanonical);
        }
        Self::from_wides(num_w, den_w)
    }

    /// Construct from `i128` operands. The denominator must be positive.
    pub fn from_i128(num: i128, den: i128) -> Result<Self, RatError> {
        if den == 0 {
            return Err(RatError::ZeroDenominator);
        }
        if den < 0 {
            return Err(RatError::NegativeDenominator);
        }
        Self::from_wides(
            WideBalanced38::from_i128(num),
            WideBalanced38::from_i128(den),
        )
    }

    /// The numerator.
    #[must_use]
    pub fn num(&self) -> &WideBalanced38 {
        &self.num
    }

    /// The positive denominator.
    #[must_use]
    pub fn den(&self) -> &WideBalanced38 {
        &self.den
    }

    /// The numerator's canonical digits.
    #[must_use]
    pub fn num_digits(&self) -> &[i8] {
        self.num.as_digits()
    }

    /// The denominator's canonical digits.
    #[must_use]
    pub fn den_digits(&self) -> &[i8] {
        self.den.as_digits()
    }

    /// `true` when the numerator is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    /// `true` when the numerator is negative.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.num.is_negative()
    }

    /// The numerator's sign: `-1`, `0`, or `+1`.
    #[must_use]
    pub fn signum(&self) -> i8 {
        self.num.signum()
    }

    /// `true` when the denominator is one.
    #[must_use]
    pub fn is_integer(&self) -> bool {
        self.den == one()
    }

    /// The integer value, when the denominator is one.
    #[must_use]
    pub fn integer(&self) -> Option<&WideBalanced38> {
        if self.is_integer() {
            Some(&self.num)
        } else {
            None
        }
    }

    /// The absolute value.
    pub fn checked_abs(&self) -> Result<Self, RatError> {
        if self.is_negative() {
            self.checked_neg()
        } else {
            Ok(self.clone())
        }
    }

    /// The reciprocal; zero is refused.
    pub fn checked_recip(&self) -> Result<Self, RatError> {
        if self.is_zero() {
            return Err(RatError::DivisionByZero);
        }
        let mut num = self.den.clone();
        let mut den = self.num.clone();
        if den.is_negative() {
            num = num.try_neg()?;
            den = den.try_neg()?;
        }
        Self::from_wides(num, den)
    }

    /// Negate the rational.
    pub fn checked_neg(&self) -> Result<Self, RatError> {
        if self.is_zero() {
            return Ok(Self::zero());
        }
        Ok(Self {
            num: self.num.try_neg()?,
            den: self.den.clone(),
        })
    }

    /// Exact addition.
    pub fn checked_add(&self, other: &Self) -> Result<Self, RatError> {
        self.checked_add_signed(other, false)
    }

    /// Exact subtraction.
    pub fn checked_sub(&self, other: &Self) -> Result<Self, RatError> {
        self.checked_add_signed(other, true)
    }

    /// Pre-cancelled exact addition/subtraction:
    /// `g = gcd(d1, d2)`, `a = d1/g`, `b = d2/g`,
    /// `num = n1*b +/- n2*a`, `g2 = gcd(num, g)`, `num /= g2`,
    /// `den = a*b*(g/g2)`. The final gcd divides `g`, so no full
    /// numerator/denominator gcd is needed.
    fn checked_add_signed(&self, other: &Self, subtract: bool) -> Result<Self, RatError> {
        let g = self.den.try_gcd(&other.den)?;
        let a = exact_div(&self.den, &g)?;
        let b = exact_div(&other.den, &g)?;
        let left = self.num.try_mul(&b)?;
        let right = other.num.try_mul(&a)?;
        let num = if subtract {
            left.try_sub(&right)?
        } else {
            left.try_add(&right)?
        };
        if num.is_zero() {
            return Ok(Self::zero());
        }
        let g2 = num.try_gcd(&g)?;
        let g_red = exact_div(&g, &g2)?;
        let num = exact_div(&num, &g2)?;
        let den = a.try_mul(&b)?.try_mul(&g_red)?;
        Ok(Self { num, den })
    }

    /// Exact multiplication, pre-cancelled:
    /// `g1 = gcd(a, d)`, `g2 = gcd(b, c)`,
    /// `num = (a/g1)·(c/g2)`, `den = (b/g2)·(d/g1)`.
    pub fn checked_mul(&self, other: &Self) -> Result<Self, RatError> {
        if self.num.is_zero() || other.num.is_zero() {
            return Ok(Self::zero());
        }
        let g1 = self.num.try_gcd(&other.den)?;
        let g2 = self.den.try_gcd(&other.num)?;
        let a = exact_div(&self.num, &g1)?;
        let b = exact_div(&self.den, &g2)?;
        let c = exact_div(&other.num, &g2)?;
        let d = exact_div(&other.den, &g1)?;
        let num = a.try_mul(&c)?;
        let den = b.try_mul(&d)?;
        Ok(Self { num, den })
    }

    /// Exact division, pre-cancelled; a zero divisor is refused.
    pub fn checked_div(&self, other: &Self) -> Result<Self, RatError> {
        if other.is_zero() {
            return Err(RatError::DivisionByZero);
        }
        if self.num.is_zero() {
            return Ok(Self::zero());
        }
        // (a/b) / (c/d) = (a/g1)·(d/g2) / ((b/g2)·(c/g1)).
        let g1 = self.num.try_gcd(&other.num)?;
        let g2 = self.den.try_gcd(&other.den)?;
        let a = exact_div(&self.num, &g1)?;
        let b = exact_div(&self.den, &g2)?;
        let c = exact_div(&other.num, &g1)?;
        let d = exact_div(&other.den, &g2)?;
        let mut num = a.try_mul(&d)?;
        let mut den = b.try_mul(&c)?;
        if den.is_negative() {
            num = num.try_neg()?;
            den = den.try_neg()?;
        }
        Ok(Self { num, den })
    }

    /// Exact comparison using the reduced common denominator factor:
    /// compare `a·(d/g)` with `c·(b/g)` where `g = gcd(b, d)`.
    pub fn checked_cmp(&self, other: &Self) -> Result<Ordering, RatError> {
        if self.den == other.den {
            return Ok(self.num.cmp_signed(&other.num));
        }
        let g = self.den.try_gcd(&other.den)?;
        let left_scale = exact_div(&other.den, &g)?;
        let right_scale = exact_div(&self.den, &g)?;
        let left = self.num.try_mul(&left_scale)?;
        let right = other.num.try_mul(&right_scale)?;
        Ok(left.cmp_signed(&right))
    }
}

impl Default for Rat38 {
    fn default() -> Self {
        Self::zero()
    }
}

impl PartialEq for Rat38 {
    fn eq(&self, other: &Self) -> bool {
        // Both sides are canonical (reduced, positive denominator), so
        // structural equality is the same as value equality and is total.
        self.num == other.num && self.den == other.den
    }
}

impl Eq for Rat38 {}

impl PartialOrd for Rat38 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.checked_cmp(other).ok()
    }
}

impl fmt::Display for Rat38 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let num = self.num.to_base38_string().map_err(|_| fmt::Error)?;
        let den = self.den.to_base38_string().map_err(|_| fmt::Error)?;
        write!(f, "{num}/{den}")
    }
}

/// Parse the compact `num/den` spelling.
///
/// Each part is parsed strictly; the fraction is reduced to canonical form,
/// so `"+2/+4"` yields `"+1/+2"`.
impl core::str::FromStr for Rat38 {
    type Err = RatError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (num, den) = s.split_once('/').ok_or(RatError::NonCanonical)?;
        let num =
            WideBalanced38::try_from_base38_str(num).map_err(|_| RatError::NonCanonical)?;
        let den =
            WideBalanced38::try_from_base38_str(den).map_err(|_| RatError::NonCanonical)?;
        Self::from_wides(num, den)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i128, d: i128) -> Rat38 {
        Rat38::from_i128(n, d).expect("valid rational")
    }

    #[test]
    fn reduces() {
        assert_eq!(r(2, 4), r(1, 2));
        assert_eq!(r(-2, 4), r(-1, 2));
        assert_eq!(r(0, 5), Rat38::zero());
    }

    #[test]
    fn zero_is_the_void() {
        let z = Rat38::zero();
        assert!(z.num_digits().is_empty());
        assert_eq!(z.den_digits(), &[1i8]);
        assert!(z.is_zero());
        assert_eq!(z.signum(), 0);
    }

    #[test]
    fn denominator_zero_is_refused() {
        assert_eq!(Rat38::from_i128(1, 0), Err(RatError::ZeroDenominator));
        assert_eq!(
            Rat38::from_digits(&[1], &[]),
            Err(RatError::ZeroDenominator)
        );
    }

    #[test]
    fn negative_denominator_is_refused() {
        assert_eq!(
            Rat38::from_i128(1, -1),
            Err(RatError::NegativeDenominator)
        );
    }

    #[test]
    fn arithmetic() {
        assert_eq!(r(1, 3).checked_add(&r(1, 6)).unwrap(), r(1, 2));
        assert_eq!(r(1, 3).checked_sub(&r(1, 2)).unwrap(), r(-1, 6));
        assert_eq!(r(2, 3).checked_mul(&r(3, 4)).unwrap(), r(1, 2));
        assert_eq!(r(1, 2).checked_div(&r(3, 4)).unwrap(), r(2, 3));
    }

    #[test]
    fn division_by_zero_is_refused() {
        assert_eq!(
            r(1, 2).checked_div(&Rat38::zero()),
            Err(RatError::DivisionByZero)
        );
    }

    #[test]
    fn comparison() {
        assert_eq!(r(1, 3).checked_cmp(&r(1, 2)), Ok(Ordering::Less));
        assert_eq!(r(1, 2).checked_cmp(&r(2, 4)), Ok(Ordering::Equal));
        assert_eq!(
            r(-1, 2).checked_cmp(&Rat38::zero()),
            Ok(Ordering::Less)
        );
    }

    #[test]
    fn digits_roundtrip() {
        let cases = [
            (1, 1),
            (1, 2),
            (-1, 2),
            (38, 1),
            (37, 1),
            (-37, 1),
            (i128::MAX, 1),
            (i128::MIN, 1),
            (123_456_789, 987_654_321),
        ];
        for (n, d) in cases {
            let x = r(n, d);
            let y = Rat38::from_digits(x.num_digits(), x.den_digits()).expect("round-trip");
            assert_eq!(x, y);
        }
    }

    #[test]
    fn noncanonical_trailing_zero_is_refused() {
        assert_eq!(
            Rat38::from_digits(&[1, 0], &[1]),
            Err(RatError::NonCanonical)
        );
        assert_eq!(
            Rat38::from_digits(&[1], &[1, 0]),
            Err(RatError::NonCanonical)
        );
    }

    fn pow38(k: usize) -> WideBalanced38 {
        let mut digits = vec![0i8; k];
        digits.push(1);
        WideBalanced38::try_from_digits(digits).expect("38^k")
    }

    #[test]
    fn wide_reduction() {
        let x = Rat38::from_wides(pow38(20), pow38(19)).expect("wide");
        assert_eq!(x, r(38, 1));
    }

    #[test]
    fn wide_arithmetic_beyond_i128() {
        let big = Rat38::from_wides(pow38(20), WideBalanced38::from_i128(1)).expect("big");
        let doubled = big.checked_add(&big).expect("add");
        let two = WideBalanced38::from_i128(2);
        let expect =
            Rat38::from_wides(pow38(20).try_mul(&two).unwrap(), one()).expect("expect");
        assert_eq!(doubled, expect);
    }

    #[test]
    fn text_roundtrip() {
        let cases = [
            r(1, 2),
            r(-1, 2),
            Rat38::zero(),
            r(38, 1),
            Rat38::from_wides(pow38(20), pow38(19)).expect("wide"),
        ];
        for x in cases {
            let text = x.to_string();
            let y: Rat38 = text.parse().expect("parse");
            assert_eq!(x, y);
        }
    }

    #[test]
    fn zero_text_is_canonical() {
        assert_eq!(Rat38::zero().to_string(), "0/+1");
    }

    #[test]
    fn default_is_zero() {
        assert_eq!(Rat38::default(), Rat38::zero());
    }

    #[test]
    fn absolute_value() {
        assert_eq!(r(-1, 2).checked_abs().expect("abs"), r(1, 2));
        assert_eq!(r(1, 2).checked_abs().expect("abs"), r(1, 2));
        assert_eq!(Rat38::zero().checked_abs().expect("abs"), Rat38::zero());
    }

    #[test]
    fn reciprocal() {
        assert_eq!(r(2, 3).checked_recip().expect("recip"), r(3, 2));
        assert_eq!(r(-2, 3).checked_recip().expect("recip"), r(-3, 2));
        assert_eq!(
            Rat38::zero().checked_recip(),
            Err(RatError::DivisionByZero)
        );
    }

    #[test]
    fn integer_checks() {
        assert!(r(38, 1).is_integer());
        assert!(!r(1, 2).is_integer());
        assert_eq!(
            r(38, 1).integer(),
            Some(&WideBalanced38::from_i128(38))
        );
        assert_eq!(r(1, 2).integer(), None);
    }

    #[test]
    fn hash_consistency() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(r(1, 2));
        assert!(set.contains(&r(2, 4)));
    }

    #[test]
    fn equality_is_structural() {
        assert_eq!(r(2, 4), r(1, 2));
        assert_ne!(r(1, 2), r(1, 3));
    }

    #[test]
    fn text_reduces_to_canonical() {
        assert_eq!("+2/+4".parse::<Rat38>().unwrap(), r(1, 2));
        assert_eq!("0/+2".parse::<Rat38>().unwrap(), Rat38::zero());
    }

    #[test]
    fn checked_add_sub_match_naive_reduction() {
        let one = WideBalanced38::from_i128(1);
        for n1 in -5..=5i128 {
            for d1 in 1..=10i128 {
                for n2 in -5..=5i128 {
                    for d2 in 1..=10i128 {
                        let a = Rat38::from_i128(n1, d1).unwrap();
                        let b = Rat38::from_i128(n2, d2).unwrap();
                        for subtract in [false, true] {
                            let got = if subtract {
                                a.checked_sub(&b).unwrap()
                            } else {
                                a.checked_add(&b).unwrap()
                            };
                            let left = a.num().try_mul(b.den()).unwrap();
                            let right = b.num().try_mul(a.den()).unwrap();
                            let num = if subtract {
                                left.try_sub(&right).unwrap()
                            } else {
                                left.try_add(&right).unwrap()
                            };
                            let den = a.den().try_mul(b.den()).unwrap();
                            let want = Rat38::from_wides(num, den).unwrap();
                            assert_eq!(
                                got, want,
                                "n1={n1} d1={d1} n2={n2} d2={d2} sub={subtract}"
                            );
                            if got.is_zero() {
                                assert_eq!(got.to_string(), "0/+1");
                            } else {
                                assert_eq!(
                                    got.num().try_gcd(got.den()).unwrap(),
                                    one,
                                    "reduced n1={n1} d1={d1} n2={n2} d2={d2} sub={subtract}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn checked_mul_div_cmp_match_naive() {
        let one = WideBalanced38::from_i128(1);
        for n1 in -5..=5i128 {
            for d1 in 1..=10i128 {
                for n2 in -5..=5i128 {
                    for d2 in 1..=10i128 {
                        let a = Rat38::from_i128(n1, d1).unwrap();
                        let b = Rat38::from_i128(n2, d2).unwrap();

                        let got_mul = a.checked_mul(&b).unwrap();
                        let naive_num = a.num().try_mul(b.num()).unwrap();
                        let naive_den = a.den().try_mul(b.den()).unwrap();
                        let want_mul = Rat38::from_wides(naive_num, naive_den).unwrap();
                        assert_eq!(got_mul, want_mul, "mul n1={n1} d1={d1} n2={n2} d2={d2}");
                        if got_mul.is_zero() {
                            assert_eq!(got_mul.to_string(), "0/+1");
                        } else {
                            assert_eq!(
                                got_mul.num().try_gcd(got_mul.den()).unwrap(),
                                one,
                                "mul reduced n1={n1} d1={d1} n2={n2} d2={d2}"
                            );
                        }

                        if b.is_zero() {
                            assert_eq!(a.checked_div(&b), Err(RatError::DivisionByZero));
                        } else {
                            let got_div = a.checked_div(&b).unwrap();
                            let mut nd = a.num().try_mul(b.den()).unwrap();
                            let mut dd = a.den().try_mul(b.num()).unwrap();
                            if dd.is_negative() {
                                nd = nd.try_neg().unwrap();
                                dd = dd.try_neg().unwrap();
                            }
                            let want_div = Rat38::from_wides(nd, dd).unwrap();
                            assert_eq!(got_div, want_div, "div n1={n1} d1={d1} n2={n2} d2={d2}");
                            if got_div.is_zero() {
                                assert_eq!(got_div.to_string(), "0/+1");
                            } else {
                                assert_eq!(
                                    got_div.num().try_gcd(got_div.den()).unwrap(),
                                    one,
                                    "div reduced n1={n1} d1={d1} n2={n2} d2={d2}"
                                );
                            }
                        }

                        let got_cmp = a.checked_cmp(&b).unwrap();
                        let left = a.num().try_mul(b.den()).unwrap();
                        let right = b.num().try_mul(a.den()).unwrap();
                        let want_cmp = left.cmp_signed(&right);
                        assert_eq!(got_cmp, want_cmp, "cmp n1={n1} d1={d1} n2={n2} d2={d2}");
                    }
                }
            }
        }
    }

    #[test]
    fn text_malformed_is_refused() {
        for s in ["1/0", "1/-1", "+01/+1", "-0/+1", "1/2/3", "", "1", "+1/"] {
            assert!(s.parse::<Rat38>().is_err(), "{s}");
        }
    }
}
