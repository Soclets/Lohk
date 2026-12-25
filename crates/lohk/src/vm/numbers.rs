//! Running operations and conversions on exact numbers (D116, D126, D127) and whole ones of any size (D243), all
//! kept out of the run loop. Each makes a new number: the ones it reads are never changed. Work and memory are
//! counted before anything big is worked out, so a script can't freeze or flood its host with one (D14).

use std::cmp::Ordering;

use super::heap::{Heap, Number, NumberRef};
use super::machine::Stop;
use super::show::{compare_numbers, number_text};
use super::whole::Whole;
use crate::big::Big;
use crate::check::tree::{NumberConversion, NumberHow, NumberType, Rounding};
use crate::compile::bytecode::{Register, number_operation as op};
use crate::decimal::{Decimal, Exact, NumberError, SmallDecimal};
use crate::number::text_to_int;

/// What an operation gives: a number, or a `Bool` for a comparison.
enum Answer {
    Number(Number),
    Bool(bool),
}

fn internal(detail: &str) -> Stop {
    Stop::Internal(detail.to_owned())
}

fn failed(what: &str, when: String, why: &str) -> Stop {
    Stop::CheckFailed { what: what.to_owned(), when: Some(when), why: Some(why.to_owned()) }
}

/// How many 32-bit pieces a number has, for counting work: a small `Decimal`'s with its exponent's zeros, which lining it up
/// with a grown one can write out.
fn pieces(number: NumberRef<'_>) -> u64 {
    let zeros = match number {
        NumberRef::Decimal(value) => u64::from(value.exponent.unsigned_abs()) / 9,
        _ => 0,
    };
    (number.size() as u64 / 4).max(1) + zeros
}

/// trace: D14. Counts work about to be done, refused before it starts when the steps left can't pay for it.
fn afford(heap: &mut Heap, work: u64) -> Result<(), Stop> {
    if work > heap.work_allowance.saturating_sub(heap.work) {
        return Err(Stop::OutOfSteps);
    }
    heap.work = heap.work.saturating_add(work);
    Ok(())
}

/// trace: D18, D127. What a stop on a decimal says.
fn decimal_stop(error: NumberError, when: String) -> Stop {
    match error {
        NumberError::ByZero => failed("this divides by zero", when, "dividing by zero has no answer."),
        // Every size fits (D254), so nothing gives this.
        NumberError::TooBig => internal("an exact number that's too big"),
        NumberError::Negative => failed(
            "a negative number has no square root",
            when,
            "the square root of a negative number isn't a real number.",
        ),
    }
}

/// Runs a `NumberOperation`, giving the slot of what it makes: a new number's handle, or a `Bool`.
///
/// # Errors
///
/// A failed check, the memory cap or the step budget being reached, or a bug in Lohk.
#[inline(never)]
pub fn operation(code: u8, registers: &[u64], left: Register, right: Register, heap: &mut Heap) -> Result<u64, Stop> {
    if let Some(slot) = decimal_operation(code, registers, left, right, heap)? {
        return Ok(slot);
    }
    if let Some(slot) = other_quick(code, registers, left, right, heap)? {
        return Ok(slot);
    }
    match worked_out(code, registers, left, right, heap)? {
        Answer::Bool(flag) => Ok(u64::from(flag)),
        Answer::Number(number) => {
            heap.work = heap.work.saturating_add((number.size() as u64 / 4).max(1));
            heap.new_number(number).map_err(Stop::from)
        }
    }
}

/// How many times a power's number is squared and multiplied, at most.
fn power_rounds(times: u64) -> u64 {
    u64::from(u64::BITS - times.leading_zeros()) + 1
}

/// What each round of `quick_power` costs. It only gives answers that fit 1,024 bits, in 32 pieces, so this covers any of them,
/// and how many digits one has needn't be worked out, which takes as long as the power.
const QUICK_POWER_WORK: u64 = 8192;

/// What working out a power takes: a few dozen digits past the 34, or to its units when it grows (D254), so many digits as
/// many times as the power has bits. Refused before it starts when what it gives couldn't fit.
fn power_work(digits: u64, power: i64, heap: &Heap) -> Result<u64, Stop> {
    let pieces = digits / 9;
    if pieces.saturating_mul(4) > heap.room_left() as u64 {
        let cap = heap.room_left();
        return Err(Stop::OutOfMemory { needed: cap.saturating_add(1), in_use: 0, cap });
    }
    let rounds = power_rounds(power.unsigned_abs().min(u64::from(u32::MAX)));
    Ok(4096u64.saturating_add(pieces.saturating_pow(2).saturating_mul(4)).saturating_mul(rounds))
}

/// What an operation on two numbers that haven't grown costs: each is four pieces at most, and each operation at most those
/// multiplied, with the answer's.
const SMALL_WORK: u64 = 20;

