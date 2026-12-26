//! One numeric identity for comparisons and join buckets.

use std::cmp::Ordering;

use serde_json::Number;

use super::value::eval_error;
use crate::Error;

#[cfg(test)]
mod tests;

#[derive(Debug, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    Integer(i128),
    // Canonical signed decimal digits outside the i128 range.
    Wide(Box<str>),
    // Only finite non-integral floats reach this variant.
    Fraction(u64),
}

impl Key {
    pub(crate) fn new(number: &Number) -> Option<Self> {
        if let Some(integer) = number.as_i128() {
            return Some(Self::Integer(integer));
        }
        if number.is_f64() {
            return number.as_f64().filter(|n| n.is_finite()).map(Self::float);
        }

        // With arbitrary_precision the remaining token can be a very long
        // integer or an out-of-range decimal. Never expand an input exponent.
        let text = number.to_string();
        if text.contains(['.', 'e', 'E']) {
            return None;
        }
        Some(Self::Wide(text.into_boxed_str()))
    }

    fn float(value: f64) -> Self {
        // -2^127 is exactly representable. Its positive counterpart is
        // excluded, since rounding i128::MAX to f64 would yield 2^127.
        #[allow(clippy::cast_precision_loss)]
        const MIN: f64 = i128::MIN as f64;
        if value.fract() != 0.0 {
            return Self::Fraction(value.to_bits());
        }
        if (MIN..-MIN).contains(&value) {
            #[allow(clippy::cast_possible_truncation)]
            return Self::Integer(value as i128);
        }
        // Fixed-point formatting yields the exact integral value of this
        // binary float, at most 309 digits, without shortest-form rounding.
        Self::Wide(format!("{value:.0}").into_boxed_str())
    }

    fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Integer(a), Self::Integer(b)) => a.cmp(b),
            (Self::Fraction(a), Self::Fraction(b)) => {
                f64::from_bits(*a).total_cmp(&f64::from_bits(*b))
            }
            (Self::Integer(n), Self::Fraction(bits)) => compare_fraction(*n, *bits),
            (Self::Fraction(bits), Self::Integer(n)) => compare_fraction(*n, *bits).reverse(),
            (Self::Wide(a), Self::Wide(b)) => compare_wide(a, b),
            (Self::Wide(n), _) => sign(n),
            (_, Self::Wide(n)) => sign(n).reverse(),
        }
    }
}

pub(super) fn compare(left: &Number, right: &Number) -> Result<Ordering, Error> {
    let key = |n| Key::new(n).ok_or_else(|| eval_error("invalid floating-point number"));
    Ok(key(left)?.compare(&key(right)?))
}

fn compare_fraction(integer: i128, bits: u64) -> Ordering {
    // A non-integral f64 has magnitude below 2^52. The integer equal to
    // its floor is strictly smaller, even for negative fractions.
    #[allow(clippy::cast_possible_truncation)]
    let floor = f64::from_bits(bits).floor() as i128;
    integer.cmp(&floor).then(Ordering::Less)
}

fn sign(digits: &str) -> Ordering {
    if digits.starts_with('-') {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

fn compare_wide(a: &str, b: &str) -> Ordering {
    let magnitude = |x: &str, y: &str| x.len().cmp(&y.len()).then_with(|| x.cmp(y));
    match (a.strip_prefix('-'), b.strip_prefix('-')) {
        (None, None) => magnitude(a, b),
        (Some(x), Some(y)) => magnitude(y, x),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
    }
}
