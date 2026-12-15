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
    /// No rational square root exists: the value is negative, or the reduced
    /// numerator or denominator is not a perfect square.
    NoRationalRoot,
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
            Self::NoRationalRoot => f.write_str("no rational root"),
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

/// Floor square root of a nonnegative wide integer.
///
/// Newton iteration starting from `38^ceil(len(n)/2)`, an upper bound on
/// `sqrt(n)` because a `k`-digit balanced value is below `38^k`. Only
/// existing wide arithmetic (Euclidean division, addition, comparison) is
/// used; the caller checks exactness.
fn isqrt_wide(n: &WideBalanced38) -> Result<WideBalanced38, RatError> {
    if n.is_zero() {
        return Ok(WideBalanced38::zero());
    }
    debug_assert!(!n.is_negative());
    let half = (n.len() + 1) / 2;
    let mut digits: Vec<i8> = Vec::new();
    digits
        .try_reserve_exact(half + 1)
        .map_err(|_| RatError::Arithmetic(ArithmeticError::AllocationFailed))?;
    digits.resize(half, 0);
    digits.push(1);
    let mut x = WideBalanced38::try_from_digits(digits)?;
    let two = WideBalanced38::from_i128(2);
    loop {
        let (q, _) = n.try_div_rem_euclidean(&x)?;
        let sum = x.try_add(&q)?;
        let (y, _) = sum.try_div_rem_euclidean(&two)?;
        if y.cmp_signed(&x) != Ordering::Less {
            return Ok(x);
        }
        x = y;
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

    /// Exact integer power.
    ///
    /// `0^0` is `1/1`. A negative exponent takes the reciprocal first, so
    /// zero to a negative power is refused with
    /// [`RatError::DivisionByZero`]. Positive exponents use binary
    /// exponentiation over [`checked_mul`](Self::checked_mul); negative
    /// exponents are a runtime extension beyond the Lean `Nat` power model.
    pub fn checked_pow(&self, exponent: i32) -> Result<Self, RatError> {
        let mut result = Self {
            num: one(),
            den: one(),
        };
        if exponent == 0 {
            return Ok(result);
        }
        let (mut factor, mut remaining) = if exponent < 0 {
            if self.is_zero() {
                return Err(RatError::DivisionByZero);
            }
            (self.checked_recip()?, exponent.unsigned_abs())
        } else {
            (self.clone(), exponent as u32)
        };
        while remaining != 0 {
            if (remaining & 1) == 1 {
                result = result.checked_mul(&factor)?;
            }
            remaining >>= 1;
            if remaining != 0 {
                factor = factor.checked_mul(&factor)?;
            }
        }
        Ok(result)
    }

    /// Exact rational square root.
    ///
    /// Returns the nonnegative root `r` with `r * r == self` when one
    /// exists; zero maps to zero. A negative value, or a reduced numerator
    /// or denominator that is not a perfect square, is refused with
    /// [`RatError::NoRationalRoot`]. Wide limit/allocation failures propagate
    /// as [`RatError::Arithmetic`]. This is exact-or-refuse, never an
    /// approximation.
    pub fn checked_sqrt(&self) -> Result<Self, RatError> {
        if self.is_negative() {
            return Err(RatError::NoRationalRoot);
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        let num_root = isqrt_wide(&self.num)?;
        if num_root.try_mul(&num_root)? != self.num {
            return Err(RatError::NoRationalRoot);
        }
        let den_root = isqrt_wide(&self.den)?;
        if den_root.try_mul(&den_root)? != self.den {
            return Err(RatError::NoRationalRoot);
        }
        Ok(Self {
            num: num_root,
            den: den_root,
        })
    }

    /// Floor as a canonical wide integer (`num = den·q + r`,
    /// `0 <= r < den`).
    ///
    /// Total on the rationals; the only possible error is a wide
    /// limit/allocation failure. Zero is the Void.
    pub fn checked_floor(&self) -> Result<WideBalanced38, RatError> {
        let (q, _) = self.num.try_div_rem_euclidean(&self.den)?;
        Ok(q)
    }

    /// Ceiling as a canonical wide integer.
    ///
    /// Total on the rationals; the only possible error is a wide
    /// limit/allocation failure. Zero is the Void.
    pub fn checked_ceil(&self) -> Result<WideBalanced38, RatError> {
        let (q, r) = self.num.try_div_rem_euclidean(&self.den)?;
        if r.is_zero() {
            Ok(q)
        } else {
            Ok(q.try_add(&one())?)
        }
    }

    /// Truncation towards zero as a canonical wide integer.
    ///
    /// Total on the rationals; the only possible error is a wide
    /// limit/allocation failure. Zero is the Void.
    pub fn checked_trunc(&self) -> Result<WideBalanced38, RatError> {
        let (q, r) = self.num.try_div_rem_euclidean(&self.den)?;
        if r.is_zero() || !self.num.is_negative() {
            Ok(q)
        } else {
            Ok(q.try_add(&one())?)
        }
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
    fn checked_pow_matches_repeated_and_edges() {
        let one = r(1, 1);
        let zero = Rat38::zero();
        assert_eq!(zero.checked_pow(0).unwrap(), one);
        assert_eq!(zero.checked_pow(3).unwrap(), zero);
        assert_eq!(zero.checked_pow(-1), Err(RatError::DivisionByZero));
        for n in -4..=4i128 {
            for d in 1..=4i128 {
                let a = r(n, d);
                for exp in -5..=5i32 {
                    if n == 0 && exp < 0 {
                        assert_eq!(a.checked_pow(exp), Err(RatError::DivisionByZero));
                        continue;
                    }
                    let got = a.checked_pow(exp).unwrap();
                    let mut want = one.clone();
                    if exp >= 0 {
                        for _ in 0..exp {
                            want = want.checked_mul(&a).unwrap();
                        }
                    } else {
                        let recip = a.checked_recip().unwrap();
                        for _ in 0..exp.unsigned_abs() {
                            want = want.checked_mul(&recip).unwrap();
                        }
                    }
                    assert_eq!(got, want, "n={n} d={d} exp={exp}");
                    if !got.is_zero() {
                        assert_eq!(
                            got.num().try_gcd(got.den()).unwrap(),
                            WideBalanced38::from_i128(1),
                            "reduced n={n} d={d} exp={exp}"
                        );
                    }
                }
            }
        }
        // i32::MIN must not be negated directly; ±1 and zero stay fast/exact.
        assert_eq!(one.checked_pow(i32::MIN).unwrap(), one);
        assert_eq!(r(-1, 1).checked_pow(i32::MIN).unwrap(), one);
        assert_eq!(
            zero.checked_pow(i32::MIN),
            Err(RatError::DivisionByZero)
        );
        // Wide base above i128.
        let big = r(38, 1).checked_pow(20).unwrap();
        assert_eq!(big.checked_pow(1).unwrap(), big);
        assert_eq!(big.checked_recip().unwrap().checked_pow(-1).unwrap(), big);
        // Width refusal is propagated as Arithmetic, before any buffer.
        let too_wide = Rat38::from_wides(
            pow38(3000),
            WideBalanced38::from_i128(1),
        )
        .unwrap();
        assert!(matches!(
            too_wide.checked_pow(4),
            Err(RatError::Arithmetic(ArithmeticError::OperandTooLong { .. }))
        ));
    }

    #[test]
    fn floor_ceil_trunc_cases() {
        for n in -40..=40i128 {
            for d in 1..=12i128 {
                let a = r(n, d);
                let q = n.div_euclid(d);
                let rem = n.rem_euclid(d);
                let floor = q;
                let ceil = if rem == 0 { q } else { q + 1 };
                let trunc = if n < 0 && rem != 0 { q + 1 } else { q };
                assert_eq!(
                    a.checked_floor().unwrap(),
                    WideBalanced38::from_i128(floor),
                    "floor {n}/{d}"
                );
                assert_eq!(
                    a.checked_ceil().unwrap(),
                    WideBalanced38::from_i128(ceil),
                    "ceil {n}/{d}"
                );
                assert_eq!(
                    a.checked_trunc().unwrap(),
                    WideBalanced38::from_i128(trunc),
                    "trunc {n}/{d}"
                );
            }
        }
        let z = Rat38::zero();
        assert!(z.checked_floor().unwrap().is_zero());
        assert!(z.checked_ceil().unwrap().is_zero());
        assert!(z.checked_trunc().unwrap().is_zero());
        // Wide value above i128: (38^30 + 1) / 38^29 = 38 + 1/38^29.
        let num = pow38(30).try_add(&WideBalanced38::from_i128(1)).unwrap();
        let den = pow38(29);
        let wide = Rat38::from_wides(num, den).unwrap();
        assert_eq!(
            wide.checked_floor().unwrap(),
            WideBalanced38::from_i128(38)
        );
        assert_eq!(
            wide.checked_ceil().unwrap(),
            WideBalanced38::from_i128(39)
        );
        assert_eq!(
            wide.checked_trunc().unwrap(),
            WideBalanced38::from_i128(38)
        );
        let neg = Rat38::from_wides(
            wide.num().try_neg().unwrap(),
            wide.den().clone(),
        )
        .unwrap();
        assert_eq!(
            neg.checked_floor().unwrap(),
            WideBalanced38::from_i128(-39)
        );
        assert_eq!(
            neg.checked_ceil().unwrap(),
            WideBalanced38::from_i128(-38)
        );
        assert_eq!(
            neg.checked_trunc().unwrap(),
            WideBalanced38::from_i128(-38)
        );
    }

    #[test]
    fn checked_sqrt_exact_and_refusals() {
        let one = r(1, 1);
        for n in -12..=12i128 {
            for d in 1..=8i128 {
                let s = r(n, d);
                let sq = s.checked_mul(&s).unwrap();
                let root = sq.checked_sqrt().unwrap();
                let expected = r(n.abs(), d);
                assert_eq!(root, expected, "sqrt of ({n}/{d})^2");
                assert_eq!(root.checked_mul(&root).unwrap(), sq);
            }
        }
        assert_eq!(Rat38::zero().checked_sqrt().unwrap(), Rat38::zero());
        assert_eq!(one.checked_sqrt().unwrap(), one);
        assert_eq!(r(4, 9).checked_sqrt().unwrap(), r(2, 3));
        assert_eq!(r(9, 4).checked_sqrt().unwrap(), r(3, 2));
        for bad in [
            r(-1, 1),
            r(-4, 9),
            r(2, 1),
            r(3, 4),
            r(4, 3),
            r(1, 2),
            r(9, 10),
        ] {
            assert_eq!(bad.checked_sqrt(), Err(RatError::NoRationalRoot), "{bad}");
        }
        // Wide > i128 exact square, near-square and negative.
        let base = r(38, 1).checked_pow(25).unwrap();
        let sq = base.checked_mul(&base).unwrap();
        assert_eq!(sq.checked_sqrt().unwrap(), base);
        let near = sq.checked_add(&one).unwrap();
        assert_eq!(near.checked_sqrt(), Err(RatError::NoRationalRoot));
        let neg = sq.checked_neg().unwrap();
        assert_eq!(neg.checked_sqrt(), Err(RatError::NoRationalRoot));
        // Width refusal propagates as Arithmetic, not NoRationalRoot; the
        // unit-numerator shortcut admits a denominator longer than the
        // division policy, and isqrt refuses at its first division.
        let huge_den = Rat38::from_wides(
            WideBalanced38::from_i128(1),
            pow38(4096),
        )
        .unwrap();
        assert!(matches!(
            huge_den.checked_sqrt(),
            Err(RatError::Arithmetic(ArithmeticError::OperandTooLong { .. }))
        ));
    }

    #[test]
    fn text_malformed_is_refused() {
        for s in ["1/0", "1/-1", "+01/+1", "-0/+1", "1/2/3", "", "1", "+1/"] {
            assert!(s.parse::<Rat38>().is_err(), "{s}");
        }
    }
}
