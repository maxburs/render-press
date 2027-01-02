//! A decimal number of up to 38 digits, times a power of ten.

use std::cmp::Ordering;

/// The most digits that always fit in an `i128`.
const DIGITS: u32 = 38;

/// `mantissa` × 10^`exponent`, with no trailing zeros in the mantissa, so
/// that equal numbers are equal bit for bit. The mantissa is in two halves
/// so that an `Option` of this takes 24 bytes rather than 48.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Exact {
    high: i64,
    low: u64,
    exponent: i32,
    niche: Niche,
}

/// Gives `Option<Exact>` somewhere to keep its `None`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
enum Niche {
    Filled,
}

/// Rounded to the nearest whole number, and halves away from 0.
fn divide(m: i128, by: i128) -> i128 {
    let up = (m % by).unsigned_abs() * 2 >= by.unsigned_abs();
    m / by + i128::from(up) * m.signum() * by.signum()
}

impl Exact {
    pub const ZERO: Exact = Exact::raw(0, 0);

    const fn raw(mantissa: i128, exponent: i32) -> Exact {
        Exact {
            high: (mantissa >> 64) as i64,
            low: mantissa as u64,
            exponent,
            niche: Niche::Filled,
        }
    }

    pub fn new(mut mantissa: i128, mut exponent: i32) -> Exact {
        if mantissa == 0 {
            return Exact::ZERO;
        }
        // Most mantissas fit in 64 bits, which divide far faster.
        if let Ok(mut small) = i64::try_from(mantissa) {
            while small % 10 == 0 {
                small /= 10;
                exponent += 1;
            }
            return Exact::raw(small.into(), exponent);
        }
        // The largest mantissas have 39 digits, one too many to align.
        if mantissa.unsigned_abs() >= 10u128.pow(DIGITS as u32) {
            mantissa = divide(mantissa, 10);
            exponent += 1;
        }
        while mantissa % 10 == 0 {
            mantissa /= 10;
            exponent += 1;
        }
        Exact::raw(mantissa, exponent)
    }

    fn mantissa(self) -> i128 {
        (i128::from(self.high) << 64) | i128::from(self.low)
    }

    /// Its whole number and power of ten.
    pub fn parts(self) -> (i128, i32) {
        (self.mantissa(), self.exponent)
    }

    /// Its whole number at a lower power of ten, if that fits.
    pub fn at(self, exponent: i32) -> Option<i128> {
        let by = self.exponent.checked_sub(exponent)?.try_into().ok()?;
        self.mantissa().checked_mul(10i128.checked_pow(by)?)
    }

    /// Reads digits with an optional sign, point and exponent. Digits past
    /// the 38th are rounded off, half to even.
    pub fn parse(text: &str) -> Option<Exact> {
        let b = text.as_bytes();
        let negative = b.first() == Some(&b'-');
        let mut i = usize::from(matches!(b.first(), Some(b'-' | b'+')));
        let (mut mantissa, mut exponent) = (0i128, 0i32);
        let (mut seen, mut kept, mut point) = (false, 0, false);
        // The first digit dropped, and whether any after it isn't 0.
        let (mut dropped, mut more) = (None, false);
        while let Some(&c) = b.get(i) {
            match c {
                b'0'..=b'9' => {
                    seen = true;
                    if kept < DIGITS {
                        mantissa = mantissa * 10 + i128::from(c - b'0');
                        kept += u32::from(mantissa != 0);
                        exponent -= i32::from(point);
                    } else {
                        if dropped.is_none() {
                            dropped = Some(c - b'0');
                        } else {
                            more |= c != b'0';
                        }
                        exponent += i32::from(!point);
                    }
                }
                b'.' if !point => point = true,
                b'e' | b'E' => {
                    exponent = exponent.checked_add(text[i + 1..].parse::<i32>().ok()?)?;
                    i = b.len();
                    break;
                }
                _ => return None,
            }
            i += 1;
        }
        if !seen || i < b.len() {
            return None;
        }
        if let Some(d) = dropped
            && (d > 5 || (d == 5 && (more || mantissa % 2 == 1)))
        {
            mantissa += 1;
        }
        // Past this, no float comes near it, and adding to it could overflow.
        if mantissa != 0 && exponent.unsigned_abs() > 1_000_000 {
            return None;
        }
        Some(Exact::new(
            if negative { -mantissa } else { mantissa },
            exponent,
        ))
    }