/// trace: D116, Building rule 5. `+`, `-`, `*` or `/` on two exact numbers that haven't grown, the commonest exact maths in
/// a script, done as `worked_out` and `two` do them, with the same answer, but each number looked at once. Nothing, for the
/// ways after it, for anything else, for an answer that grows (D254), and for what stops the script, so that it stops with
/// its message.
#[inline]
fn decimal_operation(
    code: u8,
    registers: &[u64],
    left: Register,
    right: Register,
    heap: &mut Heap,
) -> Result<Option<u64>, Stop> {
    if !(op::TYPE + op::ADD..=op::TYPE + op::DIVIDE).contains(&code) {
        return Ok(None);
    }
    let number = |register: Register| match heap.number(registers.get(usize::from(register)).copied()?) {
        Ok(NumberRef::Decimal(value)) => Some(value),
        _ => None,
    };
    let (Some(first), Some(second)) = (number(left), number(right)) else { return Ok(None) };
    let answer = match code - op::TYPE {
        op::ADD => first.add(&second),
        op::SUBTRACT => first.subtract(&second),
        op::MULTIPLY => {
            if first.product_may_grow(&second)
                && let Some(slot) = multiply_growing(&first, &second, heap)?
            {
                return Ok(Some(slot));
            }
            first.multiply(&second)
        }
        _ => first.divide(&second),
    };
    let Ok(answer) = answer else { return Ok(None) };
    if answer.is_past_point() {
        return Ok(None);
    }
    afford(heap, SMALL_WORK)?;
    heap.new_number(Number::Decimal(answer)).map(Some).map_err(Stop::from)
}

/// trace: D254, Building rule 5. A product that's grown past 34 digits, when it has: its magnitude rounded to a whole number
/// with nothing allocated, and put where a number freed earlier was.
fn multiply_growing(first: &SmallDecimal, second: &SmallDecimal, heap: &mut Heap) -> Result<Option<u64>, Stop> {
    let Some(product) = first.multiply_growing(second) else { return Ok(None) };
    afford(heap, SMALL_WORK)?;
    heap.new_grown(first.negative != second.negative, product.limbs()).map(Some).map_err(Stop::from)
}

/// trace: D254, Building rule 5. The rest of the quick ways: an exact number and an `Int`, and a power of 1 or more.
fn other_quick(
    code: u8,
    registers: &[u64],
    left: Register,
    right: Register,
    heap: &mut Heap,
) -> Result<Option<u64>, Stop> {
    let slot = |register: Register| registers.get(usize::from(register)).copied();
    if code == op::TYPE + op::POWER {
        let (Some(base), Some(power)) = (slot(left), slot(right)) else { return Ok(None) };
        return quick_power(base, power, heap);
    }
    let Some(answer) = with_int(code, slot(left), slot(right), heap) else {
        let Some(scale) = Scale::of(code, slot(left), slot(right), heap) else { return Ok(None) };
        let Ok(NumberRef::Grown(value)) = heap.number(slot(left).unwrap_or_default()) else { return Ok(None) };
        let mut value = value.clone();
        afford(heap, scale.work)?;
        scale.change(&mut value);
        heap.work = heap.work.saturating_add(value.size() as u64 / 4);
        return heap.new_number(Number::Grown(value)).map(Some).map_err(Stop::from);
    };
    afford(heap, SMALL_WORK)?;
    heap.new_number(Number::Decimal(answer)).map(Some).map_err(Stop::from)
}

/// trace: D254, Building rule 5. A grown number times, or over, an exact number or an `Int` small enough that its digits are
/// only gone through once each way, where they are, and that surely leaves it grown.
#[derive(Clone, Copy)]
struct Scale {
    by: u64,
    over: u64,
    negative: bool,
    /// What it costs, as `worked_out` counts it.
    work: u64,
}

impl Scale {
    #[inline(never)]
    fn of(code: u8, left: Option<u64>, right: Option<u64>, heap: &Heap) -> Option<Scale> {
        let divide = match (code & !op::INT_RIGHT).checked_sub(op::TYPE)? {
            op::MULTIPLY => false,
            op::DIVIDE => true,
            _ => return None,
        };
        let Ok(first @ NumberRef::Grown(grown)) = heap.number(left?) else { return None };
        let (second, second_pieces, second_size) = if code & op::INT_RIGHT == 0 {
            let Ok(second @ NumberRef::Decimal(small)) = heap.number(right?) else { return None };
            (small, pieces(second), second.size())
        } else {
            let Whole::Slot(second) = heap.whole(right?) else { return None };
            let small = SmallDecimal::from_int(second);
            (small, 1, NumberRef::Decimal(small).size())
        };
        // Past the room left, it's refused by the way after this one.
        if first.size().saturating_add(second_size) > heap.room_left() {
            return None;
        }
        let (by, over) = crate::decimal::grown_scale(grown, &second, divide)?;
        Some(Scale { by, over, negative: second.negative, work: pieces(first).saturating_mul(second_pieces) })
    }

    fn change(self, value: &mut crate::big::Big) {
        value.scale_in_place(self.by, self.over);
        if self.negative {
            value.negate();
        }
    }
}

