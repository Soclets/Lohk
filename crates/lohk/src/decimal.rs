//! Exact numbers (D116, D124, D125, D127, D254). A `Decimal` is an integer times a power of ten, so `0.1` is exactly a tenth.
//!
//! With at most 34 digits in front of its point it's a [`SmallDecimal`], IEEE 754's decimal128: 34 digits in all, a power
//! of ten down to -6176, and rounded past them to the nearest, a tie to the even one. With more, it's whole, and grows by
//! as many digits as it takes, so a number never rounds in front of its point. Each operation keeps the power of ten IEEE 754
//! prefers for it, which is how `1.50 + 1.50` comes out as `3.00` (D125). Everything is worked out exactly first and
//! rounded once, so every answer is the correctly rounded one.
// The counts of digits and powers of ten here are far inside every type they're cast between.
#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]

use std::cmp::Ordering;

use crate::big::Big;
use crate::check::tree::Rounding;
use crate::maths::round_dyadic;
use crate::wide::{Limbs, Wide};

/// The most digits a `Decimal` keeps.
pub const DIGITS: u64 = 34;
/// The smallest power of ten a `Decimal`'s last digit can stand for.
pub const EXPONENT_MIN: i64 = -6176;
/// The largest.
pub const EXPONENT_MAX: i64 = 6111;
/// Past this many digits, a power is worked out by narrowing it down instead of exactly.
const EXACT_POWER_DIGITS: u64 = 4000;

/// Why a decimal operation has no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberError {
    /// Dividing by zero.
    ByZero,
    /// More than 34 digits in front of the point, for a [`SmallDecimal`], which a [`Decimal`] grows past.
    TooBig,
    /// A negative number's square root.
    Negative,
}

const POWERS_OF_TEN: [u128; 39] = {
    let mut powers = [1u128; 39];
    let mut index = 1;
    while index < 39 {
        powers[index] = powers[index - 1] * 10;
        index += 1;
    }
    powers
};

/// How many powers of ten are kept once worked out: about 0.8 MB at most, for the whole process, filled only as asked.
const KEPT_POWERS: usize = 2048;

/// Powers of ten past a `u128`, each worked out the first time it's asked for and kept: rounding and counting digits
/// ask for the same ones over and over, and working one out is several multiplications of big numbers.
static KEPT: [std::sync::OnceLock<Big>; KEPT_POWERS] = [const { std::sync::OnceLock::new() }; KEPT_POWERS];

/// 10^power.
fn ten_to(power: u64) -> std::borrow::Cow<'static, Big> {
    if let Some(&small) = POWERS_OF_TEN.get(power as usize) {
        return std::borrow::Cow::Owned(Big::from_u128(small));
    }
    match KEPT.get(power as usize) {
        Some(kept) => std::borrow::Cow::Borrowed(kept.get_or_init(|| Big::from_u64(10).power(power))),
        None => std::borrow::Cow::Owned(Big::from_u64(10).power(power)),
    }
}

/// How many digits a number has; 0 for zero.
fn digits_of(value: u128) -> u32 {
    if value == 0 { 0 } else { value.ilog10() + 1 }
}

/// How many digits an integer's size has; 0 for zero.
#[must_use]
pub fn digit_count(value: &Big) -> u64 {
    if let Some(small) = value.to_u128_magnitude() {
        return POWERS_OF_TEN.iter().position(|&power| power > small).unwrap_or(39) as u64;
    }
    let magnitude = value.abs();
    // log10(2) is about 0.30103, so the count is one of two next to this; the powers of ten settle which.
    let mut count = (magnitude.bits() * 30_103 / 100_000).max(1);
    while magnitude.compare(&ten_to(count)) != Ordering::Less {
        count += 1;
    }
    while count > 1 && magnitude.compare(&ten_to(count - 1)) == Ordering::Less {
        count -= 1;
    }
    count
}

/// An exact value, with every digit it takes: `coefficient × 10^exponent`, the coefficient carrying the sign. What a
/// [`Decimal`]'s answer is worked out as before it's rounded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exact {
    pub coefficient: Big,
    pub exponent: i64,
}

impl Exact {
    #[must_use]
    pub fn new(coefficient: Big, exponent: i64) -> Exact {
        Exact { coefficient, exponent }
    }

    #[must_use]
    pub fn from_int(value: i64) -> Exact {
        Exact::new(Big::from_i64(value), 0)
    }

    #[must_use]
    pub fn from_big(value: Big) -> Exact {
        Exact::new(value, 0)
    }