    /// The fewest digits that read back as the same float, so an `f32` of
    /// 0.1 is 0.1.
    pub fn from_f64(v: f64) -> Option<Exact> {
        v.is_finite().then(|| Exact::parse(&format!("{v:e}")))?
    }

    pub fn from_f32(v: f32) -> Option<Exact> {
        v.is_finite().then(|| Exact::parse(&format!("{v:e}")))?
    }

    /// The nearest float, infinite past a float's range.
    pub fn to_f64(self) -> f64 {
        let (m, e) = (self.mantissa(), self.exponent);
        // Floats hold both of these exactly, so the result is rounded once.
        if m.unsigned_abs() <= 1 << 53 && e.unsigned_abs() <= 22 {
            let power = POWERS[e.unsigned_abs() as usize];
            return if e < 0 {
                m as f64 / power
            } else {
                m as f64 * power
            };
        }
        format!("{m}e{e}").parse().unwrap()
    }

    /// Both mantissas, at the same exponent: `None` if one doesn't fit there.
    fn align(self, other: Exact) -> Option<(i128, i128, i32)> {
        let (a, b) = (self.mantissa(), other.mantissa());
        let up = |m: i128, by: i32| m.checked_mul(10i128.checked_pow(by.try_into().ok()?)?);
        let by = self.exponent.checked_sub(other.exponent)?;
        if by >= 0 {
            Some((up(a, by)?, b, other.exponent))
        } else {
            Some((a, up(b, -by)?, self.exponent))
        }
    }

    /// The power of ten of its first digit.
    fn top(self) -> i32 {
        self.mantissa().unsigned_abs().checked_ilog10().unwrap_or(0) as i32 + self.exponent
    }

    /// The sum, exact if it needs at most 38 digits, and rounded to 36 or
    /// more if not.
    pub fn plus(self, other: Exact) -> Exact {
        if let Some((a, b, e)) = self.align(other)
            && let Some(sum) = a.checked_add(b)
        {
            return Exact::new(sum, e);
        }
        if other == Exact::ZERO {
            return self;
        }
        if self == Exact::ZERO {
            return other;
        }
        // One digit spare, so that the sum can't overflow.
        let last = self.top().max(other.top()) - (DIGITS as i32 - 2);
        Exact::new(self.rounded_to(last) + other.rounded_to(last), last)
    }

    /// The mantissa at an exponent at which it fits.
    fn rounded_to(self, exponent: i32) -> i128 {
        let (m, by) = (self.mantissa(), exponent - self.exponent);
        if by <= 0 {
            return m * 10i128.pow(by.unsigned_abs());
        }
        match 10i128.checked_pow(by.unsigned_abs()) {
            None => 0,
            Some(p) => {
                let (q, r) = (m / p, m % p);
                q + i128::from(r.unsigned_abs() * 2 >= p.unsigned_abs()) * m.signum()
            }
        }
    }

    pub fn minus(self, other: Exact) -> Exact {
        self.plus(Exact::raw(-other.mantissa(), other.exponent))
    }

    /// Times a whole number over another, such as 5/9: exact if it divides.
    pub fn scaled(self, times: i64, over: i64) -> Option<Exact> {
        let mut m = self.mantissa().checked_mul(times.into())?;
        let mut e = self.exponent;
        while m % i128::from(over) != 0
            && let Some(more) = m.checked_mul(10)
        {
            (m, e) = (more, e - 1);
        }
        Some(Exact::new(divide(m, over.into()), e))
    }

    pub fn text(self) -> String {
        let (m, e) = (self.mantissa(), self.exponent);
        let sign = if m < 0 { "-" } else { "" };
        let digits = m.unsigned_abs().to_string();
        match e {
            0..=30 => format!("{sign}{digits}{}", "0".repeat(e as usize)),
            -40..=-1 => {
                let places = e.unsigned_abs() as usize;
                let padded = format!("{digits:0>width$}", width = places + 1);
                let (whole, fraction) = padded.split_at(padded.len() - places);
                format!("{sign}{whole}.{fraction}")
            }
            _ => format!("{sign}{digits}e{e}"),
        }
    }
}

const POWERS: [f64; 23] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
];

impl Ord for Exact {
    fn cmp(&self, other: &Exact) -> Ordering {
        let (a, b) = (self.mantissa(), other.mantissa());
        if self.exponent == other.exponent {
            return a.cmp(&b);
        }
        a.signum().cmp(&b.signum()).then_with(|| {
            if a == 0 {
                return Ordering::Equal;
            }
            match self.top().cmp(&other.top()) {
                // With the same top digit, neither needs more than 38 digits.
                Ordering::Equal => {
                    let (a, b, _) = self.align(*other).unwrap();
                    a.cmp(&b)
                }
                order if a < 0 => order.reverse(),
                order => order,
            }
        })
    }
}