/// `+`, `-`, `*` or `/` on an exact number that hasn't grown and an `Int`, when the answer doesn't grow.
fn with_int(code: u8, left: Option<u64>, right: Option<u64>, heap: &Heap) -> Option<SmallDecimal> {
    if !(op::INT_RIGHT + op::TYPE + op::ADD..=op::INT_RIGHT + op::TYPE + op::DIVIDE).contains(&code) {
        return None;
    }
    let (Ok(NumberRef::Decimal(first)), Whole::Slot(second)) = (heap.number(left?), heap.whole(right?)) else {
        return None;
    };
    let second = SmallDecimal::from_int(second);
    let answer = match code - op::INT_RIGHT - op::TYPE {
        op::ADD => first.add(&second),
        op::SUBTRACT => first.subtract(&second),
        op::MULTIPLY => first.multiply(&second),
        _ => first.divide(&second),
    };
    answer.ok().filter(|answer| !answer.is_past_point())
}

/// `**` on an exact number that hasn't grown, for a power of 1 or more.
#[inline(never)]
fn quick_power(base: u64, power: u64, heap: &mut Heap) -> Result<Option<u64>, Stop> {
    let (Ok(NumberRef::Decimal(base)), Whole::Slot(power @ 1..)) = (heap.number(base), heap.whole(power)) else {
        return Ok(None);
    };
    let times = power.unsigned_abs();
    if let Some(limbs) = base.power_growing(times) {
        afford(heap, QUICK_POWER_WORK * power_rounds(times))?;
        heap.work = heap.work.saturating_add(limbs.as_slice().len() as u64 * 2);
        let negative = base.negative && times % 2 == 1;
        return heap.new_grown(negative, limbs.as_slice()).map(Some).map_err(Stop::from);
    }
    let Some(answer) = base.power_quickly(times) else { return Ok(None) };
    afford(heap, QUICK_POWER_WORK * power_rounds(times))?;
    heap.new_number(Number::Decimal(answer)).map(Some).map_err(Stop::from)
}

/// `quick`'s answer to a change in place: the small operations, with the number put where the old one was.
#[inline]
fn small_change(
    code: u8,
    registers: &[u64],
    target: Register,
    right: Register,
    heap: &mut Heap,
) -> Result<Option<Number>, Stop> {
    let slot = |register: Register| registers.get(usize::from(register)).copied();
    let answer = if code & op::INT_RIGHT == 0 {
        if !(op::TYPE + op::ADD..=op::TYPE + op::DIVIDE).contains(&code) {
            return Ok(None);
        }
        let number = |slot: u64| match heap.number(slot) {
            Ok(NumberRef::Decimal(value)) => Some(value),
            _ => None,
        };
        let (Some(first), Some(second)) = (slot(target).and_then(number), slot(right).and_then(number)) else {
            return Ok(None);
        };
        let answer = match code - op::TYPE {
            op::ADD => first.add(&second),
            op::SUBTRACT => first.subtract(&second),
            op::MULTIPLY => first.multiply(&second),
            _ => first.divide(&second),
        };
        answer.ok().filter(|answer| !answer.is_past_point())
    } else {
        with_int(code, slot(target), slot(right), heap)
    };
    let Some(answer) = answer else { return Ok(None) };
    afford(heap, SMALL_WORK)?;
    Ok(Some(Number::Decimal(answer)))
}

/// A slot's whole number as an exact one, whatever its size (D115, D254).
fn whole_as_decimal(slot: u64, heap: &Heap) -> Number {
    match heap.whole(slot) {
        Whole::Slot(whole) => Decimal::from_int(whole),
        Whole::Kept(whole) => Decimal::from_big(whole),
    }
    .into()
}

/// A power as 64 bits hold it. Of one past them, only its sign and whether it's odd still matter: every number but
/// 0, 1 and -1 is past any limit when raised to it.
fn exponent(slot: u64, heap: &Heap) -> i64 {
    match heap.whole(slot) {
        Whole::Slot(power) => power,
        Whole::Kept(power) => {
            let most = i64::MAX - i64::from(!power.is_odd());
            if power.is_negative() { -most } else { most }
        }
    }
}