    /// Reads a number written out: digits with a `.` between digits when it has a fraction, and `_` between
    /// digits, as a script writes a number, with no sign.
    #[must_use]
    pub fn read(text: &str) -> Option<Exact> {
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let clean = |part: &str| -> Option<String> {
            let digits: String = part.chars().filter(|&character| character != '_').collect();
            (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())).then_some(digits)
        };
        let whole = clean(whole)?;
        let fraction = if text.contains('.') { clean(fraction)? } else { String::new() };
        let coefficient = Big::parse(&format!("{whole}{fraction}"))?;
        Some(Exact::new(coefficient, -(fraction.len() as i64)))
    }

    /// Reads a number from text, as `be.Decimal` and `be.Exact` do (D126): spaces and tabs around it are
    /// ignored, a `+` or `-` in front is fine, and the number is digits with a `.` between digits when it has a
    /// fraction, as `be.Int` reads an integer (Unio D95, D143).
    #[must_use]
    pub fn from_text(text: &str) -> Option<Exact> {
        let trimmed = text.trim_matches(|character| character == ' ' || character == '\t');
        let (negative, rest) = match trimmed.as_bytes().first() {
            Some(b'-') => (true, trimmed.get(1..)?),
            Some(b'+') => (false, trimmed.get(1..)?),
            _ => (false, trimmed),
        };
        if rest.contains('_') {
            return None;
        }
        let value = Exact::read(rest)?;
        Some(if negative { value.negated() } else { value })
    }

    /// A `BinRat`'s exact value.
    #[must_use]
    pub fn from_bin_rat(value: f64) -> Exact {
        if value == 0.0 || !value.is_finite() {
            return Exact::default();
        }
        let bits = value.to_bits();
        let exponent_bits = ((bits >> 52) & 0x7ff) as i64;
        let fraction = bits & ((1 << 52) - 1);
        let (mantissa, power) =
            if exponent_bits == 0 { (fraction, -1074) } else { (fraction | (1 << 52), exponent_bits - 1075) };
        // An odd mantissa, so the decimal has no trailing zeros.
        let zeros = mantissa.trailing_zeros();
        let (mantissa, power) = (Big::from_u64(mantissa >> zeros), power + i64::from(zeros));
        let exact = if power >= 0 {
            Exact::new(mantissa.shift_left(power as u64), 0)
        } else {
            // m / 2^k = m × 5^k / 10^k.
            let k = power.unsigned_abs();
            Exact::new(mantissa.multiply(&Big::from_u64(5).power(k)), -(k as i64))
        };
        if value < 0.0 { exact.negated() } else { exact }
    }

    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.coefficient.is_zero()
    }

    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.coefficient.is_negative()
    }

    #[must_use]
    pub fn negated(&self) -> Exact {
        Exact::new(self.coefficient.negated(), self.exponent)
    }

    #[must_use]
    pub fn abs(&self) -> Exact {
        Exact::new(self.coefficient.abs(), self.exponent)
    }

    /// How many digits it holds: its size, for counting memory and work.
    #[must_use]
    pub fn digits(&self) -> u64 {
        digit_count(&self.coefficient)
    }

    /// The same amount with trailing zeros taken off its coefficient, while its exponent stays at most `towards`.
    #[must_use]
    pub fn trimmed(mut self, towards: i64) -> Exact {
        if self.coefficient.is_zero() {
            self.exponent = self.exponent.max(towards);
            return self;
        }
        let ten = Big::from_u64(10);
        while self.exponent < towards {
            match self.coefficient.divide_truncating(&ten) {
                Some((quotient, remainder)) if remainder.is_zero() => {
                    self.coefficient = quotient;
                    self.exponent += 1;
                }
                _ => break,
            }
        }
        self
    }

    /// Both coefficients at the smaller of the two exponents: one already there is lent as it is, not multiplied by
    /// one.
    fn aligned<'a>(&'a self, other: &'a Exact) -> (std::borrow::Cow<'a, Big>, std::borrow::Cow<'a, Big>, i64) {
        let exponent = self.exponent.min(other.exponent);
        let scaled = |value: &'a Exact| {
            if value.exponent == exponent {
                std::borrow::Cow::Borrowed(&value.coefficient)
            } else {
                std::borrow::Cow::Owned(value.coefficient.multiply(&ten_to((value.exponent - exponent) as u64)))
            }
        };
        (scaled(self), scaled(other), exponent)
    }

    #[must_use]
    pub fn add(&self, other: &Exact) -> Exact {
        let (left, right, exponent) = self.aligned(other);
        Exact::new(left.add(&right), exponent)
    }

    #[must_use]
    pub fn subtract(&self, other: &Exact) -> Exact {
        let (left, right, exponent) = self.aligned(other);
        Exact::new(left.subtract(&right), exponent)
    }

    #[must_use]
    pub fn multiply(&self, other: &Exact) -> Exact {
        Exact::new(self.coefficient.multiply(&other.coefficient), self.exponent + other.exponent)
    }

    /// Compares amounts, so `3.00` and `3.0` are the same (D125).
    #[must_use]
    pub fn compare(&self, other: &Exact) -> Ordering {
        let (left_negative, right_negative) = (self.is_negative(), other.is_negative());
        if left_negative != right_negative {
            return if left_negative { Ordering::Less } else { Ordering::Greater };
        }
        match (self.is_zero(), other.is_zero()) {
            (true, true) => return Ordering::Equal,
            (true, false) => return if right_negative { Ordering::Greater } else { Ordering::Less },
            (false, true) => return if left_negative { Ordering::Less } else { Ordering::Greater },
            (false, false) => {}
        }
        // Where the leading digits stand settles it unless they stand at the same place.
        let left_top = self.exponent + self.digits() as i64;
        let right_top = other.exponent + other.digits() as i64;
        if left_top != right_top {
            let bigger = if left_top > right_top { Ordering::Greater } else { Ordering::Less };
            return if left_negative { bigger.reverse() } else { bigger };
        }
        let (left, right, _) = self.aligned(other);
        left.compare(&right)
    }

    /// `div` and `rem` (D127): the integer of times `other` goes into this, rounded down or towards zero, and
    /// what's left over, exactly.
    ///
    /// # Errors
    ///
    /// `ByZero`.
    pub fn divide_int(&self, other: &Exact, floor: bool) -> Result<(Big, Exact), NumberError> {
        let (left, right, exponent) = self.aligned(other);
        let divided = if floor { left.divide_floor(&right) } else { left.divide_truncating(&right) };
        let (quotient, remainder) = divided.ok_or(NumberError::ByZero)?;
        Ok((quotient, Exact::new(remainder, exponent)))
    }

    /// Rounded to an integer (D126, Unio D178).
    #[must_use]
    pub fn to_int(&self, rounding: Rounding) -> Big {
        if self.exponent >= 0 {
            return self.coefficient.multiply(&ten_to(self.exponent as u64));
        }
        let divisor = ten_to(self.exponent.unsigned_abs());
        let Some((floor, left)) = self.coefficient.divide_floor(&divisor) else { return Big::zero() };
        if left.is_zero() {
            return floor;
        }
        let one = Big::from_u64(1);
        let twice = left.shift_left(1);
        let half = twice.compare(&divisor);
        let up = match rounding {
            Rounding::Floor => false,
            Rounding::Ceil => true,
            Rounding::Trunc => self.is_negative(),
            Rounding::Nearest => half == Ordering::Greater || (half == Ordering::Equal && !self.is_negative()),
            Rounding::NearestEven => half == Ordering::Greater || (half == Ordering::Equal && floor.is_odd()),
        };
        if up { floor.add(&one) } else { floor }
    }

    /// The nearest `BinRat`, a tie to even; infinite when it's past a `BinRat`'s range.
    #[must_use]
    pub fn to_bin_rat(&self) -> f64 {
        if self.is_zero() {
            return 0.0;
        }
        let magnitude = self.coefficient.abs();
        let value = if self.exponent >= 0 {
            // Past this, it's far beyond a `BinRat` anyway.
            if self.exponent > 400 {
                return if self.is_negative() { f64::NEG_INFINITY } else { f64::INFINITY };
            }
            round_dyadic(&magnitude.multiply(&ten_to(self.exponent as u64)), 0)
        } else {
            if self.exponent < -400 - self.digits() as i64 {
                return if self.is_negative() { -0.0 } else { 0.0 };
            }
            let divisor = ten_to(self.exponent.unsigned_abs());
            let shift = (divisor.bits() + 70).saturating_sub(magnitude.bits());
            let Some((quotient, remainder)) = magnitude.shift_left(shift).divide_truncating(&divisor) else {
                return f64::NAN;
            };
            // One more bit, set when anything was left over, so the rounding sees past the kept bits.
            let sticky = quotient.shift_left(1).add(&Big::from_u64(u64::from(!remainder.is_zero())));
            round_dyadic(&sticky, -(shift as i64) - 1)
        };
        if self.is_negative() { -value } else { value }
    }

    /// As shown: its digits, with as many after the point as its exponent says, and no `~` (D124, D125).
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        self.write_text_to(&mut text);
        text
    }

    /// As it's shown, written onto the end of `out`.
    pub fn write_text_to(&self, out: &mut String) {
        show_into(self.is_negative(), &self.coefficient.abs().to_decimal(), self.exponent, out);
    }

    /// Shown to `places` digits after its point: rounded to the nearest, a tie away from zero, with no minus on
    /// zero (D94, D125).
    #[must_use]
    pub fn with_places(&self, places: u8) -> String {
        let target = -i64::from(places);
        let magnitude = self.coefficient.abs();
        let digits = if self.exponent >= target {
            magnitude.multiply(&ten_to((self.exponent - target) as u64))
        } else {
            let divisor = ten_to((target - self.exponent) as u64);
            let Some((quotient, remainder)) = magnitude.divide_truncating(&divisor) else { return String::new() };
            if remainder.shift_left(1).compare(&divisor) == Ordering::Less {
                quotient
            } else {
                quotient.add(&Big::from_u64(1))
            }
        };
        show(self.is_negative() && !digits.is_zero(), &digits.to_decimal(), target)
    }
}

/// A decimal written out in full: `digits × 10^exponent`, with no `e`.
fn show(negative: bool, digits: &str, exponent: i64) -> String {
    let mut text = String::with_capacity(digits.len() + 3);
    show_into(negative, digits, exponent, &mut text);
    text
}

/// `show`, written onto the end of `text`.
fn show_into(negative: bool, digits: &str, exponent: i64, text: &mut String) {
    let zero = digits.bytes().all(|byte| byte == b'0');
    if negative && !zero {
        text.push('-');
    }
    if exponent >= 0 {
        text.push_str(digits);
        if !zero {
            text.extend(std::iter::repeat_n('0', exponent as usize));
        }
        return;
    }
    let places = exponent.unsigned_abs() as usize;
    if digits.len() <= places {
        text.push_str("0.");
        text.extend(std::iter::repeat_n('0', places - digits.len()));
        text.push_str(digits);
    } else {
        let (whole, fraction) = digits.split_at(digits.len() - places);
        text.push_str(whole);
        text.push('.');
        text.push_str(fraction);
    }
}

/// IEEE 754's decimal128 (D116): `coefficient × 10^exponent`, with at most 34 digits. Its operations round to those,
/// wherever the point is; [`Decimal`]'s never round in front of it (D254).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SmallDecimal {
    pub negative: bool,
    pub coefficient: u128,
    pub exponent: i32,
}

impl SmallDecimal {
    #[must_use]
    pub fn from_int(value: i64) -> SmallDecimal {
        SmallDecimal { negative: value < 0, coefficient: u128::from(value.unsigned_abs()), exponent: 0 }
    }

    /// Its exact value.
    #[must_use]
    pub fn exact(&self) -> Exact {
        let magnitude = Big::from_u128(self.coefficient);
        Exact::new(if self.negative { magnitude.negated() } else { magnitude }, i64::from(self.exponent))
    }