impl PartialOrd for Exact {
    fn partial_cmp(&self, other: &Exact) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl std::fmt::Debug for Exact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn read(s: &str) -> Exact {
        Exact::parse(s).unwrap()
    }

    #[test]
    fn an_option_takes_24_bytes() {
        assert_eq!(size_of::<Option<Exact>>(), 24);
    }

    #[test]
    fn holds_what_a_128_bit_float_does() {
        // One and the next float after it, in the 36 digits that read back
        // as the same float, then the largest and the smallest normal ones.
        let next = read("1.00000000000000000000000000000000019");
        assert!(next > read("1"));
        assert_eq!(next.minus(read("1")).to_f64(), 1.9e-34);
        let largest = read("1.18973149535723176508575932662800702e4932");
        let smallest = read("3.36210314311209350626267781732175260e-4932");
        assert!(largest > read("1e4932") && smallest > Exact::ZERO);
        assert!(largest.minus(smallest) == largest);
    }

    #[test]
    fn refuses_exponents_that_would_overflow() {
        assert_eq!(Exact::parse("10e2147483647"), None);
        assert_eq!(Exact::parse("0e2147483647"), Some(Exact::ZERO));
    }

    #[test]
    fn rounds_past_38_digits() {
        assert_eq!(read(&format!("1{}", "0".repeat(60))).text(), "1e60");
        let ether =
            "115792089237316195423570985008687907853269984665640564039457584007913129639935";
        assert_eq!(
            read(ether).text(),
            "11579208923731619542357098500868790785e40"
        );
    }

    #[test]
    fn divides_to_the_nearest() {
        assert!(read("2").scaled(1, 3).unwrap().text().ends_with("67"));
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(200_000))]

        // Totals can have 39 digits, which rounding has to bring back to 38.
        #[test]
        fn long_numbers_compare_and_add(a in any::<i128>(), b in any::<i128>(), e in -45i32..45, f in -45i32..45) {
            let (x, y) = (Exact::new(a, e), Exact::new(b, f));
            prop_assert_eq!(x.cmp(&y), y.cmp(&x).reverse());
            prop_assert_eq!(x.plus(y), y.plus(x));
            if e == f {
                prop_assert!(a.cmp(&b) == x.cmp(&y) || x == y);
            }
        }

        // What draws the same charts as today: a value written in text
        // gives the float that Rust's own parser gives.
        #[test]
        fn gives_the_float_rust_reads(m in any::<i64>(), places in 0usize..25, e in -330i32..310) {
            let digits = format!("{:0>width$}", m.unsigned_abs(), width = places + 1);
            let (whole, fraction) = digits.split_at(digits.len() - places);
            let sign = if m < 0 { "-" } else { "" };
            let plain = format!("{sign}{whole}.{fraction}");
            for text in [format!("{plain}e{e}"), plain] {
                let float: f64 = text.parse().unwrap();
                prop_assert_eq!(read(&text).to_f64(), float, "{}", text);
            }
        }

        #[test]
        fn floats_round_trip(bits in any::<u64>()) {
            let v = f64::from_bits(bits);
            if v.is_finite() {
                prop_assert_eq!(Exact::from_f64(v).unwrap().to_f64(), v);
            }
        }

        #[test]
        fn orders_and_adds_as_integers_do(a in any::<i64>(), b in any::<i64>(), e in -9i32..9) {
            let (x, y) = (Exact::new(a.into(), e), Exact::new(b.into(), e));
            prop_assert_eq!(x.cmp(&y), a.cmp(&b));
            prop_assert_eq!(x.plus(y), Exact::new(i128::from(a) + i128::from(b), e));
            prop_assert_eq!(x.minus(y).plus(y), x);
        }

        // Across exponents, against a comparison of the digits written out.
        #[test]
        fn orders_numbers_of_any_size(a in any::<i32>(), b in any::<i32>(), e in 0i32..25, f in 0i32..25) {
            let (x, y) = (Exact::new(a.into(), e), Exact::new(b.into(), f));
            let wide = |m: i32, e: i32| i128::from(m) * 10i128.pow(e.unsigned_abs());
            prop_assert_eq!(x.cmp(&y), wide(a, e).cmp(&wide(b, f)));
        }
    }
}