/// trace: D15, Building rule 5. Runs a `NumberUpdate`: `target = target op right`, giving the target's slot after.
/// The answer takes the old number's place when nothing else holds it.
///
/// # Errors
///
/// As [`operation`].
#[inline(never)]
pub fn update(code: u8, registers: &[u64], target: Register, right: Register, heap: &mut Heap) -> Result<u64, Stop> {
    let slot = |register: Register| {
        registers.get(usize::from(register)).copied().ok_or_else(|| internal("a register outside its frame"))
    };
    let target_slot = slot(target)?;
    let answer = if let Some(answer) = small_change(code, registers, target, right, heap)? {
        Answer::Number(answer)
    } else {
        if heap.has_one_holder(target_slot)
            && let Some(scale) = Scale::of(code, Some(target_slot), Some(slot(right)?), heap)
        {
            afford(heap, scale.work)?;
            if heap.change_grown(target_slot, |value| scale.change(value)).map_err(Stop::from)? {
                let size = heap.number(target_slot).map_or(0, NumberRef::size);
                heap.work = heap.work.saturating_add(size as u64 / 4);
                return Ok(target_slot);
            }
        }
        worked_out(code, registers, target, right, heap)?
    };
    match answer {
        Answer::Bool(_) => Err(internal("a comparison as a change")),
        Answer::Number(number) => {
            if !matches!(number, Number::Decimal(_)) {
                heap.work = heap.work.saturating_add((number.size() as u64 / 4).max(1));
            }
            match heap.replace_number(target_slot, number).map_err(Stop::from)? {
                None => Ok(target_slot),
                Some(number) => {
                    let made = heap.new_number(number).map_err(Stop::from)?;
                    heap.release(target_slot, &[]);
                    Ok(made)
                }
            }
        }
    }
}

/// Works out a `NumberOperation`'s answer, paying for the work first.
fn worked_out(code: u8, registers: &[u64], left: Register, right: Register, heap: &mut Heap) -> Result<Answer, Stop> {
    let slot = |register: Register| {
        registers.get(usize::from(register)).copied().ok_or_else(|| internal("a register outside its frame"))
    };
    let int_right = code & op::INT_RIGHT != 0;
    let operation = (code & !op::INT_RIGHT) % op::TYPE;
    let size =
        |register: Register| -> u64 { slot(register).ok().and_then(|slot| heap.number(slot).ok()).map_or(1, pieces) };
    let left_size = size(left);
    // What each takes at most, paid before it starts: a sum is as long as its numbers, and a product, a quotient or a
    // remainder their lengths multiplied.
    let work = match operation {
        op::NEGATE | op::ABS => left_size,
        op::SQRT => left_size.saturating_pow(2).max(64),
        op::POWER => {
            let power = exponent(slot(right)?, heap);
            let base = heap.number(slot(left)?).map_err(Stop::from)?.decimal().unwrap_or_default();
            power_work(base.power_digits(power), power, heap)?
        }
        _ => {
            let right_size = if int_right { 1 } else { size(right) };
            let sum = matches!(operation, op::ADD | op::SUBTRACT | op::EQUAL..=op::AT_MOST | op::MIN | op::MAX);
            if sum { left_size.saturating_add(right_size) } else { left_size.saturating_mul(right_size) }
        }
    };
    afford(heap, work)?;
    let heap: &Heap = heap;
    let number = |register: Register| heap.number(slot(register)?).map_err(Stop::from);
    let first = number(left)?;
    let room = heap.room_left();
    Ok(match operation {
        op::NEGATE | op::ABS | op::SQRT => one(operation, first)?,
        op::POWER => power(first, exponent(slot(right)?, heap), room)?,
        op::CLAMP | op::LERP => {
            let (second, third) = (number(right)?, number(right.wrapping_add(1))?);
            three(operation, first, second, third)?
        }
        _ if int_right => {
            let whole = whole_as_decimal(slot(right)?, heap);
            two(operation, first, whole.as_ref(), room)?
        }
        _ => two(operation, first, number(right)?, room)?,
    })
}

/// The exact number an operation is on.
fn exact(value: NumberRef<'_>) -> Result<Decimal, Stop> {
    value.decimal().ok_or_else(|| internal("a number operation its type doesn't take"))
}

/// An operation on one number.
fn one(operation: u8, value: NumberRef<'_>) -> Result<Answer, Stop> {
    let when = || format!("`sqrt({})`", number_text(value));
    let number = exact(value)?;
    Ok(Answer::Number(Number::from(match operation {
        op::NEGATE => number.negated(),
        op::ABS => number.abs(),
        op::SQRT => number.square_root().map_err(|error| decimal_stop(error, when()))?,
        _ => return Err(internal("a number operation its type doesn't take")),
    })))
}

/// trace: D108, D127. A number to a whole power, with the memory it needs counted first.
fn power(base: NumberRef<'_>, power: i64, room: usize) -> Result<Answer, Stop> {
    let when = || format!("`{} ** {power}`", number_text(base));
    let too_much = || Stop::OutOfMemory { needed: room.saturating_add(1), in_use: 0, cap: room };
    Ok(Answer::Number(match base {
        NumberRef::Huge(value) => {
            if power < 0 {
                return Err(failed(
                    "this raises a whole number to a negative power",
                    when(),
                    "a whole number's power is 0 or more, since a negative one gives a fraction.",
                ));
            }
            let times = power.unsigned_abs();
            // 0, 1 or -1: at most one bit of magnitude.
            let is_small = value.bits() <= 1;
            if !is_small && value.bits().saturating_mul(times) / 8 > room as u64 {
                return Err(too_much());
            }
            Number::Huge(if is_small && times > 2 { value.power(2 - (times % 2)) } else { value.power(times) })
        }
        _ => exact(base)?.power(power).map_err(|error| decimal_stop(error, when()))?.into(),
    }))
}

