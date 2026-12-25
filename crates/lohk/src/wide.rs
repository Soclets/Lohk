//! An integer of up to 256 bits, in four 64-bit limbs, for `Decimal`'s everyday operations: the exact sum or
//! product of two decimal128 coefficients always fits, so it can be rounded to 34 digits with nothing allocated
//! (D116, Building rule 5).
// The limbs are halves and quarters of `u128`s, and the counts of digits are tiny.
#![allow(clippy::cast_possible_truncation)]

use std::cmp::Ordering;

/// An integer below 2^256, least significant limb first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wide([u64; 4]);

/// 10^0 to 10^77, the powers of ten below 2^256.
const POWERS: [Wide; 78] = {
    let mut powers = [Wide([0; 4]); 78];
    powers[0] = Wide([1, 0, 0, 0]);
    let mut index = 1;
    while index < 78 {
        let previous = powers[index - 1].0;
        let mut limbs = [0u64; 4];
        let mut carry = 0u128;
        let mut limb = 0;
        while limb < 4 {
            let product = previous[limb] as u128 * 10 + carry;
            limbs[limb] = product as u64;
            carry = product >> 64;
            limb += 1;
        }
        powers[index] = Wide(limbs);
        index += 1;
    }
    powers
};

/// For 10^1 to 10^19: the power shifted until its top bit is set, the shift, and the reciprocal Möller and
/// Granlund's division takes, ⌊(2^128 − 1) ÷ divisor⌋ − 2^64.
const TEN_RECIPROCALS: [(u64, u32, u64); 20] = {
    let mut table = [(0u64, 0u32, 0u64); 20];
    let mut power = 1;
    let mut ten = 1u64;
    while power < 20 {
        ten *= 10;
        let shift = ten.leading_zeros();
        let divisor = ten << shift;
        table[power] = (divisor, shift, (u128::MAX / divisor as u128 - (1u128 << 64)) as u64);
        power += 1;
    }
    table
};

/// ⌊(2^128 − 1) ÷ divisor⌋ − 2^64, for a divisor with its top bit set, by multiplying alone but for one small division, where
/// dividing a `u128` is a slow call (Möller and Granlund's algorithm 2).
#[must_use]
pub(crate) fn reciprocal_of(divisor: u64) -> u64 {
    let top = (divisor >> 24) + 1;
    let half = (divisor >> 1) + (divisor & 1);
    // Each line has twice as many right bits as the one before.
    let first = u64::from(((1u32 << 19) - 3 * (1 << 8)) / (divisor >> 55) as u32);
    let second = (first << 11) - ((first * first * top) >> 40) - 1;
    let third = (second << 13) + ((second * ((1 << 60) - second * top)) >> 47);
    let error = ((third >> 1) & (divisor & 1).wrapping_neg()).wrapping_sub(third.wrapping_mul(half));
    let fourth = (third << 31).wrapping_add(((u128::from(third) * u128::from(error)) >> 65) as u64);
    let over = ((u128::from(fourth) * u128::from(divisor) + u128::from(divisor)) >> 64) as u64;
    fourth.wrapping_sub(over).wrapping_sub(divisor)
}

/// `(high × 2^64 + low) ÷ divisor` and what's left, for a divisor with its top bit set, `reciprocal` from it, and
/// `high` below it (Möller and Granlund's algorithm 4).
// Always inlined: called from several places it otherwise isn't, and a power's rounding takes twice as long.
#[allow(clippy::inline_always)]
#[inline(always)]
pub(crate) fn divide_two_by_one(high: u64, low: u64, divisor: u64, reciprocal: u64) -> (u64, u64) {
    let estimate = (u128::from(reciprocal) * u128::from(high))
        .wrapping_add((u128::from(high) << 64) | u128::from(low))
        .wrapping_add(1 << 64);
    let mut quotient = (estimate >> 64) as u64;
    let mut remainder = low.wrapping_sub(quotient.wrapping_mul(divisor));
    if remainder > estimate as u64 {
        quotient = quotient.wrapping_sub(1);
        remainder = remainder.wrapping_add(divisor);
    }
    if remainder >= divisor {
        quotient += 1;
        remainder -= divisor;
    }
    (quotient, remainder)
}

/// The most limbs a [`Limbs`] has: 1,024 bits, over 300 digits.
const LIMBS: usize = 16;

/// An integer of up to 1,024 bits, least significant limb first, for an exact number's power that grows past 34 digits
/// (D254), worked out with nothing allocated.
#[derive(Clone, Copy, Debug)]
pub struct Limbs {
    limbs: [u64; LIMBS],
    length: usize,
}