    /// An exact decimal rounded to a `SmallDecimal`, to the nearest, a tie to even.
    ///
    /// # Errors
    ///
    /// `TooBig` past a `SmallDecimal`'s largest.
    pub fn rounded(value: &Exact) -> Result<SmallDecimal, NumberError> {
        round(value.is_negative(), value.coefficient.abs(), value.exponent, false)
    }

    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.coefficient == 0
    }

    #[must_use]
    pub fn negated(&self) -> SmallDecimal {
        SmallDecimal { negative: !self.negative && !self.is_zero(), ..*self }
    }

    #[must_use]
    pub fn abs(&self) -> SmallDecimal {
        SmallDecimal { negative: false, ..*self }
    }

    /// trace: D254. Whether it has more digits in front of its point than it keeps, so what it stands for was rounded there, or
    /// would be next.
    #[must_use]
    #[inline]
    pub fn is_past_point(&self) -> bool {
        self.exponent > 0
            && self.coefficient != 0
            && digits_of(self.coefficient) + self.exponent.unsigned_abs() > DIGITS as u32
    }

    fn signed(&self) -> i128 {
        // A coefficient is below 10^34, far inside an `i128`.
        let magnitude = self.coefficient as i128;
        if self.negative { -magnitude } else { magnitude }
    }

    /// `+`, exactly and rounded once (D116).
    ///
    /// # Errors
    ///
    /// `TooBig`.
    pub fn add(&self, other: &SmallDecimal) -> Result<SmallDecimal, NumberError> {
        let (low, high) = if self.exponent <= other.exponent { (self, other) } else { (other, self) };
        let gap = (high.exponent - low.exponent) as usize;
        // The everyday case: both fit an `i128` at the smaller exponent.
        if let Some(&scale) = POWERS_OF_TEN.get(gap)
            && let Some(high_scaled) = high.signed().checked_mul(scale as i128)
            && let Some(sum) = high_scaled.checked_add(low.signed())
            && sum.unsigned_abs() < POWERS_OF_TEN[DIGITS as usize]
        {
            return Ok(SmallDecimal { negative: sum < 0, coefficient: sum.unsigned_abs(), exponent: low.exponent });
        }
        // Past an `i128`, the exact sum still fits 256 bits while the exponents are near.
        if gap <= 38
            && let Some(high_scaled) = Wide::from_u128(high.coefficient).times_ten_to(gap as u32)
        {
            let low_wide = Wide::from_u128(low.coefficient);
            let (negative, magnitude) = if high.negative == low.negative {
                (high.negative, high_scaled.plus(low_wide))
            } else if high_scaled.compare(low_wide) == Ordering::Less {
                (low.negative, Some(low_wide.minus(high_scaled)))
            } else {
                (high.negative, Some(high_scaled.minus(low_wide)))
            };
            if let Some(magnitude) = magnitude
                && let Some(rounded) = round_wide(negative, magnitude, i64::from(low.exponent))
            {
                return Ok(rounded);
            }
        }
        SmallDecimal::rounded(&self.exact().add(&other.exact()))
    }

    /// `-`.
    ///
    /// # Errors
    ///
    /// `TooBig`.
    pub fn subtract(&self, other: &SmallDecimal) -> Result<SmallDecimal, NumberError> {
        self.add(&other.negated())
    }

    /// `*`.
    ///
    /// # Errors
    ///
    /// `TooBig`.
    pub fn multiply(&self, other: &SmallDecimal) -> Result<SmallDecimal, NumberError> {
        let exponent = i64::from(self.exponent) + i64::from(other.exponent);
        let negative = self.negative != other.negative;
        if let Some(product) = self.coefficient.checked_mul(other.coefficient)
            && product < POWERS_OF_TEN[DIGITS as usize]
            && (EXPONENT_MIN..=EXPONENT_MAX).contains(&exponent)
        {
            return Ok(SmallDecimal {
                negative: negative && product != 0,
                coefficient: product,
                exponent: exponent as i32,
            });
        }
        if let Some(rounded) = round_wide(negative, Wide::product(self.coefficient, other.coefficient), exponent) {
            return Ok(rounded);
        }
        round(negative, Big::from_u128(self.coefficient).multiply(&Big::from_u128(other.coefficient)), exponent, false)
    }

    /// `/`, to the nearest 34 digits, or exactly with the exponent IEEE 754 prefers when the quotient has an end.
    ///
    /// # Errors
    ///
    /// `ByZero` or `TooBig`.
    pub fn divide(&self, other: &SmallDecimal) -> Result<SmallDecimal, NumberError> {
        if other.is_zero() {
            return Err(NumberError::ByZero);
        }
        if !self.is_zero()
            && let Some(quick) = divide_in_wide(self, other)
        {
            return Ok(quick);
        }
        divide(&self.exact(), &other.exact()).small()
    }

    /// trace: D254. Whether a product might be 10^34 or more, told from the sizes alone.
    #[must_use]
    #[inline]
    pub fn product_may_grow(&self, other: &SmallDecimal) -> bool {
        // A number is below 2^bits, and 10^34 is past 2^112. Each place behind the point takes at least 3 bits off.
        let bits = |value: u128| 128 - value.leading_zeros() as i32;
        bits(self.coefficient) + bits(other.coefficient) + 3 * (self.exponent + other.exponent).min(0) > 112
    }

    /// trace: D254, Building rule 5. The product's magnitude, when it grows: 10^34 or more, rounded to a whole number. Nothing
    /// when it doesn't, or when this can't tell.
    #[must_use]
    pub fn multiply_growing(&self, other: &SmallDecimal) -> Option<Wide> {
        let behind = (self.exponent + other.exponent).checked_neg().filter(|behind| (0..=19).contains(behind))?;
        let product = Wide::product(self.coefficient, other.coefficient).rounded_off(behind.unsigned_abs());
        product.is_past_small().then_some(product)
    }

    /// trace: D127, Building rule 5. A power of 1 or more, correctly rounded, when it doesn't grow and a quick way has it.
    #[must_use]
    pub fn power_quickly(&self, times: u64) -> Option<SmallDecimal> {
        // Zero's powers are a plain zero, whatever places it has.
        if self.is_zero() {
            return None;
        }
        let negative = self.negative && times % 2 == 1;
        power_in_wide(self.coefficient, i64::from(self.exponent), times, negative)
            .filter(|power| !power.is_past_point())
    }

    /// trace: D254, Building rule 5. A power's magnitude, when it surely grows and is short enough: rounded to a whole number.
    #[must_use]
    pub fn power_growing(&self, times: u64) -> Option<Limbs> {
        // 10^(front - 1) or more, so its power is past 10^34 when that many times as many digits are.
        let front = i64::from(digits_of(self.coefficient)) + i64::from(self.exponent);
        if self.exponent > 0 || times > 64 || (front - 1).max(0) * (times as i64) < DIGITS as i64 {
            return None;
        }
        let raised = Limbs::from_u128(self.coefficient).power(times)?;
        Some(raised.rounded_off(self.exponent.unsigned_abs() * times as u32))
    }

    /// How many digits a power of it has in front of its point, at most (D14).
    #[must_use]
    pub fn power_digits(&self, power: i64) -> u64 {
        // log2(10) times 2^32, rounded down, since most exponents are below zero.
        const TEN: i128 = 14_267_572_527;
        if self.is_zero() {
            return 0;
        }
        let log = i128::from(log2_above(self.coefficient))
            + i128::from(self.exponent) * TEN
            + i128::from(self.exponent.max(0));
        // Of a negative power, by how far below 1 it is: the logarithm rounded the other way.
        let each = if power >= 0 { log } else { 6 - log };
        // A digit is a little over 3.32 bits, so 0.30103 digits a bit, with each rounded up, is never too few.
        let bits = ((each.max(0) * i128::from(power.unsigned_abs())) >> 32) + 1;
        let digits = bits * 30_103 / 100_000 + 1;
        u64::try_from(digits).unwrap_or(u64::MAX)
    }

    /// Compares amounts (D125).
    #[must_use]
    pub fn compare(&self, other: &SmallDecimal) -> Ordering {
        if self.exponent == other.exponent {
            return self.signed().cmp(&other.signed());
        }
        self.exact().compare(&other.exact())
    }

    /// The nearest `BinRat`.
    #[must_use]
    pub fn to_bin_rat(&self) -> f64 {
        self.exact().to_bin_rat()
    }

    /// As shown: exactly its digits, with the places it keeps, and no `~` (D124, D125).
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        self.write_text_to(&mut text);
        text
    }

    /// As it's shown, written onto the end of `out`.
    pub fn write_text_to(&self, out: &mut String) {
        // The digits written into a buffer of its own, with no text made for them: the coefficient split once into
        // two halves below 10^19, each written with 64-bit steps.
        let mut digits = [b'0'; 40];
        let mut start = digits.len();
        let ten_to_19 = 10_000_000_000_000_000_000u128;
        let (mut high, mut low) = ((self.coefficient / ten_to_19) as u64, (self.coefficient % ten_to_19) as u64);
        for _ in 0..19 {
            start -= 1;
            digits[start] = b'0' + (low % 10) as u8;
            low /= 10;
            if low == 0 && high == 0 {
                break;
            }
        }
        while high > 0 {
            start -= 1;
            digits[start] = b'0' + (high % 10) as u8;
            high /= 10;
        }
        let digits = std::str::from_utf8(&digits[start..]).unwrap_or("0");
        show_into(self.negative, digits, i64::from(self.exponent), out);
    }
}