/// trace: D127. An operation on two numbers of one type.
fn two(operation: u8, left: NumberRef<'_>, right: NumberRef<'_>, room: usize) -> Result<Answer, Stop> {
    let symbol = match operation {
        op::ADD => "+",
        op::SUBTRACT => "-",
        op::MULTIPLY => "*",
        op::DIVIDE => "/",
        op::DIVIDE_FLOOR => "div.floor",
        op::DIVIDE_TRUNC => "div.trunc",
        op::REMAINDER_FLOOR => "rem.floor",
        op::REMAINDER_TRUNC => "rem.trunc",
        _ => "",
    };
    let when = || format!("`{} {symbol} {}`", number_text(left), number_text(right));
    if let op::EQUAL..=op::AT_MOST | op::MIN | op::MAX = operation {
        let order = compare_numbers(left, right).ok_or_else(|| internal("two numbers of different types compared"))?;
        return Ok(match operation {
            op::EQUAL => Answer::Bool(order == Ordering::Equal),
            op::NOT_EQUAL => Answer::Bool(order != Ordering::Equal),
            op::LESS => Answer::Bool(order == Ordering::Less),
            op::AT_MOST => Answer::Bool(order != Ordering::Greater),
            // `min` and `max` give the first of two equal values, as they do for `Int`s.
            op::MIN => Answer::Number(if order == Ordering::Greater { right.to_number() } else { left.to_number() }),
            _ => Answer::Number(if order == Ordering::Less { right.to_number() } else { left.to_number() }),
        });
    }
    if operation == op::MULTIPLY && left.size().saturating_add(right.size()) > room {
        return Err(Stop::OutOfMemory { needed: left.size().saturating_add(right.size()), in_use: 0, cap: room });
    }
    let floor = matches!(operation, op::DIVIDE_FLOOR | op::REMAINDER_FLOOR);
    let remainder = matches!(operation, op::REMAINDER_FLOOR | op::REMAINDER_TRUNC);
    let by_zero = || failed("this divides by zero", when(), "dividing by zero has no answer.");
    Ok(Answer::Number(match (left, right) {
        (NumberRef::Huge(left), NumberRef::Huge(right)) => Number::Huge(match operation {
            op::ADD => left.add(right),
            op::SUBTRACT => left.subtract(right),
            op::MULTIPLY => left.multiply(right),
            op::DIVIDE => {
                let (quotient, rest) = left.divide_truncating(right).ok_or_else(by_zero)?;
                if !rest.is_zero() {
                    // trace: Unio D70
                    return Err(failed(
                        "this division leaves a remainder",
                        when(),
                        "`/` on integers gives the exact answer or stops; `div.floor` and `div.trunc` say how to round.",
                    ));
                }
                quotient
            }
            _ => {
                let divided = if floor { left.divide_floor(right) } else { left.divide_truncating(right) };
                let (quotient, rest) = divided.ok_or_else(by_zero)?;
                if remainder { rest } else { quotient }
            }
        }),
        (NumberRef::Decimal(_) | NumberRef::Grown(_), NumberRef::Decimal(_) | NumberRef::Grown(_)) => {
            let stop = |error| decimal_stop(error, when());
            let (left, right) = (exact(left)?, exact(right)?);
            Number::from(match operation {
                op::ADD => left.add(&right),
                op::SUBTRACT => left.subtract(&right),
                op::MULTIPLY => left.multiply(&right),
                op::DIVIDE => left.divide(&right).map_err(stop)?,
                _ => {
                    let (quotient, rest) = left.divide_int(&right, floor).map_err(stop)?;
                    if remainder { rest } else { quotient }
                }
            })
        }
        _ => return Err(internal("two numbers of different types in one operation")),
    }))
}

/// trace: D272. What's wrong with a `clamp` whose ends are the wrong way round, as it's written.
pub(crate) fn crossed_clamp(low: &str, high: &str) -> String {
    format!("`clamp` can't fit anything between `low: {low}` and `high: {high}`")
}

/// Why a `clamp` needs its ends in order (D272).
pub(crate) const CROSSED: &str = "`low:` has to be at most `high:`, so that some number fits.";

/// trace: D272. The failed check of a `clamp` with its ends the wrong way round, given its three numbers.
pub(super) fn crossed_stop([value, low, high]: &[String; 3]) -> Stop {
    failed(&crossed_clamp(low, high), format!("`clamp({value}, low: {low}, high: {high})`"), CROSSED)
}

/// `clamp` and `lerp` (D107, D114, D127).
fn three(operation: u8, first: NumberRef<'_>, second: NumberRef<'_>, third: NumberRef<'_>) -> Result<Answer, Stop> {
    if operation == op::LERP {
        return Ok(Answer::Number(exact(first)?.lerp(&exact(second)?, &exact(third)?).into()));
    }
    let order = |a: NumberRef<'_>, b: NumberRef<'_>| {
        compare_numbers(a, b).ok_or_else(|| internal("numbers of different types"))
    };
    if order(second, third)? == Ordering::Greater {
        return Err(crossed_stop(&[first, second, third].map(number_text)));
    }
    let clamped = if order(first, second)? == Ordering::Less {
        second
    } else if order(first, third)? == Ordering::Greater {
        third
    } else {
        first
    };
    Ok(Answer::Number(clamped.to_number()))
}