impl Limbs {
    #[must_use]
    pub fn from_u128(value: u128) -> Limbs {
        let mut limbs = [0; LIMBS];
        limbs[0] = value as u64;
        limbs[1] = (value >> 64) as u64;
        Limbs { limbs, length: 2 }.trimmed()
    }

    fn trimmed(mut self) -> Limbs {
        while self.length > 0 && self.limbs[self.length - 1] == 0 {
            self.length -= 1;
        }
        self
    }

    /// Its limbs, with no zeros at the top.
    #[must_use]
    pub fn as_slice(&self) -> &[u64] {
        self.limbs.get(..self.length).unwrap_or(&[])
    }

    /// `self × other`, or nothing when it might not fit.
    #[must_use]
    fn times(&self, other: &Limbs) -> Option<Limbs> {
        let length = self.length + other.length;
        if length > LIMBS {
            return None;
        }
        let mut limbs = [0u64; LIMBS];
        for (i, &x) in self.as_slice().iter().enumerate() {
            let mut carry = 0u64;
            for (slot, &y) in limbs[i..].iter_mut().zip(other.as_slice()) {
                let sum = u128::from(x) * u128::from(y) + u128::from(*slot) + u128::from(carry);
                *slot = sum as u64;
                carry = (sum >> 64) as u64;
            }
            limbs[i + other.length] = carry;
        }
        Some(Limbs { limbs, length }.trimmed())
    }

    /// Raised to a power of at least 1, or nothing when it might not fit.
    #[must_use]
    pub fn power(&self, power: u64) -> Option<Limbs> {
        let mut raised = *self;
        for bit in (0..power.checked_ilog2()?).rev() {
            raised = raised.times(&raised)?;
            if power >> bit & 1 == 1 {
                raised = raised.times(self)?;
            }
        }
        Some(raised)
    }

    /// `self ÷ 10^power`, rounded to the nearest, a tie to even.
    #[must_use]
    pub fn rounded_off(mut self, power: u32) -> Limbs {
        let mut left = power;
        let mut sticky = false;
        while left > 0 {
            let step = left.min(19);
            let Some(&(divisor, shift, reciprocal)) = TEN_RECIPROCALS.get(step as usize) else { return self };
            let mut remainder = 0u64;
            // The number is shifted as it's gone through, so the divisor's top bit is set.
            let top = self.length.checked_sub(1).map_or(0, |last| self.limbs[last]);
            if shift > 0 {
                remainder = top >> (64 - shift);
            }
            for index in (0..self.length).rev() {
                let below = if index == 0 || shift == 0 { 0 } else { self.limbs[index - 1] >> (64 - shift) };
                let (digit, rest) =
                    divide_two_by_one(remainder, (self.limbs[index] << shift) | below, divisor, reciprocal);
                self.limbs[index] = digit;
                remainder = rest;
            }
            let rest = remainder >> shift;
            self = self.trimmed();
            left -= step;
            if left > 0 {
                sticky |= rest != 0;
                continue;
            }
            // Below 10^19, twice a remainder can pass 64 bits.
            let (twice, whole) = (u128::from(rest) * 2, u128::from(divisor >> shift));
            let odd = self.length > 0 && self.limbs[0] & 1 == 1;
            if twice > whole || (twice == whole && (sticky || odd)) {
                self.add_one();
            }
        }
        self
    }

    fn add_one(&mut self) {
        for index in 0..LIMBS {
            let (sum, carried) = self.limbs[index].overflowing_add(1);
            self.limbs[index] = sum;
            if !carried {
                self.length = self.length.max(index + 1);
                return;
            }
        }
    }
}

impl Wide {
    #[must_use]
    pub fn from_u128(value: u128) -> Wide {
        Wide([value as u64, (value >> 64) as u64, 0, 0])
    }

    /// The value, when it fits a `u128`.
    #[must_use]
    pub fn to_u128(self) -> Option<u128> {
        (self.0[2] == 0 && self.0[3] == 0).then(|| u128::from(self.0[0]) | (u128::from(self.0[1]) << 64))
    }