/// `divide`, for two `SmallDecimal`s neither of them zero, in 256-bit numbers, asking for no memory: the same quotient,
/// worked out to the same digits and rounded the same way, or nothing for `divide` to take over when it leaves the
/// range this works in.
fn divide_in_wide(numerator: &SmallDecimal, denominator: &SmallDecimal) -> Option<SmallDecimal> {
    let digits_of = |value: u128| u64::from(digits_of(value));
    let negative = numerator.negative != denominator.negative;
    let preferred = i64::from(numerator.exponent) - i64::from(denominator.exponent);
    // Enough digits that the quotient has at least 35, one past those kept, as `divide` takes.
    let shift = (DIGITS + 1 + digits_of(denominator.coefficient)).saturating_sub(digits_of(numerator.coefficient));
    let scaled = Wide::from_u128(numerator.coefficient).times_ten_to(shift as u32)?;
    let (quotient, remainder) = scaled.divide_wide(denominator.coefficient);
    let mut exponent = preferred - shift as i64;
    if remainder == 0 {
        // Exact: trailing zeros trimmed towards the preferred exponent, as `Exact::trimmed` does.
        let mut quotient = quotient.to_u128()?;
        while exponent < preferred && quotient % 10 == 0 {
            quotient /= 10;
            exponent += 1;
        }
        return round_wide(negative, Wide::from_u128(quotient), exponent);
    }
    round_wide_sticky(negative, quotient, exponent, true)
}

/// `numerator / denominator`, worked out far enough to round: at least 35 digits, one past those a small one keeps, and
/// at least one behind the point, so a grown one rounds to its units.
fn divide(numerator: &Exact, denominator: &Exact) -> Settling {
    let negative = numerator.is_negative() != denominator.is_negative();
    let preferred = numerator.exponent - denominator.exponent;
    if numerator.is_zero() {
        return Settling { negative: false, magnitude: Big::zero(), exponent: preferred, sticky: false };
    }
    let (top, bottom) = (numerator.coefficient.abs(), denominator.coefficient.abs());
    let shift = (DIGITS + 1 + digit_count(&bottom))
        .saturating_sub(digit_count(&top))
        .max(u64::try_from(preferred + 1).unwrap_or(0));
    // The divisor isn't zero: what asks for this has made sure.
    let (quotient, remainder) = top.multiply(&ten_to(shift)).divide_truncating(&bottom).unwrap_or_default();
    let exponent = preferred - shift as i64;
    if remainder.is_zero() {
        let exact = Exact::new(quotient, exponent).trimmed(preferred);
        return Settling { negative, magnitude: exact.coefficient, exponent: exact.exponent, sticky: false };
    }
    Settling { negative, magnitude: quotient, exponent, sticky: true }
}

/// A positive power worked out in 256-bit numbers, asking for no memory: kept to 38 digits after each multiplication,
/// cut down for one bound and up for the other, so the exact power lies between them. When both round to the same
/// `SmallDecimal`, that's the correctly rounded power, as the exact one would give (D50); nothing otherwise, or when a
/// number leaves the range this works in, for the exact way to take over.
fn power_in_wide(coefficient: u128, exponent: i64, times: u64, negative: bool) -> Option<SmallDecimal> {
    const KEPT: u32 = 38;
    let cut = |value: Wide, exponent: i64, up: bool| -> Option<(u128, i64)> {
        let dropped = value.digits().saturating_sub(KEPT);
        let (quotient, remainder) = value.divide_ten_to(dropped);
        let quotient = quotient.to_u128()?;
        let quotient = if up && remainder != 0 { quotient.checked_add(1)? } else { quotient };
        Some((quotient, exponent.checked_add(i64::from(dropped))?))
    };
    let times_of = |(left, left_exponent): (u128, i64), (right, right_exponent): (u128, i64), up: bool| {
        cut(Wide::product(left, right), left_exponent.checked_add(right_exponent)?, up)
    };
    let (mut low, mut high) = ((1u128, 0i64), (1u128, 0i64));
    let (mut base_low, mut base_high) = ((coefficient, exponent), (coefficient, exponent));
    let mut left = times;
    while left > 0 {
        if left & 1 == 1 {
            low = times_of(low, base_low, false)?;
            high = times_of(high, base_high, true)?;
        }
        left >>= 1;
        if left > 0 {
            base_low = times_of(base_low, base_low, false)?;
            base_high = times_of(base_high, base_high, true)?;
        }
    }
    let first = round_wide(negative, Wide::from_u128(low.0), low.1)?;
    let second = round_wide(negative, Wide::from_u128(high.0), high.1)?;
    (first == second).then_some(first)
}

/// A magnitude cut to `precision` digits, down or up: `(coefficient, exponent)`.
fn cut(value: Big, exponent: i64, precision: u64, up: bool) -> (Big, i64) {
    let digits = digit_count(&value);
    if digits <= precision {
        return (value, exponent);
    }
    let dropped = digits - precision;
    let Some((quotient, remainder)) = value.divide_truncating(&ten_to(dropped)) else { return (value, exponent) };
    let quotient = if up && !remainder.is_zero() { quotient.add(&Big::from_u64(1)) } else { quotient };
    (quotient, exponent.saturating_add(dropped as i64))
}

/// A magnitude's power, between two bounds kept to `precision` digits.
fn power_bounds(base: Big, exponent: i64, times: u64, precision: u64) -> (Exact, Exact) {
    let (mut low, mut high) = ((Big::from_u64(1), 0i64), (Big::from_u64(1), 0i64));
    let (mut base_low, mut base_high) = ((base.clone(), exponent), (base, exponent));
    let mut left = times;
    while left > 0 {
        if left & 1 == 1 {
            // An exponent past 64 bits stands for nothing left, or for more than any memory, however far past it is.
            low = cut(low.0.multiply(&base_low.0), low.1.saturating_add(base_low.1), precision, false);
            high = cut(high.0.multiply(&base_high.0), high.1.saturating_add(base_high.1), precision, true);
        }
        left >>= 1;
        if left > 0 {
            base_low = cut(base_low.0.multiply(&base_low.0), base_low.1.saturating_mul(2), precision, false);
            base_high = cut(base_high.0.multiply(&base_high.0), base_high.1.saturating_mul(2), precision, true);
        }
    }
    (Exact::new(low.0, low.1), Exact::new(high.0, high.1))
}

/// One over a positive magnitude, to `precision` digits, rounded down or up.
fn reciprocal(value: &Exact, precision: u64, up: bool) -> Exact {
    let shift = precision + digit_count(&value.coefficient);
    let Some((quotient, remainder)) = ten_to(shift).divide_truncating(&value.coefficient) else {
        return Exact::default();
    };
    let quotient = if up && !remainder.is_zero() { quotient.add(&Big::from_u64(1)) } else { quotient };
    Exact::new(quotient, (-(shift as i64)).saturating_sub(value.exponent))
}

/// An exact number (D116, D254): as a [`SmallDecimal`] while 34 digits hold what's in front of its point, and past that a
/// whole number of any size, with nothing kept behind the point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decimal {
    Small(SmallDecimal),
    /// 10^34 or more, above or below zero.
    Grown(Big),
}

impl Default for Decimal {
    fn default() -> Self {
        Decimal::Small(SmallDecimal::default())
    }
}

/// The base-2 logarithm of a number above 0, times 2^32, rounded up by at most 3: worked out in whole numbers, so it's the
/// same on every machine (D50).
fn log2_above(value: u128) -> i64 {
    let whole = value.max(1).ilog2();
    // The number between 1 and 2, times 2^63, whose square's top bit gives each bit behind the point in turn.
    let mut mantissa = ((value.max(1) << (127 - whole)) >> 64) as u64;
    let mut behind = 0i64;
    for _ in 0..32 {
        let square = u128::from(mantissa) * u128::from(mantissa);
        behind <<= 1;
        if square >> 127 == 1 {
            behind |= 1;
            mantissa = (square >> 64) as u64;
        } else {
            mantissa = (square >> 63) as u64;
        }
    }
    (i64::from(whole) << 32) + behind + 3
}