/// What a `ConvertNumber` gives: the slot it makes, or the failure it fails with.
pub enum Converted {
    Slot(u64),
    Failed(u32),
}

/// trace: D115, D116, D126. Runs a `ConvertNumber`.
///
/// # Errors
///
/// The memory cap, or a bug in Lohk.
pub fn convert(conversion: NumberConversion, failure: u16, slot: u64, heap: &mut Heap) -> Result<Converted, Stop> {
    let fail = Ok(Converted::Failed(u32::from(failure)));
    // An `Int` becomes an exact number as it stands, so it's made straight away.
    if conversion.from == NumberType::Int && conversion.to == NumberType::Decimal {
        let made = whole_as_decimal(slot, heap);
        heap.work = heap.work.saturating_add((made.size() as u64 / 4).max(1));
        return heap.new_number(made).map(Converted::Slot).map_err(Stop::from);
    }
    if !matches!(conversion.from, NumberType::Int | NumberType::BinRat | NumberType::Text) {
        let size = heap.number(slot).map_or(1, pieces);
        afford(heap, size.saturating_pow(2))?;
    }
    let value = match conversion.from {
        NumberType::Int => Exact::from_big(heap.whole_big(slot)),
        NumberType::BinRat => match conversion.how {
            NumberHow::Shown => Decimal::from_bin_rat_shown(f64::from_bits(slot)),
            _ => Decimal::from_bin_rat_nearest(f64::from_bits(slot)),
        }
        .exact(),
        NumberType::Text => {
            // Reading digits into an integer is quadratic in how many there are.
            let length = heap.text(slot).map_err(Stop::from)?.len() as u64;
            afford(heap, (length / 8).saturating_add(1).saturating_pow(2))?;
            match Exact::from_text(heap.text(slot).map_err(Stop::from)?) {
                Some(read) => read,
                None => return fail,
            }
        }
        NumberType::Decimal => heap.number(slot).map_err(Stop::from)?.exact(),
    };
    heap.work = heap.work.saturating_add((value.coefficient.size() as u64 / 4).max(1));
    let whole = |rounding: Option<Rounding>| value.to_int(rounding.unwrap_or(Rounding::Trunc));
    let rounding = match conversion.how {
        NumberHow::Round(rounding) => Some(rounding),
        _ => None,
    };
    let made = match conversion.to {
        NumberType::Int => {
            // trace: D243. A whole number of any size holds it.
            return heap.keep_whole(whole(rounding)).map(Converted::Slot).map_err(Stop::from);
        }
        NumberType::BinRat => {
            let bin_rat = value.to_bin_rat();
            return Ok(if bin_rat.is_finite() {
                Converted::Slot(bin_rat.to_bits())
            } else {
                Converted::Failed(u32::from(failure))
            });
        }
        NumberType::Text => return Err(internal("a number conversion to text")),
        NumberType::Decimal => Number::from(Decimal::from(value)),
    };
    heap.new_number(made).map(Converted::Slot).map_err(Stop::from)
}

/// An integer of any size read from text, as `be.Int` reads one (Unio D95, D143).
fn read_int(text: &str) -> Option<Big> {
    if let Some(small) = text_to_int(text) {
        return Some(Big::from_i64(small));
    }
    let trimmed = text.trim_matches(|character| character == ' ' || character == '\t');
    let (negative, digits) = match trimmed.as_bytes().first() {
        Some(b'-') => (true, trimmed.get(1..)?),
        Some(b'+') => (false, trimmed.get(1..)?),
        _ => (false, trimmed),
    };
    if digits.is_empty() || !digits.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let value = Big::parse(digits)?;
    Some(if negative { value.negated() } else { value })
}

/// A decimal shown to `places` digits after its point, rounded to the nearest, a tie away from zero, with no minus
/// on zero (D94, D125).
#[must_use]
pub fn with_places(number: NumberRef<'_>, places: u8) -> String {
    number.exact().with_places(places)
}

// ---- whole numbers of any size (D243) ----

/// Runs `work` with the whole numbers two slots hold.
fn with_wholes<T>(left: u64, right: u64, heap: &Heap, work: impl FnOnce(&Big, &Big) -> T) -> T {
    let (small_left, small_right);
    let left = match heap.whole(left) {
        Whole::Kept(left) => left,
        Whole::Slot(left) => {
            small_left = Big::from_i64(left);
            &small_left
        }
    };
    let right = match heap.whole(right) {
        Whole::Kept(right) => right,
        Whole::Slot(right) => {
            small_right = Big::from_i64(right);
            &small_right
        }
    };
    work(left, right)
}

