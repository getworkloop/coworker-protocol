//! Exact rational arithmetic independent of machine integer size.
//!
//! Digits are stored least-significant first in base ten.

use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Natural(Vec<u8>);

impl Natural {
    fn zero() -> Self { Self(vec![0]) }
    fn is_zero(&self) -> bool { self.0.len() == 1 && self.0[0] == 0 }
    fn is_one(&self) -> bool { self.0.len() == 1 && self.0[0] == 1 }

    fn from_digits(text: &str) -> Option<Self> {
        if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) { return None; }
        let mut value = Self(text.bytes().rev().map(|b| b - b'0').collect());
        value.normalize();
        Some(value)
    }

    fn normalize(&mut self) {
        while self.0.len() > 1 && self.0.last() == Some(&0) { self.0.pop(); }
    }

    fn compare(&self, other: &Self) -> Ordering {
        self.0.len().cmp(&other.0.len()).then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }

    fn add(&self, other: &Self) -> Self {
        let mut digits = Vec::with_capacity(self.0.len().max(other.0.len()) + 1);
        let mut carry = 0;
        for i in 0..self.0.len().max(other.0.len()) {
            let sum = self.0.get(i).copied().unwrap_or(0) + other.0.get(i).copied().unwrap_or(0) + carry;
            digits.push(sum % 10);
            carry = sum / 10;
        }
        if carry != 0 { digits.push(carry); }
        Self(digits)
    }

    // Requires self >= other.
    fn subtract(&self, other: &Self) -> Self {
        debug_assert!(self.compare(other) != Ordering::Less);
        let mut digits = Vec::with_capacity(self.0.len());
        let mut borrow = 0i8;
        for (i, digit) in self.0.iter().enumerate() {
            let mut difference = *digit as i8 - other.0.get(i).copied().unwrap_or(0) as i8 - borrow;
            borrow = if difference < 0 { difference += 10; 1 } else { 0 };
            digits.push(difference as u8);
        }
        let mut result = Self(digits);
        result.normalize();
        result
    }

    fn multiply(&self, other: &Self) -> Self {
        let mut result = vec![0u8; self.0.len() + other.0.len()];
        for (i, left) in self.0.iter().enumerate() {
            let mut carry = 0u16;
            for (j, right) in other.0.iter().enumerate() {
                let sum = result[i + j] as u16 + *left as u16 * *right as u16 + carry;
                result[i + j] = (sum % 10) as u8;
                carry = sum / 10;
            }
            let mut position = i + other.0.len();
            while carry != 0 {
                let sum = result[position] as u16 + carry;
                result[position] = (sum % 10) as u8;
                carry = sum / 10;
                position += 1;
            }
        }
        let mut result = Self(result);
        result.normalize();
        result
    }

    fn div_rem(&self, divisor: &Self) -> Option<(Self, Self)> {
        if divisor.is_zero() { return None; }
        if divisor.is_one() { return Some((self.clone(), Self::zero())); }
        if self.compare(divisor) == Ordering::Less { return Some((Self::zero(), self.clone())); }
        let mut quotient = Vec::with_capacity(self.0.len());
        let mut remainder = Self::zero();
        for digit in self.0.iter().rev() {
            remainder.0.insert(0, *digit);
            remainder.normalize();
            let mut next = 0;
            while remainder.compare(divisor) != Ordering::Less {
                remainder = remainder.subtract(divisor);
                next += 1;
            }
            quotient.push(next);
        }
        quotient.reverse();
        let mut quotient = Self(quotient);
        quotient.normalize();
        Some((quotient, remainder))
    }

    fn gcd(mut a: Self, mut b: Self) -> Self {
        while !b.is_zero() {
            if b.is_one() { return b; }
            let remainder = a.div_rem(&b).expect("nonzero divisor").1;
            a = b;
            b = remainder;
        }
        a
    }

    fn text(&self) -> String { self.0.iter().rev().map(|digit| (b'0' + *digit) as char).collect() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Rational {
    negative: bool,
    numerator: Natural,
    denominator: Natural,
}

impl Rational {
    fn new(negative: bool, numerator: Natural, denominator: Natural) -> Option<Self> {
        if denominator.is_zero() { return None; }
        let gcd = Natural::gcd(numerator.clone(), denominator.clone());
        let numerator = numerator.div_rem(&gcd)?.0;
        let denominator = denominator.div_rem(&gcd)?.0;
        Some(Self { negative: negative && !numerator.is_zero(), numerator, denominator })
    }

    pub(crate) fn from_parts(negative: bool, numerator: &str, denominator: &str) -> Option<Self> {
        Self::new(negative, Natural::from_digits(numerator)?, Natural::from_digits(denominator)?)
    }

    /// Convert a finite JSON decimal exactly. The bound prevents an exponent
    /// from causing unbounded allocation while the runtime's resource policy
    /// for expanded fractions is being designed.
    pub(crate) fn from_decimal(text: &str, max_power: usize) -> Option<Self> {
        let (negative, text) = text.strip_prefix('-').map_or((false, text), |s| (true, s));
        let (mantissa, exponent) = match text.find(['e', 'E']) {
            Some(pos) => (&text[..pos], Some(&text[pos + 1..])),
            None => (text, None),
        };
        let (whole, fractional) = match mantissa.split_once('.') {
            Some((whole, fractional)) if !fractional.is_empty() => (whole, fractional),
            Some(_) => return None,
            None => (mantissa, ""),
        };
        if whole.is_empty() || !whole.bytes().all(|c| c.is_ascii_digit())
            || (whole.len() > 1 && whole.starts_with('0'))
            || !fractional.bytes().all(|c| c.is_ascii_digit()) { return None; }
        if let Some(s) = exponent {
            let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
            if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) { return None; }
        }
        let mut numerator = Natural::from_digits(&format!("{whole}{fractional}"))?;
        if numerator.is_zero() { return Self::new(false, numerator, Natural::from_digits("1")?); }
        let exponent = match exponent { None => 0i64, Some(s) => s.parse::<i64>().ok()? };
        let power = exponent.checked_sub(i64::try_from(fractional.len()).ok()?)?;
        let count = usize::try_from(power.unsigned_abs()).ok()?;
        if count > max_power { return None; }
        let mut denominator = Natural::from_digits("1")?;
        if power >= 0 {
            numerator.0.splice(0..0, std::iter::repeat(0).take(count));
        } else {
            denominator.0.splice(0..0, std::iter::repeat(0).take(count));
        }
        Self::new(negative, numerator, denominator)
    }

    pub(crate) fn add(&self, other: &Self) -> Self {
        let left = self.numerator.multiply(&other.denominator);
        let right = other.numerator.multiply(&self.denominator);
        let (negative, numerator) = if self.negative == other.negative {
            (self.negative, left.add(&right))
        } else if left.compare(&right) != Ordering::Less {
            (self.negative, left.subtract(&right))
        } else {
            (other.negative, right.subtract(&left))
        };
        Self::new(negative, numerator, self.denominator.multiply(&other.denominator)).unwrap()
    }

    pub(crate) fn negate(&self) -> Self {
        let mut result = self.clone();
        if !result.numerator.is_zero() { result.negative = !result.negative; }
        result
    }

    pub(crate) fn absolute(&self) -> Self {
        let mut result = self.clone();
        result.negative = false;
        result
    }

    pub(crate) fn subtract(&self, other: &Self) -> Self { self.add(&other.negate()) }

    pub(crate) fn multiply(&self, other: &Self) -> Self {
        Self::new(self.negative != other.negative, self.numerator.multiply(&other.numerator),
                  self.denominator.multiply(&other.denominator)).unwrap()
    }

    pub(crate) fn divide(&self, other: &Self) -> Option<Self> {
        Self::new(self.negative != other.negative, self.numerator.multiply(&other.denominator),
                  self.denominator.multiply(&other.numerator))
    }

    pub(crate) fn floor(&self) -> Self {
        let (mut whole, remainder) = self.numerator.div_rem(&self.denominator).unwrap();
        if self.negative && !remainder.is_zero() { whole = whole.add(&Natural(vec![1])); }
        Self::new(self.negative, whole, Natural(vec![1])).unwrap()
    }

    pub(crate) fn ceil(&self) -> Self { self.negate().floor().negate() }

    pub(crate) fn compare(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (negative, _) => {
                let order = self.numerator.multiply(&other.denominator)
                    .compare(&other.numerator.multiply(&self.denominator));
                if negative { order.reverse() } else { order }
            }
        }
    }

    pub(crate) fn parts(&self) -> (bool, String, String) {
        (self.negative, self.numerator.text(), self.denominator.text())
    }

    pub(crate) fn finite_decimal_text(&self) -> Option<String> {
        let two = Natural::from_digits("2")?;
        let five = Natural::from_digits("5")?;
        let one = Natural::from_digits("1")?;
        let mut denominator = self.denominator.clone();
        let (mut twos, mut fives) = (0usize, 0usize);
        loop {
            let (quotient, remainder) = denominator.div_rem(&two)?;
            if !remainder.is_zero() { break; }
            denominator = quotient;
            twos += 1;
        }
        loop {
            let (quotient, remainder) = denominator.div_rem(&five)?;
            if !remainder.is_zero() { break; }
            denominator = quotient;
            fives += 1;
        }
        if denominator != one { return None; }
        let places = twos.max(fives);
        let mut digits = self.numerator.clone();
        for _ in twos..places { digits = digits.multiply(&two); }
        for _ in fives..places { digits = digits.multiply(&five); }
        let mut text = digits.text();
        if places != 0 {
            if text.len() <= places {
                text = format!("0.{}{}", "0".repeat(places - text.len()), text);
            } else {
                text.insert(text.len() - places, '.');
            }
        }
        if self.negative { text.insert(0, '-'); }
        Some(text)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Complex {
    pub(crate) real: Rational,
    pub(crate) imaginary: Rational,
}

impl Complex {
    pub(crate) fn add(&self, other: &Self) -> Self {
        Self { real: self.real.add(&other.real), imaginary: self.imaginary.add(&other.imaginary) }
    }

    pub(crate) fn subtract(&self, other: &Self) -> Self {
        Self { real: self.real.subtract(&other.real), imaginary: self.imaginary.subtract(&other.imaginary) }
    }

    pub(crate) fn multiply(&self, other: &Self) -> Self {
        Self {
            real: self.real.multiply(&other.real).subtract(&self.imaginary.multiply(&other.imaginary)),
            imaginary: self.real.multiply(&other.imaginary).add(&self.imaginary.multiply(&other.real)),
        }
    }

    pub(crate) fn divide(&self, other: &Self) -> Option<Self> {
        let magnitude = other.real.multiply(&other.real).add(&other.imaginary.multiply(&other.imaginary));
        Some(Self {
            real: self.real.multiply(&other.real).add(&self.imaginary.multiply(&other.imaginary)).divide(&magnitude)?,
            imaginary: self.imaginary.multiply(&other.real).subtract(&self.real.multiply(&other.imaginary)).divide(&magnitude)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rational(n: &str, d: &str) -> Rational { Rational::from_parts(false, n, d).unwrap() }

    #[test]
    fn rational_operations_are_exact_and_reduced() {
        let third = rational("1", "3");
        let half = rational("1", "2");
        assert_eq!(third.add(&half).parts(), (false, "5".into(), "6".into()));
        assert_eq!(half.subtract(&third).parts(), (false, "1".into(), "6".into()));
        assert_eq!(third.subtract(&half).parts(), (true, "1".into(), "6".into()));
        assert_eq!(third.multiply(&half).parts(), (false, "1".into(), "6".into()));
        assert_eq!(third.divide(&half).unwrap().parts(), (false, "2".into(), "3".into()));
        assert!(third.divide(&rational("0", "1")).is_none());
        assert_eq!(half.subtract(&half).parts(), (false, "0".into(), "1".into()));
        assert_eq!(third.negate().compare(&half.negate()), Ordering::Greater);
        assert_eq!(half.floor().parts(), (false, "0".into(), "1".into()));
        assert_eq!(half.ceil().parts(), (false, "1".into(), "1".into()));
        assert_eq!(half.negate().floor().parts(), (true, "1".into(), "1".into()));
        assert_eq!(half.negate().ceil().parts(), (false, "0".into(), "1".into()));
    }

    #[test]
    fn large_values_are_not_limited_to_machine_integers() {
        let big = rational("900719925474099300000000000000000000000000000", "1");
        assert_eq!(big.add(&rational("1", "1")).parts().1,
                   "900719925474099300000000000000000000000000001");
        assert_eq!(rational("100000000000000000000000000000000000000", "300000000000000000000000000000000000000"),
                   rational("1", "3"));
    }

    #[test]
    fn natural_division_matches_machine_arithmetic() {
        for a in 0u32..300 {
            for b in 1u32..40 {
                let (q, r) = Natural::from_digits(&a.to_string()).unwrap()
                    .div_rem(&Natural::from_digits(&b.to_string()).unwrap()).unwrap();
                assert_eq!((q.text(), r.text()), ((a / b).to_string(), (a % b).to_string()));
            }
        }
    }

    #[test]
    fn large_natural_operations_match_u128() {
        let mut state = 0x1234_5678_9abc_def0u64;
        for _ in 0..2000 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let a = state as u128;
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let b = (state | 1) as u128;
            let left = Natural::from_digits(&a.to_string()).unwrap();
            let right = Natural::from_digits(&b.to_string()).unwrap();
            assert_eq!(left.add(&right).text(), (a + b).to_string());
            assert_eq!(left.multiply(&right).text(), (a * b).to_string());
            let (quotient, remainder) = left.div_rem(&right).unwrap();
            assert_eq!((quotient.text(), remainder.text()), ((a / b).to_string(), (a % b).to_string()));
        }
    }

    #[test]
    fn signed_fraction_operations_match_cross_products() {
        for a in -12i32..=12 {
            for b in 1i32..=9 {
                for c in -12i32..=12 {
                    for d in 1i32..=9 {
                        let left = Rational::from_parts(a < 0, &a.unsigned_abs().to_string(), &b.to_string()).unwrap();
                        let right = Rational::from_parts(c < 0, &c.unsigned_abs().to_string(), &d.to_string()).unwrap();
                        let signed = |n: i32, den: i32| Rational::from_parts(n < 0, &n.unsigned_abs().to_string(), &den.to_string()).unwrap();
                        assert_eq!(left.add(&right), signed(a*d + c*b, b*d));
                        assert_eq!(left.subtract(&right), signed(a*d - c*b, b*d));
                        assert_eq!(left.multiply(&right), signed(a*c, b*d));
                        assert_eq!(left.compare(&right), (a*d).cmp(&(c*b)));
                        if c != 0 {
                            let numerator = a*d*(if c < 0 { -1 } else { 1 });
                            assert_eq!(left.divide(&right).unwrap(), signed(numerator, b*c.abs()));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn rejects_invalid_parts() {
        assert!(Rational::from_parts(false, "1", "0").is_none());
        assert!(Rational::from_parts(false, "-1", "2").is_none());
        assert!(Rational::from_parts(false, "", "2").is_none());
    }

    #[test]
    fn complex_arithmetic_uses_exact_components() {
        let one = rational("1", "1");
        let zero = rational("0", "1");
        let i = Complex { real: zero.clone(), imaginary: one.clone() };
        let z = Complex { real: one.clone(), imaginary: one.clone() };
        let negative_one = Complex { real: one.negate(), imaginary: zero.clone() };
        assert_eq!(i.multiply(&i), negative_one);
        assert_eq!(z.divide(&z).unwrap(), Complex { real: one.clone(), imaginary: zero.clone() });
        assert_eq!(z.add(&i).subtract(&i), z);
        assert!(z.divide(&Complex { real: zero.clone(), imaginary: zero }).is_none());
    }

    #[test]
    fn decimal_conversion_preserves_exact_value() {
        assert_eq!(Rational::from_decimal("1e-8", 100).unwrap(), rational("1", "100000000"));
        assert_eq!(Rational::from_decimal("-12.50e+2", 100).unwrap().parts(),
                   (true, "1250".into(), "1".into()));
        assert_eq!(Rational::from_decimal("-0.0e99999999999999999999999", 1).unwrap(), rational("0", "1"));
        assert!(Rational::from_decimal("1e-1000", 100).is_none());
        for invalid in ["", "01", "1.", ".1", "1e", "1e++2", "1e2e3"] {
            assert!(Rational::from_decimal(invalid, 100).is_none(), "{invalid}");
        }
        assert_eq!(rational("1", "8").finite_decimal_text().as_deref(), Some("0.125"));
        assert_eq!(rational("1", "2").negate().finite_decimal_text().as_deref(), Some("-0.5"));
        assert!(rational("1", "3").finite_decimal_text().is_none());
    }
}