/// trace: D254, Building rule 5. What a grown number is multiplied by and divided by to give it times `small`, or over it, when
/// both fit 64 bits and the answer is 10^34 or more for sure, so that it stays grown.
#[must_use]
pub fn grown_scale(grown: &Big, small: &SmallDecimal, divide: bool) -> Option<(u64, u64)> {
    let zeros = *POWERS_OF_TEN.get(small.exponent.unsigned_abs() as usize)?;
    let (by, over) =
        if small.exponent < 0 { (small.coefficient, zeros) } else { (small.coefficient.checked_mul(zeros)?, 1) };
    let (by, over) = if divide { (over, by) } else { (by, over) };
    let (by, over) = (u64::try_from(by).ok()?, u64::try_from(over).ok()?);
    // Each is a power of two at least, or at most: 2^113 is past 10^34.
    let least = grown.bits() + u64::from(by.checked_ilog2()?);
    (least >= 113 + 2 + u64::from(over.checked_ilog2()?)).then_some((by, over))
}

/// An answer worked out far enough to round: `magnitude × 10^exponent`, or a little more when `sticky`, in which case it has
/// more than 34 digits, and at least one behind the point.
struct Settling {
    negative: bool,
    magnitude: Big,
    exponent: i64,
    sticky: bool,
}

impl Settling {
    fn of(value: Exact) -> Settling {
        let negative = value.is_negative();
        let magnitude = if negative { value.coefficient.negated() } else { value.coefficient };
        Settling { negative, magnitude, exponent: value.exponent, sticky: false }
    }

    /// Whether it's 10^34 or more, told from its size alone: true only when it's sure.
    fn is_surely_past(&self) -> bool {
        // 2^113 is past 10^34, and 10 is below 2^3.322.
        let bits = i64::try_from(self.magnitude.bits()).unwrap_or(i64::MAX / 4000);
        let behind = self.exponent.min(0).unsigned_abs();
        (bits - 1).saturating_mul(1000) >= 113_000 + i64::try_from(behind.saturating_mul(3322)).unwrap_or(i64::MAX / 2)
    }

    /// Rounded to a `SmallDecimal`'s 34 digits, wherever its point is.
    fn small(self) -> Result<SmallDecimal, NumberError> {
        round(self.negative, self.magnitude, self.exponent, self.sticky)
    }

    /// trace: D254. Rounded once, to the nearest, a tie to even: to 34 digits, or, when more than that are in front of the
    /// point, to a whole number.
    fn settle(self) -> Decimal {
        if !self.is_surely_past()
            && let Ok(small) = round(self.negative, self.magnitude.clone(), self.exponent, self.sticky)
            && !small.is_past_point()
        {
            return Decimal::Small(small);
        }
        let whole = if self.exponent >= 0 {
            if self.exponent == 0 { self.magnitude } else { self.magnitude.multiply(&ten_to(self.exponent as u64)) }
        } else {
            let divisor = ten_to(self.exponent.unsigned_abs());
            let (quotient, remainder) = self.magnitude.divide_truncating(&divisor).unwrap_or_default();
            let up = match remainder.shift_left(1).compare(&divisor) {
                Ordering::Greater => true,
                Ordering::Less => false,
                Ordering::Equal => self.sticky || quotient.is_odd(),
            };
            if up { quotient.add(&Big::from_u64(1)) } else { quotient }
        };
        Decimal::Grown(if self.negative { whole.negated() } else { whole })
    }
}

impl From<Exact> for Decimal {
    /// Rounded as every answer is (D254).
    fn from(value: Exact) -> Self {
        Settling::of(value).settle()
    }
}

impl From<SmallDecimal> for Decimal {
    fn from(value: SmallDecimal) -> Self {
        if value.is_past_point() { Decimal::from(value.exact()) } else { Decimal::Small(value) }
    }
}

impl Decimal {
    #[must_use]
    pub fn from_int(value: i64) -> Decimal {
        Decimal::Small(SmallDecimal::from_int(value))
    }

    /// A whole number of any size, exactly (D115, D254).
    #[must_use]
    pub fn from_big(value: &Big) -> Decimal {
        match value.to_i64() {
            Some(small) => Decimal::from_int(small),
            None => Decimal::from(Exact::from_big(value.clone())),
        }
    }

    /// Reads a number from text, as `as Decimal` does (D126).
    #[must_use]
    pub fn from_text(text: &str) -> Option<Decimal> {
        Exact::from_text(text).map(Decimal::from)
    }

    /// Its exact value.
    #[must_use]
    pub fn exact(&self) -> Exact {
        match self {
            Decimal::Small(small) => small.exact(),
            Decimal::Grown(whole) => Exact::from_big(whole.clone()),
        }
    }

    #[must_use]
    pub fn is_zero(&self) -> bool {
        matches!(self, Decimal::Small(small) if small.is_zero())
    }

    #[must_use]
    pub fn is_negative(&self) -> bool {
        match self {
            Decimal::Small(small) => small.negative,
            Decimal::Grown(whole) => whole.is_negative(),
        }
    }

    #[must_use]
    pub fn negated(&self) -> Decimal {
        match self {
            Decimal::Small(small) => Decimal::Small(small.negated()),
            Decimal::Grown(whole) => Decimal::Grown(whole.negated()),
        }
    }

    #[must_use]
    pub fn abs(&self) -> Decimal {
        match self {
            Decimal::Small(small) => Decimal::Small(small.abs()),
            Decimal::Grown(whole) => Decimal::Grown(whole.abs()),
        }
    }

    /// An operation two small ones have a quick way for, and `exactly` for the rest, and for an answer that grows.
    fn work_out(
        &self,
        other: &Decimal,
        quickly: impl FnOnce(&SmallDecimal, &SmallDecimal) -> Result<SmallDecimal, NumberError>,
        exactly: impl FnOnce(&Exact, &Exact) -> Exact,
    ) -> Decimal {
        if let (Decimal::Small(left), Decimal::Small(right)) = (self, other)
            && let Ok(small) = quickly(left, right)
            && !small.is_past_point()
        {
            return Decimal::Small(small);
        }
        Decimal::from(exactly(&self.exact(), &other.exact()))
    }

    #[must_use]
    pub fn add(&self, other: &Decimal) -> Decimal {
        self.work_out(other, SmallDecimal::add, Exact::add)
    }

    #[must_use]
    pub fn subtract(&self, other: &Decimal) -> Decimal {
        self.work_out(other, SmallDecimal::subtract, Exact::subtract)
    }

    #[must_use]
    pub fn multiply(&self, other: &Decimal) -> Decimal {
        self.work_out(other, SmallDecimal::multiply, Exact::multiply)
    }

    /// `/`, to the nearest, or exactly with the exponent IEEE 754 prefers when the quotient has an end.
    ///
    /// # Errors
    ///
    /// `ByZero`.
    pub fn divide(&self, other: &Decimal) -> Result<Decimal, NumberError> {
        if other.is_zero() {
            return Err(NumberError::ByZero);
        }
        if let (Decimal::Small(left), Decimal::Small(right)) = (self, other)
            && let Ok(small) = left.divide(right)
            && !small.is_past_point()
        {
            return Ok(Decimal::Small(small));
        }
        Ok(divide(&self.exact(), &other.exact()).settle())
    }

    /// `div` and `rem` (D127): the whole number of times `other` goes into this, and what's left over.
    ///
    /// # Errors
    ///
    /// `ByZero`.
    pub fn divide_int(&self, other: &Decimal, floor: bool) -> Result<(Decimal, Decimal), NumberError> {
        let (quotient, remainder) = self.exact().divide_int(&other.exact(), floor)?;
        Ok((Decimal::from_big(&quotient), Decimal::from(remainder)))
    }