/// How many 32-bit pieces a slot's whole number has, for counting work.
fn whole_pieces(slot: u64, heap: &Heap) -> u64 {
    match heap.whole(slot) {
        Whole::Slot(_) => 1,
        Whole::Kept(value) => pieces(NumberRef::Huge(value)),
    }
}

/// Counts what a whole number made just now takes, and gives its slot.
fn kept(value: Big, heap: &mut Heap) -> Result<u64, Stop> {
    heap.work = heap.work.saturating_add((value.size() as u64 / 4).max(1));
    heap.keep_whole(value).map_err(Stop::from)
}

/// An operation on two slots' whole numbers, giving the slot of what it makes, or a `Bool`.
///
/// # Errors
///
/// As [`operation`].
pub fn whole_operation(operation: u8, left: u64, right: u64, heap: &mut Heap) -> Result<u64, Stop> {
    // Adding and comparing go through both numbers once, and the rest through one for each piece of the other at most.
    let (left_pieces, right_pieces) = (whole_pieces(left, heap), whole_pieces(right, heap));
    let once = matches!(operation, op::ADD | op::SUBTRACT | op::EQUAL..=op::AT_MOST);
    let work = if once { left_pieces.saturating_add(right_pieces) } else { left_pieces.saturating_mul(right_pieces) };
    afford(heap, work)?;
    if let op::EQUAL..=op::AT_MOST = operation {
        let order = heap.whole_order(left, right);
        return Ok(u64::from(match operation {
            op::EQUAL => order.is_eq(),
            op::NOT_EQUAL => order.is_ne(),
            op::LESS => order.is_lt(),
            _ => order.is_le(),
        }));
    }
    let room = heap.room_left();
    if matches!(operation, op::ADD | op::SUBTRACT | op::MULTIPLY)
        && let Some(made) = heap.whole_made(operation, left, right)
    {
        return kept(made, heap);
    }
    let answer = with_wholes(left, right, heap, |left, right| {
        two(operation, NumberRef::Huge(left), NumberRef::Huge(right), room)
    })?;
    match answer {
        Answer::Bool(flag) => Ok(u64::from(flag)),
        Answer::Number(Number::Huge(value)) => kept(value, heap),
        Answer::Number(_) => Err(internal("a whole number that isn't one")),
    }
}

/// trace: D108. `left ** right` on two slots' whole numbers.
///
/// # Errors
///
/// A negative power, the memory cap or the step budget being reached.
pub fn whole_power(left: u64, right: u64, heap: &mut Heap) -> Result<u64, Stop> {
    if let (Whole::Slot(base), Whole::Slot(power)) = (heap.whole(left), heap.whole(right))
        && let Some(answer) = u32::try_from(power).ok().and_then(|power| base.checked_pow(power))
    {
        return heap.whole_slot(answer).map_err(Stop::from);
    }
    let power = exponent(right, heap);
    let base = heap.whole_big(left);
    // 0, 1 and -1 to any power are no work. The rest have about `power` times the bits, worked out with at most the
    // square of that, unless it's more than memory holds, which stops it before it starts.
    let bits = base.bits().saturating_mul(power.unsigned_abs());
    if base.bits() > 1 && power > 0 && bits / 8 <= heap.room_left() as u64 {
        if !heap.has_wholes() {
            return Err(Stop::Widen);
        }
        afford(heap, (bits / 32 + 1).saturating_pow(2))?;
    }
    let room = heap.room_left();
    match self::power(NumberRef::Huge(&base), power, room)? {
        Answer::Number(Number::Huge(value)) => kept(value, heap),
        _ => Err(internal("a whole number's power that isn't one")),
    }
}

/// `abs`, `min`, `max` and `clamp` on whole numbers, by their numbers, 0, 2, 4 and 6 (D107).
///
/// # Errors
///
/// A `clamp` whose edges cross, or the memory cap.
pub fn whole_function(function: u8, arguments: &[u64], heap: &mut Heap) -> Result<u64, Stop> {
    let slot = |index: usize| arguments.get(index).copied().unwrap_or(0);
    let (first, second, third) = (slot(0), slot(1), slot(2));
    let order = |left: u64, right: u64| heap.whole_order(left, right);
    Ok(match function {
        0 => {
            if order(first, 0) != Ordering::Less {
                return Ok(first);
            }
            return whole_operation(op::SUBTRACT, 0, first, heap);
        }
        2 if order(second, first) == Ordering::Less => second,
        4 if order(second, first) == Ordering::Greater => second,
        2 | 4 => first,
        _ => {
            if order(second, third) == Ordering::Greater {
                return Err(crossed_stop(&[first, second, third].map(|slot| heap.whole_big(slot).to_decimal())));
            }
            if order(first, second) == Ordering::Less {
                second
            } else if order(first, third) == Ordering::Greater {
                third
            } else {
                first
            }
        }
    })
}

