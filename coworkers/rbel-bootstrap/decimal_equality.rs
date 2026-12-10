//! Experimental exact equality for finite decimals and ordinary rational values.
//! Exponents remain decimal text; no power of ten is expanded.
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Signed { negative: bool, magnitude: String }

fn trim(n: &str) -> &str {
    let n = n.trim_start_matches('0');
    if n.is_empty() { "0" } else { n }
}
fn cmp(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}
fn add(a: &str, b: &str) -> String {
    let mut a = a.bytes().rev(); let mut b = b.bytes().rev();
    let mut out = Vec::new(); let mut carry = 0;
    loop {
        let x = a.next(); let y = b.next();
        if x.is_none() && y.is_none() && carry == 0 { break; }
        let n = x.map_or(0, |v| v-b'0') + y.map_or(0, |v| v-b'0') + carry;
        out.push(b'0' + n % 10); carry = n / 10;
    }
    out.reverse(); String::from_utf8(out).unwrap()
}
// Requires a >= b, both canonical.
fn sub(a: &str, b: &str) -> String {
    let mut b = b.bytes().rev(); let mut borrow = 0i8; let mut out = Vec::new();
    for x in a.bytes().rev() {
        let mut n = (x-b'0') as i8 - b.next().map_or(0, |v| (v-b'0') as i8) - borrow;
        borrow = if n < 0 { n += 10; 1 } else { 0 };
        out.push(b'0' + n as u8);
    }
    out.reverse(); let s = String::from_utf8(out).unwrap(); trim(&s).to_owned()
}
impl Signed {
    fn new(negative: bool, magnitude: &str) -> Self {
        let magnitude = trim(magnitude).to_owned();
        Self { negative: negative && magnitude != "0", magnitude }
    }
    fn plus(&self, rhs: &Self) -> Self {
        if self.negative == rhs.negative { return Self::new(self.negative, &add(&self.magnitude, &rhs.magnitude)); }
        match cmp(&self.magnitude, &rhs.magnitude) {
            Ordering::Greater | Ordering::Equal => Self::new(self.negative, &sub(&self.magnitude, &rhs.magnitude)),
            Ordering::Less => Self::new(rhs.negative, &sub(&rhs.magnitude, &self.magnitude)),
        }
    }
    fn offset(&self, negative: bool, value: usize) -> Self {
        self.plus(&Self::new(negative, &value.to_string()))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Decimal { negative: bool, digits: String, power: Signed }

impl Decimal {
    fn normalized(negative: bool, digits: &str, power: Signed) -> Self {
        let digits = trim(digits);
        if digits == "0" { return Self { negative: false, digits: "0".into(), power: Signed::new(false, "0") }; }
        let without_zeros = digits.trim_end_matches('0');
        let power = power.offset(false, digits.len() - without_zeros.len());
        Self { negative, digits: without_zeros.to_owned(), power }
    }
    pub(super) fn from_json(text: &str) -> Option<Self> {
        let (negative, s) = text.strip_prefix('-').map_or((false, text), |s| (true, s));
        let (mantissa, exponent) = s.find(['e', 'E']).map_or((s, None), |at| (&s[..at], Some(&s[at+1..])));
        let (whole, fraction) = mantissa.split_once('.').map_or((mantissa, None), |(w, f)| (w, Some(f)));
        if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) || (whole.len() > 1 && whole.starts_with('0')) { return None; }
        if fraction.is_some_and(|f| f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit())) { return None; }
        let exponent = exponent.unwrap_or("0");
        let (exp_neg, exponent) = if let Some(s) = exponent.strip_prefix('-') { (true, s) } else { (false, exponent.strip_prefix('+').unwrap_or(exponent)) };
        if exponent.is_empty() || !exponent.bytes().all(|b| b.is_ascii_digit()) { return None; }
        let fraction = fraction.unwrap_or("");
        let power = Signed::new(exp_neg, exponent).offset(true, fraction.len());
        Some(Self::normalized(negative, &format!("{whole}{fraction}"), power))
    }
    pub(super) fn from_rational(negative: bool, numerator: usize, denominator: usize) -> Option<Self> {
        if denominator == 0 { return None; }
        let mut a = numerator; let mut b = denominator;
        while b != 0 { (a, b) = (b, a % b); }
        let gcd = a; let numerator = numerator / gcd; let mut denominator = denominator / gcd;
        let mut twos = 0; let mut fives = 0;
        while denominator % 2 == 0 { denominator /= 2; twos += 1; }
        while denominator % 5 == 0 { denominator /= 5; fives += 1; }
        if denominator != 1 { return None; }
        let places = twos.max(fives);
        let mut digits = numerator.to_string();
        for _ in twos..places { digits = mul_digit(&digits, 2); }
        for _ in fives..places { digits = mul_digit(&digits, 5); }
        Some(Self::normalized(negative, &digits, Signed::new(true, &places.to_string())))
    }
}
fn mul_digit(digits: &str, multiplier: u8) -> String {
    let mut out = Vec::new(); let mut carry = 0;
    for digit in digits.bytes().rev() {
        let v = (digit - b'0') * multiplier + carry;
        out.push(b'0' + v % 10); carry = v / 10;
    }
    if carry != 0 { out.push(b'0' + carry); }
    out.reverse(); String::from_utf8(out).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn exact_and_large_exponents() {
        for (a,b) in [("1e-8","0.00000001"), ("-0.00e999999999999999999999", "0"),
            ("10e999999999999999999999", "1e1000000000000000000000"),
            ("100e-1000000000000000000000000", "1e-999999999999999999999998")] {
            assert_eq!(Decimal::from_json(a), Decimal::from_json(b), "{a} {b}");
        }
        assert_ne!(Decimal::from_json("1e-8"), Decimal::from_json("-1e-8"));
        for bad in ["", "+1", "01", "1.", "1e+", "1x", "--1", "1.2.3"] { assert!(Decimal::from_json(bad).is_none(), "{bad}"); }
    }
    #[test] fn ordinary_fractions() {
        for (n,d,text) in [(1,2,"0.5"), (1,8,"0.125"), (3,20,"0.15"), (6,12,"0.5"), (0,3,"0")] {
            assert_eq!(Decimal::from_rational(false,n,d), Decimal::from_json(text), "{n}/{d}");
        }
        assert_eq!(Decimal::from_rational(false,1,3), None);
        assert_eq!(Decimal::from_rational(false,1,0), None);
        assert_eq!(Decimal::from_rational(true,1,2), Decimal::from_json("-0.5"));
    }
    #[test] fn signed_exponent_arithmetic_matches_small_integers() {
        for a in -150i32..=150 {
            for b in -150i32..=150 {
                let left = Signed::new(a < 0, &a.unsigned_abs().to_string());
                let right = Signed::new(b < 0, &b.unsigned_abs().to_string());
                let expected = a + b;
                assert_eq!(left.plus(&right), Signed::new(expected < 0, &expected.unsigned_abs().to_string()));
            }
        }
    }
    #[test] fn hundredths_match_reduced_rationals() {
        for n in 0..100 {
            let text = format!("0.{n:02}");
            assert_eq!(Decimal::from_rational(false, n, 100), Decimal::from_json(&text));
        }
    }
}