    /// Compares amounts (D125).
    #[must_use]
    pub fn compare(&self, other: &Decimal) -> Ordering {
        match (self, other) {
            (Decimal::Small(left), Decimal::Small(right)) => left.compare(right),
            (Decimal::Grown(left), Decimal::Grown(right)) => left.compare(right),
            // A grown one is further from zero than any small one.
            (Decimal::Grown(left), _) => {
                if left.is_negative() {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            }
            (_, Decimal::Grown(right)) => {
                if right.is_negative() {
                    Ordering::Greater
                } else {
                    Ordering::Less
                }
            }
        }
    }

    /// `sqrt`, correctly rounded, exactly with the exponent IEEE 754 prefers when the root has an end (D127).
    ///
    /// # Errors
    ///
    /// `Negative`.
    pub fn square_root(&self) -> Result<Decimal, NumberError> {
        if self.is_negative() && !self.is_zero() {
            return Err(NumberError::Negative);
        }
        let Exact { mut coefficient, exponent } = self.exact();
        let ideal = exponent.div_euclid(2);
        if coefficient.is_zero() {
            return Ok(Decimal::Small(SmallDecimal { negative: false, coefficient: 0, exponent: ideal as i32 }));
        }
        let mut even = exponent;
        if even.rem_euclid(2) == 1 {
            coefficient = coefficient.multiply(&Big::from_u64(10));
            even -= 1;
        }
        // Enough digits that the root has at least 35, one past those kept, and one behind its point.
        let extra =
            70u64.saturating_sub(digit_count(&coefficient)).div_ceil(2).max(u64::try_from(even / 2 + 1).unwrap_or(0));
        let scaled = coefficient.multiply(&ten_to(2 * extra));
        let root = scaled.square_root_floor();
        let root_exponent = even / 2 - extra as i64;
        Ok(if root.multiply(&root) == scaled {
            Decimal::from(Exact::new(root, root_exponent).trimmed(ideal))
        } else {
            Settling { negative: false, magnitude: root, exponent: root_exponent, sticky: true }.settle()
        })
    }

    /// How many digits a power of it has in front of its point, at most: what working one out goes by (D14).
    #[must_use]
    pub fn power_digits(&self, power: i64) -> u64 {
        match self {
            Decimal::Small(small) => small.power_digits(power),
            Decimal::Grown(whole) if power > 0 => digit_count(whole).saturating_mul(power.unsigned_abs()),
            Decimal::Grown(_) => 0,
        }
    }

    /// Raised to a whole power, correctly rounded (D127).
    ///
    /// # Errors
    ///
    /// `ByZero` for zero to a negative power.
    pub fn power(&self, power: i64) -> Result<Decimal, NumberError> {
        if power == 0 {
            return Ok(Decimal::from_int(1));
        }
        let times = power.unsigned_abs();
        if self.is_zero() {
            // As IEEE 754's `pow` gives it: a plain zero.
            return if power < 0 { Err(NumberError::ByZero) } else { Ok(Decimal::default()) };
        }
        let negative = self.is_negative() && times % 2 == 1;
        if let Decimal::Small(small) = self
            && power > 0
            && let Some(quick) = power_in_wide(small.coefficient, i64::from(small.exponent), times, negative)
            && !quick.is_past_point()
        {
            return Ok(Decimal::Small(quick));
        }
        let Exact { coefficient, exponent } = self.exact();
        let magnitude = coefficient.abs();
        let settled = |value: Exact| {
            Settling { negative, magnitude: value.coefficient, exponent: value.exponent, sticky: false }.settle()
        };
        let size = digit_count(&magnitude).saturating_mul(times);
        // A whole number's power is whole, so it's worked out in full.
        if size <= EXACT_POWER_DIGITS || (exponent >= 0 && power > 0) {
            let raised = Exact::new(magnitude.power(times), exponent.saturating_mul(times as i64));
            return Ok(if power > 0 {
                settled(raised)
            } else {
                Settling { negative, ..divide(&Exact::from_int(1), &raised) }.settle()
            });
        }
        // Too many digits to work out exactly: narrowed down between two bounds, closer each time, until both
        // round to the same `Decimal`, which is then the rounding of the value between them.
        let mut precision = self.power_digits(power).saturating_add(60);
        loop {
            let (low, high) = power_bounds(magnitude.clone(), exponent, times, precision);
            let (low, high) = if power > 0 {
                (low, high)
            } else {
                (reciprocal(&high, precision, false), reciprocal(&low, precision, true))
            };
            let first = settled(low);
            // Past the exact size the bounds are the value itself; the second half of this isn't reached.
            if first == settled(high) || precision > size.saturating_add(100) {
                return Ok(first);
            }
            precision *= 2;
        }
    }

    /// `lerp(a, to: b, by: t)`, a + t × (b − a), worked out exactly and rounded once (D127, D114).
    #[must_use]
    pub fn lerp(&self, to: &Decimal, by: &Decimal) -> Decimal {
        let (a, b, t) = (self.exact(), to.exact(), by.exact());
        Decimal::from(a.add(&t.multiply(&b.subtract(&a))))
    }

    /// The `Decimal` a `BinRat` shows: `as.shown Decimal` (D126).
    #[must_use]
    pub fn from_bin_rat_shown(value: f64) -> Decimal {
        let shown = crate::number::bin_rat_to_text(value);
        let (negative, digits) = match shown.trim_start_matches('~').strip_prefix('-') {
            Some(rest) => (true, rest.to_owned()),
            None => (false, shown.trim_start_matches('~').to_owned()),
        };
        let read = Exact::read(&digits).unwrap_or_default();
        Decimal::from(if negative { read.negated() } else { read })
    }

    /// The `Decimal` nearest a `BinRat`'s exact value: `as.nearest Decimal` (D126).
    #[must_use]
    pub fn from_bin_rat_nearest(value: f64) -> Decimal {
        Decimal::from(Exact::from_bin_rat(value))
    }

    /// The nearest `BinRat`, infinite past its range.
    #[must_use]
    pub fn to_bin_rat(&self) -> f64 {
        self.exact().to_bin_rat()
    }

    /// As shown: exactly its digits, with the places it keeps, and no `~` (D124, D125).
    #[must_use]
    pub fn to_text(&self) -> String {
        match self {
            Decimal::Small(small) => small.to_text(),
            Decimal::Grown(whole) => whole.to_decimal(),
        }
    }
}

/// A number too big for a slot: an `Int` past 64 bits, or an exact number, small or grown (D116, D243, D254). Each is made
/// once and never changed: an operation makes a new one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Number {
    Huge(Big),
    Decimal(SmallDecimal),
    Grown(Big),
}

impl From<Decimal> for Number {
    fn from(value: Decimal) -> Self {
        match value {
            Decimal::Small(small) => Number::Decimal(small),
            Decimal::Grown(whole) => Number::Grown(whole),
        }
    }
}

impl Number {
    /// Its exact value.
    #[must_use]
    pub fn exact(&self) -> Exact {
        self.as_ref().exact()
    }

    /// What it costs of the memory cap beyond the value itself.
    #[must_use]
    pub fn size(&self) -> usize {
        self.as_ref().size()
    }

    /// The number, to read.
    #[must_use]
    pub fn as_ref(&self) -> NumberRef<'_> {
        match self {
            Number::Huge(value) => NumberRef::Huge(value),
            Number::Decimal(value) => NumberRef::Decimal(*value),
            Number::Grown(value) => NumberRef::Grown(value),
        }
    }
}

/// A number as the heap holds it, to read: one of any size where it lies, a small `Decimal` copied out, since it's small
/// enough to live in the heap's own entry.
#[derive(Clone, Copy, Debug)]
pub enum NumberRef<'a> {
    Huge(&'a Big),
    Decimal(SmallDecimal),
    Grown(&'a Big),
}

impl NumberRef<'_> {
    /// What it costs of the memory cap beyond the value itself.
    #[must_use]
    pub fn size(self) -> usize {
        match self {
            NumberRef::Huge(value) | NumberRef::Grown(value) => value.size(),
            NumberRef::Decimal(_) => 16,
        }
    }

    /// Its exact value.
    #[must_use]
    pub fn exact(self) -> Exact {
        match self {
            NumberRef::Huge(value) | NumberRef::Grown(value) => Exact::from_big(value.clone()),
            NumberRef::Decimal(value) => value.exact(),
        }
    }

    /// The exact number it is, unless it's a whole one's.
    #[must_use]
    pub fn decimal(self) -> Option<Decimal> {
        match self {
            NumberRef::Huge(_) => None,
            NumberRef::Decimal(value) => Some(Decimal::Small(value)),
            NumberRef::Grown(value) => Some(Decimal::Grown(value.clone())),
        }
    }

    /// The number itself, owned.
    #[must_use]
    pub fn to_number(self) -> Number {
        match self {
            NumberRef::Huge(value) => Number::Huge(value.clone()),
            NumberRef::Decimal(value) => Number::Decimal(value),
            NumberRef::Grown(value) => Number::Grown(value.clone()),
        }
    }
}

/// A `SmallDecimal` in two 64-bit halves, so the heap can hold it in an entry of its own size, with nothing allocated.
#[derive(Clone, Copy, Debug)]
pub struct PackedDecimal {
    high: u64,
    low: u64,
    exponent: i32,
    negative: bool,
}

impl From<SmallDecimal> for PackedDecimal {
    fn from(value: SmallDecimal) -> Self {
        PackedDecimal {
            high: (value.coefficient >> 64) as u64,
            low: value.coefficient as u64,
            exponent: value.exponent,
            negative: value.negative,
        }
    }
}

