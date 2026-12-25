//! `Decimal`, IEEE 754's decimal128 (D116, D124, D125, D127), and `HugeDecimal`, an exact decimal of any size (D116,
//! D127). Each is an integer times a power of ten, so `0.1` is exactly a tenth.
//!
//! A `Decimal` keeps at most 34 digits, with its power of ten from -6176 to 6111, and rounds past them to the
//! nearest, a tie to the even one. Each operation keeps the power of ten IEEE 754 prefers for it, which is how
//! `1.50 + 1.50` comes out as `3.00` (D125). Everything is worked out exactly first and rounded once, so every answer
//! is the correctly rounded one. A `HugeDecimal` never rounds: what has no exact answer fails instead.
// The counts of digits and powers of ten here are far inside every type they're cast between.
#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]

use std::cmp::Ordering;

use crate::big::Big;
use crate::check::tree::Rounding;
use crate::maths::round_dyadic;
use crate::wide::Wide;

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
    /// A `HugeDecimal` operation with no exact answer, as `1 / 3`.
    Inexact,
    /// Too big for the type.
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

/// An exact decimal of any size: `coefficient × 10^exponent`, the coefficient carrying the sign (D116).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HugeDecimal {
    pub coefficient: Big,
    pub exponent: i64,
}

impl HugeDecimal {
    #[must_use]
    pub fn new(coefficient: Big, exponent: i64) -> HugeDecimal {
        HugeDecimal { coefficient, exponent }
    }

    #[must_use]
    pub fn from_int(value: i64) -> HugeDecimal {
        HugeDecimal::new(Big::from_i64(value), 0)
    }

    #[must_use]
    pub fn from_big(value: Big) -> HugeDecimal {
        HugeDecimal::new(value, 0)
    }