    /// `left × right`, which always fits.
    #[must_use]
    pub fn product(left: u128, right: u128) -> Wide {
        let (a, b) = ([left as u64, (left >> 64) as u64], [right as u64, (right >> 64) as u64]);
        let mut limbs = [0u64; 4];
        for (i, &x) in a.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &y) in b.iter().enumerate() {
                let slot = &mut limbs[i + j];
                let sum = u128::from(x) * u128::from(y) + u128::from(*slot) + carry;
                *slot = sum as u64;
                carry = sum >> 64;
            }
            limbs[i + 2] = carry as u64;
        }
        Wide(limbs)
    }

    /// `self × by`, or nothing past 2^256.
    #[must_use]
    pub fn times(self, by: u64) -> Option<Wide> {
        let mut limbs = [0u64; 4];
        let mut carry = 0u128;
        for (slot, &limb) in limbs.iter_mut().zip(&self.0) {
            let product = u128::from(limb) * u128::from(by) + carry;
            *slot = product as u64;
            carry = product >> 64;
        }
        (carry == 0).then_some(Wide(limbs))
    }

    /// `self × 10^power`, or nothing past 2^256.
    #[must_use]
    pub fn times_ten_to(self, mut power: u32) -> Option<Wide> {
        let mut value = self;
        while power > 0 {
            let step = power.min(19);
            value = value.times(POWERS[step as usize].0[0])?;
            power -= step;
        }
        Some(value)
    }

    /// `self + other`, or nothing past 2^256.
    #[must_use]
    pub fn plus(self, other: Wide) -> Option<Wide> {
        let mut limbs = [0u64; 4];
        let mut carry = false;
        for ((slot, &x), &y) in limbs.iter_mut().zip(&self.0).zip(&other.0) {
            let (sum, first) = x.overflowing_add(y);
            let (sum, second) = sum.overflowing_add(u64::from(carry));
            *slot = sum;
            carry = first || second;
        }
        (!carry).then_some(Wide(limbs))
    }

    /// `self - other`, where `other` is at most `self`.
    #[must_use]
    pub fn minus(self, other: Wide) -> Wide {
        let mut limbs = [0u64; 4];
        let mut borrow = false;
        for ((slot, &x), &y) in limbs.iter_mut().zip(&self.0).zip(&other.0) {
            let (difference, first) = x.overflowing_sub(y);
            let (difference, second) = difference.overflowing_sub(u64::from(borrow));
            *slot = difference;
            borrow = first || second;
        }
        Wide(limbs)
    }

    /// `self ÷ 10^power` and what's left, for a power from 1 to 19: each limb divided through the power's
    /// reciprocal, two multiplications and a small correction, where dividing a `u128` is a slow call on machines
    /// with no instruction for it (Möller and Granlund, "Improved division by invariant integers", 2011).
    #[must_use]
    fn divide_small_power(self, power: u32) -> (Wide, u64) {
        let Some(&(divisor, shift, reciprocal)) = TEN_RECIPROCALS.get(power as usize) else { return (self, 0) };
        // Shifted so the divisor's top bit is set, the number shifted with it into five limbs.
        let limbs = self.0;
        let shifted = |index: usize| -> u64 {
            let here = limbs.get(index).copied().unwrap_or(0);
            let below = index.checked_sub(1).and_then(|below| limbs.get(below)).copied().unwrap_or(0);
            if shift == 0 { here } else { (here << shift) | (below >> (64 - shift)) }
        };
        let mut remainder = if shift == 0 { 0 } else { limbs[3] >> (64 - shift) };
        let mut quotient = [0u64; 4];
        for index in (0..4).rev() {
            let limb = shifted(index);
            if remainder == 0 && limb == 0 {
                continue;
            }
            let (digit, rest) = divide_two_by_one(remainder, limb, divisor, reciprocal);
            quotient[index] = digit;
            remainder = rest;
        }
        (Wide(quotient), remainder >> shift)
    }

    /// `self ÷ divisor` and what's left, for a divisor above 0: Knuth's algorithm D on 64-bit limbs, each limb of the
    /// quotient guessed through the divisor's top limb's reciprocal, so no `u128` is divided but one, once.
    #[must_use]
    pub fn divide_wide(self, divisor: u128) -> (Wide, u128) {
        let shift = divisor.leading_zeros() % 64;
        let normal = divisor << shift;
        // The number shifted with it into five limbs.
        let limbs = self.0;
        let mut number = [0u64; 5];
        for (index, &limb) in limbs.iter().enumerate() {
            number[index] |= limb << shift;
            if shift > 0 {
                number[index + 1] |= limb >> (64 - shift);
            }
        }
        let mut quotient = [0u64; 4];
        if divisor >> 64 == 0 {
            let divisor = normal as u64;
            let reciprocal = reciprocal_of(divisor);
            let mut remainder = number[4];
            for index in (0..4).rev() {
                if remainder == 0 && number[index] == 0 {
                    continue;
                }
                let (digit, rest) = divide_two_by_one(remainder, number[index], divisor, reciprocal);
                quotient[index] = digit;
                remainder = rest;
            }
            return (Wide(quotient), u128::from(remainder >> shift));
        }
        let (top, low) = ((normal >> 64) as u64, normal as u64);
        let reciprocal = reciprocal_of(top);
        for place in (0..3).rev() {
            let (high, middle) = (number[place + 2], number[place + 1]);
            // The guess, at most two too big, from the top two limbs over the divisor's top limb.
            let (mut guess, mut rest) = if high >= top {
                let guess = u64::MAX;
                (guess, ((u128::from(high) << 64) | u128::from(middle)) - u128::from(guess) * u128::from(top))
            } else {
                let (guess, rest) = divide_two_by_one(high, middle, top, reciprocal);
                (guess, u128::from(rest))
            };
            while rest >> 64 == 0 && u128::from(guess) * u128::from(low) > ((rest << 64) | u128::from(number[place])) {
                guess -= 1;
                rest += u128::from(top);
            }
            // The guess times the divisor taken from the three limbs it's under.
            let below = u128::from(guess) * u128::from(low);
            let above = u128::from(guess) * u128::from(top) + (below >> 64);
            let (first, borrow_first) = number[place].overflowing_sub(below as u64);
            let (second, borrow_a) = number[place + 1].overflowing_sub(above as u64);
            let (second, borrow_b) = second.overflowing_sub(u64::from(borrow_first));
            let taken = (above >> 64) + u128::from(borrow_a) + u128::from(borrow_b);
            let short = u128::from(number[place + 2]) < taken;
            let third = u128::from(number[place + 2]).wrapping_sub(taken) as u64;
            let (mut first, mut second, mut third) = (first, second, third);
            if short {
                // One too many: the divisor is added back.
                guess -= 1;
                let (sum, carry_first) = first.overflowing_add(low);
                let (sum_second, carry_a) = second.overflowing_add(top);
                let (sum_second, carry_b) = sum_second.overflowing_add(u64::from(carry_first));
                first = sum;
                second = sum_second;
                third = third.wrapping_add(u64::from(carry_a) + u64::from(carry_b));
            }
            number[place] = first;
            number[place + 1] = second;
            number[place + 2] = third;
            quotient[place] = guess;
        }
        let remainder = ((u128::from(number[1]) << 64) | u128::from(number[0])) >> shift;
        (Wide(quotient), remainder)
    }

    /// `self ÷ 10^power` and what's left, for a power up to 38, whose remainder fits a `u128`.
    #[must_use]
    pub fn divide_ten_to(self, power: u32) -> (Wide, u128) {
        let mut value = self;
        let mut remainder = 0u128;
        let mut scale = 1u128;
        let mut left = power;
        while left > 0 {
            let step = left.min(19);
            let (quotient, part) = value.divide_small_power(step);
            remainder += u128::from(part) * scale;
            // Past the last step the scale isn't used again, so a power over 38 mustn't overflow it there.
            scale = scale.saturating_mul(u128::from(POWERS[step as usize].0[0]));
            value = quotient;
            left -= step;
        }
        (value, remainder)
    }

    /// Its limbs, least significant first, with no zeros at the top.
    #[must_use]
    pub fn limbs(&self) -> &[u64] {
        let length = 4 - self.0.iter().rev().take_while(|&&limb| limb == 0).count();
        self.0.get(..length).unwrap_or(&[])
    }

    /// `self ÷ 10^power`, for a power up to 19, rounded to the nearest, a tie to even.
    #[must_use]
    pub fn rounded_off(self, power: u32) -> Wide {
        if power == 0 {
            return self;
        }
        let (quotient, rest) = self.divide_small_power(power);
        // Below 10^19, twice a remainder can pass 64 bits.
        let (twice, whole) = (u128::from(rest) * 2, u128::from(POWERS[power as usize].0[0]));
        if twice > whole || (twice == whole && quotient.0[0] & 1 == 1) {
            // At most a tenth of what 256 bits hold, so one more fits.
            return quotient.plus(Wide([1, 0, 0, 0])).unwrap_or(quotient);
        }
        quotient
    }

    /// Whether it's 10^34 or more.
    #[must_use]
    pub fn is_past_small(&self) -> bool {
        self.compare(POWERS[34]) != Ordering::Less
    }

    /// How many decimal digits it has; 0 for zero.
    #[must_use]
    pub fn digits(self) -> u32 {
        let bits = 256 - self.leading_zeros();
        // log10(2) is a little over 0.30103, so this is the count or one less.
        let estimate = (bits * 30_103 / 100_000) as usize;
        match POWERS.get(estimate) {
            Some(&power) if self.compare(power) != Ordering::Less => estimate as u32 + 1,
            _ => estimate as u32,
        }
    }

    fn leading_zeros(self) -> u32 {
        let mut zeros = 0;
        for &limb in self.0.iter().rev() {
            if limb != 0 {
                return zeros + limb.leading_zeros();
            }
            zeros += 64;
        }
        zeros
    }

    #[must_use]
    pub fn compare(self, other: Wide) -> Ordering {
        self.0.iter().rev().cmp(other.0.iter().rev())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dividing by a `u128` gives what `Big`'s long division gives, for one- and two-limb divisors.
    #[test]
    fn a_reciprocal_is_the_one_division_gives() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let edges =
            (0..64).flat_map(|bit| [1u64 << bit, (1 << bit) - 1, !(1 << bit)]).chain((0..512).map(|nine| nine << 55));
        let random = (0..2_000_000).map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        });
        for value in edges.chain(random) {
            let divisor = value | 1 << 63;
            assert_eq!(reciprocal_of(divisor), (u128::MAX / u128::from(divisor) - (1 << 64)) as u64, "{divisor}");
        }
    }

    #[test]
    fn dividing_by_a_u128_agrees_with_big_division() {
        use crate::big::Big;
        let as_big = |value: Wide| {
            value.0.iter().rev().fold(Big::zero(), |total, &limb| total.shift_left(64).add(&Big::from_u64(limb)))
        };
        let mut seed = 7u64;
        let mut next = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            seed >> (seed % 60)
        };
        for _ in 0..20_000 {
            let value = Wide([next(), next(), next(), next()]);
            let divisor = (u128::from(next()) << (next() % 64)) | u128::from(next()) | 1;
            let (quotient, remainder) = value.divide_wide(divisor);
            let Some((expected_quotient, expected_remainder)) =
                as_big(value).divide_truncating(&Big::from_u128(divisor))
            else {
                panic!("dividing by {divisor}");
            };
            assert_eq!(as_big(quotient), expected_quotient, "{value:?} / {divisor}");
            assert_eq!(Big::from_u128(remainder), expected_remainder, "{value:?} % {divisor}");
        }
    }

    /// Dividing through a power of ten's reciprocal gives what dividing a `u128` gives, limb by limb.
    #[test]
    fn dividing_by_a_power_of_ten_agrees_with_plain_division() {
        let mut seed = 99u64;
        for _ in 0..20_000 {
            let mut limbs = [0u64; 4];
            for limb in &mut limbs {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                *limb = seed >> (seed % 50);
            }
            let value = Wide(limbs);
            for power in 1..20u32 {
                let by = 10u64.pow(power);
                let mut expected = [0u64; 4];
                let mut rest = 0u128;
                for (slot, &limb) in expected.iter_mut().zip(&value.0).rev() {
                    let current = (rest << 64) | u128::from(limb);
                    *slot = (current / u128::from(by)) as u64;
                    rest = current % u128::from(by);
                }
                assert_eq!(value.divide_small_power(power), (Wide(expected), rest as u64), "{value:?} / 10^{power}");
            }
        }
    }

    #[test]
    fn wide_whole_numbers_agree_with_u128_maths() {
        let a = 9_999_999_999_999_999_999_999_999_999_999_999u128;
        let product = Wide::product(a, a);
        assert_eq!(product.digits(), 68);
        let (quotient, remainder) = product.divide_ten_to(34);
        assert_eq!(quotient.to_u128(), Some(a - 1));
        assert_eq!(remainder, 1);
        assert_eq!(Wide::from_u128(0).digits(), 0);
        assert_eq!(Wide::from_u128(9).digits(), 1);
        assert_eq!(Wide::from_u128(10).digits(), 2);
        let scaled = Wide::from_u128(123).times_ten_to(40).unwrap_or_default();
        assert_eq!(scaled.digits(), 43);
        assert_eq!(scaled.plus(Wide::from_u128(7)).map(|sum| sum.divide_ten_to(40)), Some((Wide::from_u128(123), 7)));
        let ten_to_40 = Wide::from_u128(1).times_ten_to(40).unwrap_or_default();
        assert_eq!(ten_to_40.minus(Wide::from_u128(1)).digits(), 40);
        assert_eq!(ten_to_40.digits(), 41);
    }
}