impl From<PackedDecimal> for SmallDecimal {
    fn from(value: PackedDecimal) -> Self {
        SmallDecimal {
            negative: value.negative,
            coefficient: (u128::from(value.high) << 64) | u128::from(value.low),
            exponent: value.exponent,
        }
    }
}

/// `round` for a magnitude of up to 256 bits, with nothing allocated: nothing when the answer would be near the ends
/// of a `SmallDecimal`'s exponents, where `round` takes over.
fn round_wide(negative: bool, magnitude: Wide, exponent: i64) -> Option<SmallDecimal> {
    round_wide_sticky(negative, magnitude, exponent, false)
}

/// `round_wide`, where `sticky` says the value is a little more than `magnitude × 10^exponent`, which then has more
/// than 34 digits, as `round` takes it.
fn round_wide_sticky(negative: bool, magnitude: Wide, exponent: i64, sticky: bool) -> Option<SmallDecimal> {
    let dropped = magnitude.digits().saturating_sub(DIGITS as u32);
    let mut exponent = exponent + i64::from(dropped);
    if dropped > 38 || !(EXPONENT_MIN..=EXPONENT_MAX).contains(&exponent) {
        return None;
    }
    if dropped == 0 {
        let coefficient = magnitude.to_u128()?;
        return Some(SmallDecimal { negative: negative && coefficient != 0, coefficient, exponent: exponent as i32 });
    }
    let (quotient, remainder) = magnitude.divide_ten_to(dropped);
    let mut coefficient = quotient.to_u128()?;
    let divisor = *POWERS_OF_TEN.get(dropped as usize)?;
    // Both are below 10^38, so twice the remainder fits a `u128`.
    let twice = remainder * 2;
    if twice > divisor || (twice == divisor && (sticky || coefficient % 2 == 1)) {
        coefficient += 1;
        if coefficient == POWERS_OF_TEN[DIGITS as usize] {
            // Rounding up made 10^34, which is 10^33 one place up.
            coefficient = POWERS_OF_TEN[DIGITS as usize - 1];
            exponent += 1;
            if exponent > EXPONENT_MAX {
                return None;
            }
        }
    }
    Some(SmallDecimal { negative, coefficient, exponent: exponent as i32 })
}