    /// Reads a number written out: digits with a `.` between digits when it has a fraction, and `_` between
    /// digits, as a script writes a number, with no sign.
    #[must_use]
    pub fn read(text: &str) -> Option<HugeDecimal> {
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let clean = |part: &str| -> Option<String> {
            let digits: String = part.chars().filter(|&character| character != '_').collect();
            (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())).then_some(digits)
        };
        let whole = clean(whole)?;
        let fraction = if text.contains('.') { clean(fraction)? } else { String::new() };
        let coefficient = Big::parse(&format!("{whole}{fraction}"))?;
        Some(HugeDecimal::new(coefficient, -(fraction.len() as i64)))
    }

    /// Reads a number from text, as `be.Decimal` and `be.HugeDecimal` do (D126): spaces and tabs around it are
    /// ignored, a `+` or `-` in front is fine, and the number is digits with a `.` between digits when it has a
    /// fraction, as `be.Int` reads an integer (Unio D95, D143).
    #[must_use]
    pub fn from_text(text: &str) -> Option<HugeDecimal> {
        let trimmed = text.trim_matches(|character| character == ' ' || character == '\t');
        let (negative, rest) = match trimmed.as_bytes().first() {
            Some(b'-') => (true, trimmed.get(1..)?),
            Some(b'+') => (false, trimmed.get(1..)?),
            _ => (false, trimmed),
        };
        if rest.contains('_') {
            return None;
        }
        let value = HugeDecimal::read(rest)?;
        Some(if negative { value.negated() } else { value })
    }

    /// A `BinRat`'s exact value.
    #[must_use]
    pub fn from_bin_rat(value: f64) -> HugeDecimal {
        if value == 0.0 || !value.is_finite() {
            return HugeDecimal::default();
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
            HugeDecimal::new(mantissa.shift_left(power as u64), 0)
        } else {
            // m / 2^k = m × 5^k / 10^k.
            let k = power.unsigned_abs();
            HugeDecimal::new(mantissa.multiply(&Big::from_u64(5).power(k)), -(k as i64))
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
    pub fn negated(&self) -> HugeDecimal {
        HugeDecimal::new(self.coefficient.negated(), self.exponent)
    }

    #[must_use]
    pub fn abs(&self) -> HugeDecimal {
        HugeDecimal::new(self.coefficient.abs(), self.exponent)
    }

    /// How many digits it holds: its size, for counting memory and work.
    #[must_use]
    pub fn digits(&self) -> u64 {
        digit_count(&self.coefficient)
    }

    /// The same amount with trailing zeros taken off its coefficient, while its exponent stays at most `towards`.
    #[must_use]
    pub fn trimmed(mut self, towards: i64) -> HugeDecimal {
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
    fn aligned<'a>(&'a self, other: &'a HugeDecimal) -> (std::borrow::Cow<'a, Big>, std::borrow::Cow<'a, Big>, i64) {
        let exponent = self.exponent.min(other.exponent);
        let scaled = |value: &'a HugeDecimal| {
            if value.exponent == exponent {
                std::borrow::Cow::Borrowed(&value.coefficient)
            } else {
                std::borrow::Cow::Owned(value.coefficient.multiply(&ten_to((value.exponent - exponent) as u64)))
            }
        };
        (scaled(self), scaled(other), exponent)
    }

    #[must_use]
    pub fn add(&self, other: &HugeDecimal) -> HugeDecimal {
        let (left, right, exponent) = self.aligned(other);
        HugeDecimal::new(left.add(&right), exponent)
    }

    #[must_use]
    pub fn subtract(&self, other: &HugeDecimal) -> HugeDecimal {
        let (left, right, exponent) = self.aligned(other);
        HugeDecimal::new(left.subtract(&right), exponent)
    }

    /// trace: Building rule 5. `self × other`, changing `self` where it is, when `other`'s digits fit an `i64`;
    /// false, changing nothing, when they don't.
    pub fn multiply_in_place(&mut self, other: &HugeDecimal) -> bool {
        let Some(factor) = other.coefficient.to_i64() else { return false };
        self.coefficient.multiply_in_place(factor);
        self.exponent += other.exponent;
        true
    }

    /// trace: Building rule 5. `self + other`, or `self - other` when `subtract`, changing `self` where it is, lined
    /// up at the smaller exponent as `add` does; false, changing nothing, when lining `self` up would take more than
    /// 18 places.
    pub fn add_in_place(&mut self, other: &HugeDecimal, subtract: bool) -> bool {
        if other.exponent >= self.exponent {
            let gap = (other.exponent - self.exponent) as u64;
            if gap == 0 {
                self.coefficient.add_in_place(&other.coefficient, subtract);
            } else {
                self.coefficient.add_in_place(&other.coefficient.multiply(&ten_to(gap)), subtract);
            }
            return true;
        }
        let gap = (self.exponent - other.exponent) as usize;
        let Some(&scale) = POWERS_OF_TEN.get(gap).filter(|_| gap <= 18) else { return false };
        self.coefficient.multiply_in_place(scale as i64);
        self.exponent = other.exponent;
        self.coefficient.add_in_place(&other.coefficient, subtract);
        true
    }

    #[must_use]
    pub fn multiply(&self, other: &HugeDecimal) -> HugeDecimal {
        HugeDecimal::new(self.coefficient.multiply(&other.coefficient), self.exponent + other.exponent)
    }

    /// Compares amounts, so `3.00` and `3.0` are the same (D125).
    #[must_use]
    pub fn compare(&self, other: &HugeDecimal) -> Ordering {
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

    /// The exact quotient, with its exponent as near `self.exponent - other.exponent` as it can be (D116, Unio D70).
    ///
    /// # Errors
    ///
    /// `ByZero`, or `Inexact` when the quotient isn't a decimal with an end.
    pub fn divide(&self, other: &HugeDecimal) -> Result<HugeDecimal, NumberError> {
        if other.is_zero() {
            return Err(NumberError::ByZero);
        }
        let preferred = self.exponent - other.exponent;
        if self.is_zero() {
            return Ok(HugeDecimal::new(Big::zero(), preferred));
        }
        // The divisor's twos and fives can be made up with tens; whatever else is in it must divide the dividend.
        let (mut rest, mut twos, mut fives) = (other.coefficient.abs(), 0u64, 0u64);
        while !rest.is_zero() && !rest.is_odd() {
            rest = rest.shift_right(1);
            twos += 1;
        }
        let five = Big::from_u64(5);
        while let Some((quotient, remainder)) = rest.divide_truncating(&five) {
            if !remainder.is_zero() {
                break;
            }
            rest = quotient;
            fives += 1;
        }
        let Some((quotient, remainder)) = self.coefficient.divide_truncating(&rest) else {
            return Err(NumberError::ByZero);
        };
        if !remainder.is_zero() {
            return Err(NumberError::Inexact);
        }
        let tens = twos.max(fives);
        let mut quotient = quotient.shift_left(tens - twos).multiply(&five.power(tens - fives));
        if other.is_negative() {
            quotient = quotient.negated();
        }
        Ok(HugeDecimal::new(quotient, preferred - tens as i64).trimmed(preferred))
    }

    /// `div` and `rem` (D127): the integer of times `other` goes into this, rounded down or towards zero, and
    /// what's left over, exactly.
    ///
    /// # Errors
    ///
    /// `ByZero`.
    pub fn divide_int(&self, other: &HugeDecimal, floor: bool) -> Result<(Big, HugeDecimal), NumberError> {
        let (left, right, exponent) = self.aligned(other);
        let divided = if floor { left.divide_floor(&right) } else { left.divide_truncating(&right) };
        let (quotient, remainder) = divided.ok_or(NumberError::ByZero)?;
        Ok((quotient, HugeDecimal::new(remainder, exponent)))
    }

    /// Raised to a whole power, exactly; a negative power is one over it, which must have an end (D127).
    ///
    /// # Errors
    ///
    /// `TooBig` past `most_digits` digits; `ByZero` for zero to a negative power; `Inexact`.
    pub fn power(&self, power: i64, most_digits: u64) -> Result<HugeDecimal, NumberError> {
        let times = power.unsigned_abs();
        if self.digits().saturating_mul(times) > most_digits {
            return Err(NumberError::TooBig);
        }
        let exponent = self.exponent.checked_mul(times as i64).ok_or(NumberError::TooBig)?;
        let raised = HugeDecimal::new(self.coefficient.power(times), exponent);
        if power >= 0 { Ok(raised) } else { HugeDecimal::from_int(1).divide(&raised) }
    }

    /// The exact square root, with its exponent as near half this one's as it can be (D127).
    ///
    /// # Errors
    ///
    /// `Negative`, or `Inexact` when the root has no end.
    pub fn square_root(&self) -> Result<HugeDecimal, NumberError> {
        if self.is_negative() {
            return Err(NumberError::Negative);
        }
        let ideal = self.exponent.div_euclid(2);
        let (coefficient, exponent) = if self.exponent.rem_euclid(2) == 1 {
            (self.coefficient.multiply(&Big::from_u64(10)), self.exponent - 1)
        } else {
            (self.coefficient.clone(), self.exponent)
        };
        let root = coefficient.square_root_floor();
        if root.multiply(&root) != coefficient {
            return Err(NumberError::Inexact);
        }
        Ok(HugeDecimal::new(root, exponent / 2).trimmed(ideal))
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

/// IEEE 754's decimal128 (D116): `coefficient × 10^exponent`, with at most 34 digits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Decimal {
    pub negative: bool,
    pub coefficient: u128,
    pub exponent: i32,
}

impl Decimal {
    #[must_use]
    pub fn from_int(value: i64) -> Decimal {
        Decimal { negative: value < 0, coefficient: u128::from(value.unsigned_abs()), exponent: 0 }
    }

    /// Its exact value.
    #[must_use]
    pub fn exact(&self) -> HugeDecimal {
        let magnitude = Big::from_u128(self.coefficient);
        HugeDecimal::new(if self.negative { magnitude.negated() } else { magnitude }, i64::from(self.exponent))
    }

    /// An exact decimal rounded to a `Decimal`, to the nearest, a tie to even.
    ///
    /// # Errors
    ///
    /// `TooBig` past a `Decimal`'s largest.
    pub fn rounded(value: &HugeDecimal) -> Result<Decimal, NumberError> {
        round(value.is_negative(), value.coefficient.abs(), value.exponent, false)
    }

    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.coefficient == 0
    }

    #[must_use]
    pub fn negated(&self) -> Decimal {
        Decimal { negative: !self.negative && !self.is_zero(), ..*self }
    }

    #[must_use]
    pub fn abs(&self) -> Decimal {
        Decimal { negative: false, ..*self }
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
    pub fn add(&self, other: &Decimal) -> Result<Decimal, NumberError> {
        let (low, high) = if self.exponent <= other.exponent { (self, other) } else { (other, self) };
        let gap = (high.exponent - low.exponent) as usize;
        // The everyday case: both fit an `i128` at the smaller exponent.
        if let Some(&scale) = POWERS_OF_TEN.get(gap)
            && let Some(high_scaled) = high.signed().checked_mul(scale as i128)
            && let Some(sum) = high_scaled.checked_add(low.signed())
            && sum.unsigned_abs() < POWERS_OF_TEN[DIGITS as usize]
        {
            return Ok(Decimal { negative: sum < 0, coefficient: sum.unsigned_abs(), exponent: low.exponent });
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
        Decimal::rounded(&self.exact().add(&other.exact()))
    }

    /// `-`.
    ///
    /// # Errors
    ///
    /// `TooBig`.
    pub fn subtract(&self, other: &Decimal) -> Result<Decimal, NumberError> {
        self.add(&other.negated())
    }

    /// `*`.
    ///
    /// # Errors
    ///
    /// `TooBig`.
    pub fn multiply(&self, other: &Decimal) -> Result<Decimal, NumberError> {
        let exponent = i64::from(self.exponent) + i64::from(other.exponent);
        let negative = self.negative != other.negative;
        if let Some(product) = self.coefficient.checked_mul(other.coefficient)
            && product < POWERS_OF_TEN[DIGITS as usize]
            && (EXPONENT_MIN..=EXPONENT_MAX).contains(&exponent)
        {
            return Ok(Decimal { negative: negative && product != 0, coefficient: product, exponent: exponent as i32 });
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
    pub fn divide(&self, other: &Decimal) -> Result<Decimal, NumberError> {
        if !self.is_zero()
            && !other.is_zero()
            && let Some(quick) = divide_in_wide(self, other)
        {
            return Ok(quick);
        }
        divide(&self.exact(), &other.exact())
    }

    /// `div` and `rem` (D127): a whole-valued `Decimal` and what's left over.
    ///
    /// # Errors
    ///
    /// `ByZero`, or `TooBig` when the integer of times has more than 34 digits.
    pub fn divide_int(&self, other: &Decimal, floor: bool) -> Result<(Decimal, Decimal), NumberError> {
        let (quotient, remainder) = self.exact().divide_int(&other.exact(), floor)?;
        if digit_count(&quotient) > DIGITS {
            return Err(NumberError::TooBig);
        }
        let quotient = Decimal::rounded(&HugeDecimal::from_big(quotient))?;
        Ok((quotient, Decimal::rounded(&remainder)?))
    }

    /// Compares amounts (D125).
    #[must_use]
    pub fn compare(&self, other: &Decimal) -> Ordering {
        if self.exponent == other.exponent {
            return self.signed().cmp(&other.signed());
        }
        self.exact().compare(&other.exact())
    }

    /// `sqrt`, correctly rounded, exactly with the exponent IEEE 754 prefers when the root has an end (D127).
    ///
    /// # Errors
    ///
    /// `Negative`.
    pub fn square_root(&self) -> Result<Decimal, NumberError> {
        if self.negative && !self.is_zero() {
            return Err(NumberError::Negative);
        }
        let exponent = i64::from(self.exponent);
        let ideal = exponent.div_euclid(2);
        if self.is_zero() {
            return Ok(Decimal { negative: false, coefficient: 0, exponent: ideal as i32 });
        }
        let (mut coefficient, mut even) = (Big::from_u128(self.coefficient), exponent);
        if even.rem_euclid(2) == 1 {
            coefficient = coefficient.multiply(&Big::from_u64(10));
            even -= 1;
        }
        // Enough digits that the root has at least 35, one past those kept.
        let extra = (70u64.saturating_sub(digit_count(&coefficient))).div_ceil(2);
        let scaled = coefficient.multiply(&ten_to(2 * extra));
        let root = scaled.square_root_floor();
        let root_exponent = even / 2 - extra as i64;
        if root.multiply(&root) == scaled {
            let exact = HugeDecimal::new(root, root_exponent).trimmed(ideal);
            return round(false, exact.coefficient, exact.exponent, false);
        }
        round(false, root, root_exponent, true)
    }

    /// Raised to a whole power, correctly rounded (D127).
    ///
    /// # Errors
    ///
    /// `ByZero` for zero to a negative power, or `TooBig`.
    pub fn power(&self, power: i64) -> Result<Decimal, NumberError> {
        if power == 0 {
            return Ok(Decimal { negative: false, coefficient: 1, exponent: 0 });
        }
        let times = power.unsigned_abs();
        if self.is_zero() {
            if power < 0 {
                return Err(NumberError::ByZero);
            }
            // As IEEE 754's `pow` gives it: a plain zero.
            return Ok(Decimal::default());
        }
        let negative = self.negative && times % 2 == 1;
        if power > 0
            && let Some(quick) = power_in_wide(self.coefficient, i64::from(self.exponent), times, negative)
        {
            return Ok(quick);
        }
        let size = digit_count(&Big::from_u128(self.coefficient)).saturating_mul(times);
        if size <= EXACT_POWER_DIGITS {
            let raised = HugeDecimal::new(
                Big::from_u128(self.coefficient).power(times),
                i64::from(self.exponent) * times as i64,
            );
            let raised = if negative { raised.negated() } else { raised };
            return if power > 0 { Decimal::rounded(&raised) } else { divide(&HugeDecimal::from_int(1), &raised) };
        }
        // Too many digits to work out exactly: narrowed down between two bounds, closer each time, until both
        // round to the same `Decimal`, which is then the rounding of the value between them.
        let mut precision = 60u64;
        loop {
            let (low, high) = power_bounds(self.coefficient, i64::from(self.exponent), times, precision);
            let (low, high) = if power > 0 {
                (low, high)
            } else {
                (reciprocal(&high, precision, false), reciprocal(&low, precision, true))
            };
            let first = round(negative, low.coefficient, low.exponent, false);
            let second = round(negative, high.coefficient, high.exponent, false);
            if first == second {
                return first;
            }
            if precision > size + 100 {
                // Past the exact size the bounds are the value itself; this isn't reached.
                return first;
            }
            precision *= 2;
        }
    }

    /// `lerp(a, to: b, by: t)`, a + t × (b − a), worked out exactly and rounded once (D127, D114).
    ///
    /// # Errors
    ///
    /// `TooBig`.
    pub fn lerp(&self, to: &Decimal, by: &Decimal) -> Result<Decimal, NumberError> {
        let (a, b, t) = (self.exact(), to.exact(), by.exact());
        Decimal::rounded(&a.add(&t.multiply(&b.subtract(&a))))
    }

    /// The nearest `BinRat`.
    #[must_use]
    pub fn to_bin_rat(&self) -> f64 {
        self.exact().to_bin_rat()
    }

    /// The `Decimal` a `BinRat` shows: `be.Decimal.shown` (D126).
    ///
    /// # Errors
    ///
    /// `TooBig`, which no `BinRat` is.
    pub fn from_bin_rat_shown(value: f64) -> Result<Decimal, NumberError> {
        let shown = crate::number::bin_rat_to_text(value);
        let (negative, digits) = match shown.trim_start_matches('~').strip_prefix('-') {
            Some(rest) => (true, rest.to_owned()),
            None => (false, shown.trim_start_matches('~').to_owned()),
        };
        let read = HugeDecimal::read(&digits).unwrap_or_default();
        Decimal::rounded(&if negative { read.negated() } else { read })
    }

    /// The `Decimal` nearest a `BinRat`'s exact value: `be.Decimal.nearest` (D126).
    ///
    /// # Errors
    ///
    /// `TooBig`, which no `BinRat` is.
    pub fn from_bin_rat_nearest(value: f64) -> Result<Decimal, NumberError> {
        Decimal::rounded(&HugeDecimal::from_bin_rat(value))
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

/// `divide`, for two `Decimal`s neither of them zero, in 256-bit numbers, asking for no memory: the same quotient,
/// worked out to the same digits and rounded the same way, or nothing for `divide` to take over when it leaves the
/// range this works in.
fn divide_in_wide(numerator: &Decimal, denominator: &Decimal) -> Option<Decimal> {
    let digits_of = |value: u128| POWERS_OF_TEN.iter().position(|&power| power > value).unwrap_or(39) as u64;
    let negative = numerator.negative != denominator.negative;
    let preferred = i64::from(numerator.exponent) - i64::from(denominator.exponent);
    // Enough digits that the quotient has at least 35, one past those kept, as `divide` takes.
    let shift = (DIGITS + 1 + digits_of(denominator.coefficient)).saturating_sub(digits_of(numerator.coefficient));
    let scaled = Wide::from_u128(numerator.coefficient).times_ten_to(shift as u32)?;
    let (quotient, remainder) = scaled.divide_wide(denominator.coefficient);
    let mut exponent = preferred - shift as i64;
    if remainder == 0 {
        // Exact: trailing zeros trimmed towards the preferred exponent, as `HugeDecimal::trimmed` does.
        let mut quotient = quotient.to_u128()?;
        while exponent < preferred && quotient % 10 == 0 {
            quotient /= 10;
            exponent += 1;
        }
        return round_wide(negative, Wide::from_u128(quotient), exponent);
    }
    round_wide_sticky(negative, quotient, exponent, true)
}

/// `numerator / denominator`, exact values, as a `Decimal`.
fn divide(numerator: &HugeDecimal, denominator: &HugeDecimal) -> Result<Decimal, NumberError> {
    if denominator.is_zero() {
        return Err(NumberError::ByZero);
    }
    let negative = numerator.is_negative() != denominator.is_negative();
    let preferred = numerator.exponent - denominator.exponent;
    if numerator.is_zero() {
        return round(false, Big::zero(), preferred, false);
    }
    let (top, bottom) = (numerator.coefficient.abs(), denominator.coefficient.abs());
    // Enough digits that the quotient has at least 35, one past those kept.
    let shift = (DIGITS + 1 + digit_count(&bottom)).saturating_sub(digit_count(&top));
    let Some((quotient, remainder)) = top.multiply(&ten_to(shift)).divide_truncating(&bottom) else {
        return Err(NumberError::ByZero);
    };
    let exponent = preferred - shift as i64;
    if remainder.is_zero() {
        let exact = HugeDecimal::new(quotient, exponent).trimmed(preferred);
        return round(negative, exact.coefficient, exact.exponent, false);
    }
    round(negative, quotient, exponent, true)
}

/// A positive power worked out in 256-bit numbers, asking for no memory: kept to 38 digits after each multiplication,
/// cut down for one bound and up for the other, so the exact power lies between them. When both round to the same
/// `Decimal`, that's the correctly rounded power, as the exact one would give (D50); nothing otherwise, or when a
/// number leaves the range this works in, for the exact way to take over.
fn power_in_wide(coefficient: u128, exponent: i64, times: u64, negative: bool) -> Option<Decimal> {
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
    (quotient, exponent + dropped as i64)
}

/// A magnitude's power, between two bounds kept to `precision` digits.
fn power_bounds(coefficient: u128, exponent: i64, times: u64, precision: u64) -> (HugeDecimal, HugeDecimal) {
    let base = Big::from_u128(coefficient);
    let (mut low, mut high) = ((Big::from_u64(1), 0i64), (Big::from_u64(1), 0i64));
    let (mut base_low, mut base_high) = ((base.clone(), exponent), (base, exponent));
    let mut left = times;
    while left > 0 {
        if left & 1 == 1 {
            low = cut(low.0.multiply(&base_low.0), low.1 + base_low.1, precision, false);
            high = cut(high.0.multiply(&base_high.0), high.1 + base_high.1, precision, true);
        }
        left >>= 1;
        if left > 0 {
            base_low = cut(base_low.0.multiply(&base_low.0), base_low.1 * 2, precision, false);
            base_high = cut(base_high.0.multiply(&base_high.0), base_high.1 * 2, precision, true);
        }
    }
    (HugeDecimal::new(low.0, low.1), HugeDecimal::new(high.0, high.1))
}

/// One over a positive magnitude, to `precision` digits, rounded down or up.
fn reciprocal(value: &HugeDecimal, precision: u64, up: bool) -> HugeDecimal {
    let shift = precision + digit_count(&value.coefficient);
    let Some((quotient, remainder)) = ten_to(shift).divide_truncating(&value.coefficient) else {
        return HugeDecimal::default();
    };
    let quotient = if up && !remainder.is_zero() { quotient.add(&Big::from_u64(1)) } else { quotient };
    HugeDecimal::new(quotient, -(shift as i64) - value.exponent)
}

/// A number too big for a slot: an `Int` past 64 bits, a `Decimal` or a `HugeDecimal` (D116, D243). Each is made once and
/// never changed: an operation makes a new one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Number {
    Huge(Big),
    Decimal(Decimal),
    HugeDecimal(HugeDecimal),
}

impl Number {
    /// Its exact value.
    #[must_use]
    pub fn exact(&self) -> HugeDecimal {
        match self {
            Number::Huge(value) => HugeDecimal::from_big(value.clone()),
            Number::Decimal(value) => value.exact(),
            Number::HugeDecimal(value) => value.clone(),
        }
    }

    /// What it costs of the memory cap beyond the value itself.
    #[must_use]
    pub fn size(&self) -> usize {
        match self {
            Number::Huge(value) => value.size(),
            Number::Decimal(_) => 16,
            // Its exponent's zeros count too, since lining two up writes them out (D14).
            Number::HugeDecimal(value) => value
                .coefficient
                .size()
                .saturating_add(8)
                .saturating_add(usize::try_from(value.exponent.unsigned_abs() / 2).unwrap_or(usize::MAX)),
        }
    }
}

/// A number as the heap holds it, to read: an `Int` past 64 bits or a `HugeDecimal` where it lies, a `Decimal` copied out,
/// since it's small enough to live in the heap's own entry.
#[derive(Clone, Copy, Debug)]
pub enum NumberRef<'a> {
    Huge(&'a Big),
    Decimal(Decimal),
    HugeDecimal(&'a HugeDecimal),
}

impl Number {
    /// The number, to read.
    #[must_use]
    pub fn as_ref(&self) -> NumberRef<'_> {
        match self {
            Number::Huge(value) => NumberRef::Huge(value),
            Number::Decimal(value) => NumberRef::Decimal(*value),
            Number::HugeDecimal(value) => NumberRef::HugeDecimal(value),
        }
    }
}

impl NumberRef<'_> {
    /// What it costs of the memory cap beyond the value itself.
    #[must_use]
    pub fn size(self) -> usize {
        match self {
            NumberRef::Huge(value) => value.size(),
            NumberRef::Decimal(_) => 16,
            NumberRef::HugeDecimal(value) => value
                .coefficient
                .size()
                .saturating_add(8)
                .saturating_add(usize::try_from(value.exponent.unsigned_abs() / 2).unwrap_or(usize::MAX)),
        }
    }

    /// The number itself, owned.
    #[must_use]
    pub fn to_number(self) -> Number {
        match self {
            NumberRef::Huge(value) => Number::Huge(value.clone()),
            NumberRef::Decimal(value) => Number::Decimal(value),
            NumberRef::HugeDecimal(value) => Number::HugeDecimal(value.clone()),
        }
    }
}

/// A `Decimal` in two 64-bit halves, so the heap can hold it in an entry of its own size, with nothing allocated.
#[derive(Clone, Copy, Debug)]
pub struct PackedDecimal {
    high: u64,
    low: u64,
    exponent: i32,
    negative: bool,
}

impl From<Decimal> for PackedDecimal {
    fn from(value: Decimal) -> Self {
        PackedDecimal {
            high: (value.coefficient >> 64) as u64,
            low: value.coefficient as u64,
            exponent: value.exponent,
            negative: value.negative,
        }
    }
}

impl From<PackedDecimal> for Decimal {
    fn from(value: PackedDecimal) -> Self {
        Decimal {
            negative: value.negative,
            coefficient: (u128::from(value.high) << 64) | u128::from(value.low),
            exponent: value.exponent,
        }
    }
}

/// `round` for a magnitude of up to 256 bits, with nothing allocated: nothing when the answer would be near the ends
/// of a `Decimal`'s exponents, where `round` takes over.
fn round_wide(negative: bool, magnitude: Wide, exponent: i64) -> Option<Decimal> {
    round_wide_sticky(negative, magnitude, exponent, false)
}

/// `round_wide`, where `sticky` says the value is a little more than `magnitude × 10^exponent`, which then has more
/// than 34 digits, as `round` takes it.
fn round_wide_sticky(negative: bool, magnitude: Wide, exponent: i64, sticky: bool) -> Option<Decimal> {
    let dropped = magnitude.digits().saturating_sub(DIGITS as u32);
    let mut exponent = exponent + i64::from(dropped);
    if dropped > 38 || !(EXPONENT_MIN..=EXPONENT_MAX).contains(&exponent) {
        return None;
    }
    if dropped == 0 {
        let coefficient = magnitude.to_u128()?;
        return Some(Decimal { negative: negative && coefficient != 0, coefficient, exponent: exponent as i32 });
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
    Some(Decimal { negative, coefficient, exponent: exponent as i32 })
}

/// A magnitude rounded to a `Decimal`: to 34 digits and into the exponents it has, to the nearest, a tie to even.
/// `sticky` says the value is a little more than `magnitude × 10^exponent`, which has more than 34 digits then.
fn round(negative: bool, magnitude: Big, exponent: i64, sticky: bool) -> Result<Decimal, NumberError> {
    let digits = digit_count(&magnitude);
    let mut dropped = digits.saturating_sub(DIGITS) as i64;
    if exponent + dropped < EXPONENT_MIN {
        dropped = EXPONENT_MIN - exponent;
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
        return Ok(Decimal {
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
    Ok(Decimal { negative, coefficient, exponent: exponent as i32 })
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
                Decimal {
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
                assert_eq!(Ok(found), divide(&top.exact(), &bottom.exact()), "{top:?} / {bottom:?}");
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
            let exact = HugeDecimal::new(Big::from_u128(coefficient).power(times), exponent * times as i64);
            if let Some(found) = power_in_wide(coefficient, exponent, times, false) {
                quick += 1;
                assert_eq!(Ok(found), Decimal::rounded(&exact), "{coefficient}e{exponent} ** {times}");
            }
        }
        // Nearly every one is worked out this way.
        assert!(quick > 3500, "{quick} worked out in bounds");
        let base = decimal("1428571428571428571428571428571428.57");
        assert!(power_in_wide(base.coefficient, i64::from(base.exponent), 7, false).is_some());
    }

    fn decimal(text: &str) -> Decimal {
        let (negative, rest) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let read = HugeDecimal::read(rest).unwrap_or_default();
        Decimal::rounded(&if negative { read.negated() } else { read }).unwrap_or_default()
    }

    fn shown(result: Result<Decimal, NumberError>) -> String {
        result.map_or_else(|error| format!("{error:?}"), |value| value.to_text())
    }

    // trace: D116, D124, D125
    #[test]
    #[allow(clippy::float_cmp)] // the nearest `BinRat` is exactly this one
    fn d116_d125_decimals_count_in_tens_and_keep_their_places() {
        assert_eq!(shown(decimal("1.50").add(&decimal("1.50"))), "3.00");
        assert_eq!(shown(decimal("4.99").add(&decimal("0.01"))), "5.00");
        assert_eq!(shown(decimal("0.1").add(&decimal("0.2"))), "0.3");
        assert_eq!(shown(decimal("4.99").multiply(&decimal("3"))), "14.97");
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
        assert_eq!(shown(Decimal::from_bin_rat_shown(0.1)), "0.1");
        assert_eq!(shown(Decimal::from_bin_rat_nearest(0.1)), "0.1000000000000000055511151231257827");
        assert_eq!(
            shown(decimal("9999999999999999999999999999999999").add(&decimal("1"))),
            "10000000000000000000000000000000000"
        );
    }

    // trace: Building rule 5. A `HugeDecimal` changed where it is equals the one made anew, exponent and all.
    #[test]
    fn huge_decimals_changed_in_place_agree_with_making_anew() {
        let values = ["0", "1", "-1", "0.05", "1.05", "-123.456", "99999999999999999999.9", "1e30", "-7e-25", "3"];
        let read = |text: &str| {
            let (negative, rest) = text.strip_prefix('-').map_or((false, text), |rest| (true, rest));
            let (digits, exponent) = rest
                .split_once('e')
                .map_or((rest, 0), |(digits, exponent)| (digits, exponent.parse::<i64>().unwrap_or(0)));
            let value = HugeDecimal::read(digits).unwrap_or_default();
            let value = HugeDecimal::new(value.coefficient, value.exponent + exponent);
            if negative { value.negated() } else { value }
        };
        for left in values {
            for right in values {
                let (a, b) = (read(left), read(right));
                let mut sum = a.clone();
                if sum.add_in_place(&b, false) {
                    assert_eq!(sum, a.add(&b), "{left} + {right}");
                }
                let mut difference = a.clone();
                if difference.add_in_place(&b, true) {
                    assert_eq!(difference, a.subtract(&b), "{left} - {right}");
                }
                let mut product = a.clone();
                if product.multiply_in_place(&b) {
                    assert_eq!(product, a.multiply(&b), "{left} * {right}");
                }
            }
        }
    }

    // trace: D116, D127
    #[test]
    fn d127_huge_decimals_are_exact_or_fail() {
        let read = |text: &str| HugeDecimal::read(text).unwrap_or_default();
        assert_eq!(read("1").divide(&read("3")), Err(NumberError::Inexact));
        assert_eq!(read("1").divide(&read("8")).map(|value| value.to_text()), Ok("0.125".to_owned()));
        assert_eq!(read("2.25").square_root().map(|value| value.to_text()), Ok("1.5".to_owned()));
        assert_eq!(read("2").square_root(), Err(NumberError::Inexact));
        assert_eq!(read("0.1").add(&read("0.2")).to_text(), "0.3");
        assert_eq!(read("1.10").multiply(&read("1.10")).to_text(), "1.2100");
        assert_eq!(read("2.5").to_int(Rounding::Nearest), Big::from_u64(3));
        assert_eq!(read("2.5").to_int(Rounding::NearestEven), Big::from_u64(2));
        assert_eq!(read("2.5").negated().to_int(Rounding::Floor), Big::from_i64(-3));
    }
}