/// How many passes a `for` over whole numbers of any size makes, given where it starts, its end and its step
/// (D172), as many as 64 bits say, which is more than any script has steps for.
///
/// # Errors
///
/// A step of 0, or one that counts away from the end.
pub fn passes([from, end, step]: &[Big; 3], inclusive: bool) -> Result<u64, Stop> {
    let label = if inclusive { "to" } else { "before" };
    let (from_text, end_text, step_text) = (from.to_decimal(), end.to_decimal(), step.to_decimal());
    let when = format!("`for` from {from_text} {label} {end_text}, `step_by` {step_text}");
    if step.is_zero() {
        return Err(failed("this `for` counts by 0", when, "a `for` that counts by 0 never reaches its end."));
    }
    let away = if step.is_negative() { from.compare(end).is_lt() } else { from.compare(end).is_gt() };
    if away {
        return Err(failed(
            &format!("this `for` counts by {step_text} from {from_text}, away from its end, {end_text}"),
            when,
            "a `for` counts towards its end; `step_by` with a negative number counts down.",
        ));
    }
    let distance = end.subtract(from).abs();
    let (whole, rest) = distance.divide_truncating(&step.abs()).ok_or_else(|| internal("a `for` that counts by 0"))?;
    let more = inclusive || !rest.is_zero();
    let passes = if more { whole.add(&Big::from_i64(1)) } else { whole };
    Ok(passes.to_u128_magnitude().and_then(|passes| u64::try_from(passes).ok()).unwrap_or(u64::MAX))
}

/// trace: D107, D128, D243. A whole number landing where its type has limits, when it or an edge is past 64 bits.
///
/// # Errors
///
/// A hard edge passed, or the memory cap.
pub fn land_whole(
    slot: u64,
    limits: &crate::check::types::Limits,
    types: &crate::check::types::TypeTable,
    heap: &mut Heap,
) -> Result<u64, Stop> {
    let value = heap.whole_big(slot);
    for (edge, is_min) in [(limits.min, true), (limits.max, false)] {
        let Some(edge) = edge else { continue };
        // trace: D115. An edge may be past 64 bits itself.
        let edge_value = types.edge_value(edge);
        let order = value.compare(&edge_value);
        let outside = if is_min { order == Ordering::Less } else { order == Ordering::Greater };
        if !outside {
            continue;
        }
        if edge.clamp {
            return heap.keep_whole(edge_value).map_err(Stop::from);
        }
        let (word, side) = if is_min { ("min", "below") } else { ("max", "above") };
        let edge_text = edge_value.to_decimal();
        return Err(failed(
            &format!("this value is {side} its type's `{word}: {edge_text}`"),
            format!("`{}` lands where the type says `{word}: {edge_text}`", value.to_decimal()),
            "a ranged number's `min:` and `max:` are hard limits; `min.clamp:` and `max.clamp:` pull a value back instead.",
        ));
    }
    Ok(slot)
}

/// trace: D107, D128, D256. An exact number landing where its type has limits, giving its slot, or a new number's when it's
/// pulled back to an edge.
///
/// # Errors
///
/// A hard edge passed, or the memory cap.
pub fn land_exact(
    slot: u64,
    limits: &crate::check::types::Limits,
    types: &crate::check::types::TypeTable,
    heap: &mut Heap,
) -> Result<u64, Stop> {
    for (edge, is_min) in [(limits.min, true), (limits.max, false)] {
        let Some(edge) = edge else { continue };
        let number = heap.number(slot).map_err(Stop::from)?;
        let edge_value = types.exact_edge_value(edge);
        let order = number.exact().compare(&edge_value);
        let outside = if is_min { order == Ordering::Less } else { order == Ordering::Greater };
        if !outside {
            continue;
        }
        let edge_text = edge_value.to_text();
        if edge.clamp {
            let made = heap.new_number(Decimal::from(edge_value).into()).map_err(Stop::from)?;
            heap.release(slot, &[]);
            return Ok(made);
        }
        let (word, side) = if is_min { ("min", "below") } else { ("max", "above") };
        return Err(failed(
            &format!("this value is {side} its type's `{word}: {edge_text}`"),
            format!("`{}` lands where the type says `{word}: {edge_text}`", number_text(number)),
            "a ranged number's `min:` and `max:` are hard limits; `min.clamp:` and `max.clamp:` pull a value back instead.",
        ));
    }
    Ok(slot)
}

/// Text read as a whole number too long for 64 bits (Unio D95, D143), or nothing when it isn't one.
///
/// # Errors
///
/// The memory cap or the step budget being reached.
pub fn whole_from_text(text: u64, heap: &mut Heap) -> Result<Option<u64>, Stop> {
    // Reading digits into a number is quadratic in how many there are.
    let length = heap.text(text).map_err(Stop::from)?.len() as u64;
    afford(heap, (length / 8).saturating_add(1).saturating_pow(2))?;
    match read_int(heap.text(text).map_err(Stop::from)?) {
        Some(value) => kept(value, heap).map(Some),
        None => Ok(None),
    }
}