/// A magnitude rounded to a `SmallDecimal`: to 34 digits and into the exponents it has, to the nearest, a tie to even.
/// `sticky` says the value is a little more than `magnitude × 10^exponent`, which has more than 34 digits then.
fn round(negative: bool, magnitude: Big, exponent: i64, sticky: bool) -> Result<SmallDecimal, NumberError> {
    let digits = digit_count(&magnitude);
    let mut dropped = digits.saturating_sub(DIGITS) as i64;
    if exponent.saturating_add(dropped) < EXPONENT_MIN {
        dropped = EXPONENT_MIN.saturating_sub(exponent);
        // trace: D14. More places off than it has digits, and one for rounding up, leaves nothing, however far below the
        // smallest it is: ten to that many isn't worked out for it.
        if dropped > digits as i64 + 1 {
            return Ok(SmallDecimal { negative: false, coefficient: 0, exponent: EXPONENT_MIN as i32 });
        }
    }
    let (mut coefficient, mut exponent) = (magnitude, exponent);
    if dropped > 0 {
        let divisor = ten_to(dropped as u64);
        let Some((quotient, remainder)) = coefficient.divide_truncating(&divisor) else {
            return Err(NumberError::TooBig);
        };
        let up = match remainder.shift_left(1).compare(&divisor) {
            Ordering::Greater => true,
            Ordering::Less => false,
            Ordering::Equal => sticky || quotient.is_odd(),
        };
        coefficient = if up { quotient.add(&Big::from_u64(1)) } else { quotient };
        exponent += dropped;
        if digit_count(&coefficient) > DIGITS {
            // Rounding up made 10^34, which is 10^33 one place up.
            coefficient = ten_to(DIGITS - 1).into_owned();
            exponent += 1;
        }
    }
    if coefficient.is_zero() {
        return Ok(SmallDecimal {
            negative: false,
            coefficient: 0,
            exponent: exponent.clamp(EXPONENT_MIN, EXPONENT_MAX) as i32,
        });
    }
    if exponent > EXPONENT_MAX {
        // Zeros moved into the coefficient, when they fit.
        let padding = (exponent - EXPONENT_MAX) as u64;
        if digit_count(&coefficient) + padding > DIGITS {
            return Err(NumberError::TooBig);
        }
        coefficient = coefficient.multiply(&ten_to(padding));
        exponent = EXPONENT_MAX;
    }
    let coefficient = coefficient.to_u128_magnitude().ok_or(NumberError::TooBig)?;
    Ok(SmallDecimal { negative, coefficient, exponent: exponent as i32 })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// trace: D50, D116. Dividing in 256-bit numbers, when it gives an answer, gives the one the exact way does,
    /// over many sizes, exponents and signs, exact quotients included.
    #[test]
    fn dividing_in_wide_is_dividing_exactly() {
        let mut seed = 2024u64;
        let mut next = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            seed
        };
        let mut quick = 0;
        for round in 0..20_000 {
            let random = |next: &mut dyn FnMut() -> u64| {
                let digits = 1 + next() % 34;
                let coefficient = (u128::from(next()) << 64 | u128::from(next())) % POWERS_OF_TEN[digits as usize];
                SmallDecimal {
                    negative: next().is_multiple_of(2),
                    coefficient: coefficient.max(1),
                    exponent: (next() % 40) as i32 - 20,
                }
            };
            let top = random(&mut next);
            let mut bottom = random(&mut next);
            if round % 4 == 0 {
                // A divisor that divides exactly: a factor of the numerator.
                bottom.coefficient = [1, 2, 4, 5, 8, 25, 125][round % 7];
            }
            if let Some(found) = divide_in_wide(&top, &bottom) {
                quick += 1;
                assert_eq!(Ok(found), divide(&top.exact(), &bottom.exact()).small(), "{top:?} / {bottom:?}");
            }
        }
        assert!(quick > 19_000, "{quick} divided in 256 bits");
    }

    /// trace: D50, D127. A power worked out in 256-bit bounds, when it gives one, is the exactly worked out power
    /// rounded once, over many bases and powers.
    #[test]
    fn a_power_in_wide_bounds_is_the_correctly_rounded_one() {
        let mut seed = 12345u64;
        let mut quick = 0;
        for round in 0..4000u64 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            let digits = 1 + (seed >> 40) % 34;
            let coefficient = u128::from(seed >> 1) * u128::from(seed >> 7 | 1) % POWERS_OF_TEN[digits as usize];
            let exponent = (seed % 13) as i64 - 8;
            let times = 1 + round % 40;
            let exact = Exact::new(Big::from_u128(coefficient).power(times), exponent * times as i64);
            if let Some(found) = power_in_wide(coefficient, exponent, times, false) {
                quick += 1;
                assert_eq!(Ok(found), SmallDecimal::rounded(&exact), "{coefficient}e{exponent} ** {times}");
            }
        }
        // Nearly every one is worked out this way.
        assert!(quick > 3500, "{quick} worked out in bounds");
        let base = decimal("1428571428571428571428571428571428.57").exact();
        let coefficient = base.coefficient.to_u128_magnitude().unwrap_or(0);
        assert!(power_in_wide(coefficient, base.exponent, 7, false).is_some());
    }

    fn decimal(text: &str) -> Decimal {
        Decimal::from_text(text).unwrap_or_default()
    }

    fn shown(result: Result<Decimal, NumberError>) -> String {
        result.map_or_else(|error| format!("{error:?}"), |value| value.to_text())
    }

    // trace: D116, D124, D125
    #[test]
    #[allow(clippy::float_cmp)] // the nearest `BinRat` is exactly this one
    fn d116_d125_decimals_count_in_tens_and_keep_their_places() {
        assert_eq!(decimal("1.50").add(&decimal("1.50")).to_text(), "3.00");
        assert_eq!(decimal("4.99").add(&decimal("0.01")).to_text(), "5.00");
        assert_eq!(decimal("0.1").add(&decimal("0.2")).to_text(), "0.3");
        assert_eq!(decimal("4.99").multiply(&decimal("3")).to_text(), "14.97");
        assert_eq!(shown(decimal("10.0").divide(&decimal("3"))), "3.333333333333333333333333333333333");
        assert_eq!(shown(decimal("1").divide(&decimal("4"))), "0.25");
        assert_eq!(shown(decimal("10.00").divide(&decimal("2"))), "5.00");
        assert_eq!(shown(decimal("1").divide(&decimal("0"))), "ByZero");
        assert_eq!(decimal("3.00").compare(&decimal("3.0")), Ordering::Equal);
        assert_eq!(decimal("-0.5").compare(&decimal("0.25")), Ordering::Less);
        assert_eq!(shown(decimal("2.25").square_root()), "1.5");
        assert_eq!(shown(decimal("2").square_root()), "1.414213562373095048801688724209698");
        assert_eq!(shown(decimal("1.5").power(2)), "2.25");
        assert_eq!(shown(decimal("2").power(-1)), "0.5");
        assert_eq!(shown(decimal("1.0000001").power(1_000_000)), "1.105170912549793416638382709346716");
        let (each, left) = decimal("10.00").divide_int(&decimal("3"), true).unwrap_or_default();
        assert_eq!((each.to_text(), left.to_text()), ("3".to_owned(), "1.00".to_owned()));
        assert_eq!(decimal("0.1").to_bin_rat(), 0.1);
        assert_eq!(Decimal::from_bin_rat_shown(0.1).to_text(), "0.1");
        assert_eq!(Decimal::from_bin_rat_nearest(0.1).to_text(), "0.1000000000000000055511151231257827");
    }

    /// A grown number times a small one, and over it, done in its own room, against the exact way's: how many could be.
    fn scaled_where_they_are(left: &Decimal, right: &Decimal, quotient: &Decimal) -> usize {
        let (Decimal::Grown(grown), Decimal::Small(small)) = (left, right) else { return 0 };
        let mut count = 0;
        for (divide, wanted) in [(false, &left.multiply(right)), (true, quotient)] {
            if let Some((by, over)) = grown_scale(grown, small, divide) {
                count += 1;
                let mut scaled = grown.clone();
                scaled.scale_in_place(by, over);
                assert_eq!(Decimal::Grown(scaled).abs(), wanted.abs());
            }
        }
        count
    }

    // trace: D254. What's in front of the point is never rounded: past 34 digits, it's the exact answer to the nearest whole
    // number, a tie to even, worked out here the long way.
    #[test]
    fn d254_a_number_never_rounds_in_front_of_its_point() {
        let nines = "9999999999999999999999999999999999";
        assert_eq!(decimal(nines).add(&decimal("1")).to_text(), "1".to_owned() + &"0".repeat(34));
        assert_eq!(decimal(nines).add(&decimal("2")).to_text(), "1".to_owned() + &"0".repeat(33) + "1");
        assert_eq!(
            decimal("10000000000000000000000000000000001").add(&decimal("0.5")).to_text(),
            "10000000000000000000000000000000002"
        );
        assert_eq!(
            decimal("10000000000000000000000000000000002").add(&decimal("0.5")).to_text(),
            "10000000000000000000000000000000002"
        );
        assert_eq!(
            decimal("10000000000000000000000000000000002").subtract(&decimal("2.75")).to_text(),
            "9999999999999999999999999999999999"
        );
        assert_eq!(shown(decimal(&"4".repeat(80)).divide(&decimal("4"))), "1".repeat(80));
        assert_eq!(shown(decimal(&("1".to_owned() + &"0".repeat(80))).square_root()), "1".to_owned() + &"0".repeat(40));
        assert_eq!(shown(decimal("2").power(200)), Big::from_u64(2).power(200).to_decimal());
        assert_eq!(shown(decimal("0.5").power(-200)), Big::from_u64(2).power(200).to_decimal());
        let whole = |value: &Exact| value.to_int(Rounding::NearestEven);
        let mut seed = 99u64;
        let (mut grown, mut quick, mut scaled) = (0, 0, 0);
        for round in 0..2000u64 {
            let mut next = || {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                seed >> 11
            };
            let mut random = || {
                let digits: String =
                    (0..=next() % 60).map(|_| char::from(b'0' + u8::try_from(next() % 10).unwrap_or(0))).collect();
                let places = usize::try_from(next() % 20).unwrap_or(0).min(digits.len() - 1);
                let (front, behind) = digits.split_at(digits.len() - places);
                let sign = if next().is_multiple_of(3) { "-" } else { "" };
                decimal(&if places == 0 { format!("{sign}{front}") } else { format!("{sign}{front}.{behind}") })
            };
            let (left, right) = (random(), random());
            let (a, b) = (left.exact(), right.exact());
            let mut checked = vec![
                (left.add(&right), a.add(&b)),
                (left.subtract(&right), a.subtract(&b)),
                (left.multiply(&right), a.multiply(&b)),
            ];
            let small = decimal(&format!("1.{:02}", round % 100));
            let times = 100 + round % 200;
            let raised =
                Exact::new(small.exact().coefficient.power(times * 4), small.exact().exponent * (times * 4) as i64);
            checked.push((small.power((times * 4) as i64).unwrap_or_default(), raised));
            // trace: Building rule 5. The quick ways give the same, where they give anything.
            let of = |negative: bool, limbs: &[u64]| {
                let mut value = Big::from_u64(1).shift_left(300);
                value.set_limbs(negative, limbs);
                Decimal::Grown(value)
            };
            if let (Decimal::Small(a), Decimal::Small(b)) = (&left, &right) {
                if let Some(limbs) = a.multiply_growing(b) {
                    assert!(a.product_may_grow(b));
                    assert_eq!(of(a.negative != b.negative, limbs.limbs()), left.multiply(&right));
                }
                let times = 1 + round % 9;
                let raised = left.power(times as i64);
                if let Some(limbs) = a.power_growing(times) {
                    quick += 1;
                    assert_eq!(
                        Ok(of(a.negative && times % 2 == 1, limbs.as_slice())),
                        raised,
                        "{} ** {times}",
                        left.to_text()
                    );
                } else if let Some(small) = a.power_quickly(times) {
                    assert_eq!(Ok(Decimal::Small(small)), raised);
                }
            }
            for (found, exact) in checked {
                let wanted = whole(&exact);
                if digit_count(&wanted) > DIGITS {
                    grown += 1;
                    assert_eq!(found, Decimal::Grown(wanted), "{} and {}", left.to_text(), right.to_text());
                } else {
                    assert_eq!(Ok(found), SmallDecimal::rounded(&exact).map(Decimal::Small));
                }
            }
            if !right.is_zero() {
                // To the units, the quotient is the whole one, or one more when what's left is more than half.
                let found = divide(&a, &b).settle();
                scaled += scaled_where_they_are(&left, &right, &found);
                let (quotient, rest) = a.abs().divide_int(&b.abs(), false).unwrap_or_default();
                if digit_count(&quotient) > DIGITS {
                    let up = match rest.add(&rest).compare(&b.abs()) {
                        Ordering::Greater => true,
                        Ordering::Less => false,
                        Ordering::Equal => quotient.is_odd(),
                    };
                    let wanted = if up { quotient.add(&Big::from_u64(1)) } else { quotient };
                    assert_eq!(found.abs(), Decimal::Grown(wanted));
                }
                assert_eq!(left.divide(&right), Ok(found));
            }
        }
        assert!(grown > 2000 && quick > 150, "{grown} grew, {quick} of the powers the quick way");
        assert!(scaled > 100, "{scaled} scaled where they are");
    }

    // trace: D14, D254. What a power may take is never guessed too low, nor far too high.
    #[test]
    fn d254_a_powers_digits_are_bounded() {
        for (base, power, front) in [
            ("1.05", 20_000, 424),
            ("2", 1000, 302),
            ("0.5", -1000, 302),
            ("9.99", 3000, 2999),
            ("0.999", 5000, 1),
            ("123.456", 700, 1465),
        ] {
            let guessed = decimal(base).power_digits(power);
            assert!((front..=front + 3).contains(&guessed), "{base} ** {power}: {guessed}, where it has {front}");
        }
        // Far below the smallest there is, and rounded away with no work.
        assert_eq!(shown(decimal("0.5").power(1_000_000_000_000)), format!("0.{}", "0".repeat(6176)));
        assert_eq!(shown(decimal("2").power(-9_000_000_000_000_000_000)), format!("0.{}", "0".repeat(6176)));
    }

    // trace: D126
    #[test]
    fn d126_an_exact_value_becomes_a_whole_number_by_each_way() {
        let read = |text: &str| Exact::read(text).unwrap_or_default();
        assert_eq!(read("2.5").to_int(Rounding::Nearest), Big::from_u64(3));
        assert_eq!(read("2.5").to_int(Rounding::NearestEven), Big::from_u64(2));
        assert_eq!(read("2.5").negated().to_int(Rounding::Floor), Big::from_i64(-3));
    }
}
