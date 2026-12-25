//! trace: D243. Whole numbers of any size.
//!
//! A whole number that fits in 64 bits is its slot, as every instruction expects, and a script runs in a loop that
//! knows nothing else, so one that never outgrows 64 bits pays nothing. The first time a result doesn't fit, the loop
//! stops before that instruction, and the script goes on in a second copy of the loop (`run::<true>`), which can hold
//! bigger ones: each is kept in [`Wholes`], and its slot says where.
//!
//! Such a slot is one of [`BAND`] slots in a row, the band, picked when the script changes loops so that no slot the
//! script holds then is in it. A result that would land in the band from then on is kept too, so a slot in the band
//! always leads to a kept number, and every other slot is the number itself.
//!
//! Nothing counts a kept number's holders, since an `Int` is copied and dropped without a thought. Instead, once
//! enough new ones are kept, every slot the script holds is looked at, and the numbers none leads to are let go. A
//! slot that isn't an `Int` can look as if it leads to one, which only keeps that number a little longer.

use std::sync::Arc;

use super::heap::{Heap, HeapError, Object, VALUE_COST};
use super::machine::{Machine, Stop, Stopped};
use crate::big::Big;
use crate::compile::bytecode::{Compiled, Instruction, Register, number_operation as op};
use crate::compile::instruction_file::facts;

/// How many slots the band has.
const BAND: u64 = 1 << 32;

/// The bands tried first, by their upper halves: bits no `BinRat` a script holds has, since none is infinite or not a
/// number (D18), and `Int`s within 2^51 of the biggest one. Any `Int` past 2^62 comes after.
const FIRST_BANDS: std::ops::RangeInclusive<u32> = 0x7FF8_0000..=0x7FFF_FFFF;
const OTHER_BANDS: std::ops::RangeInclusive<u32> = 0x4000_0000..=0x7FFF_FFFF;

/// The fewest bytes of new numbers before the ones nothing uses are looked for.
const LEAST_FRESH: usize = 32 * 1024;

/// The most room of numbers let go that's kept for new ones.
const MOST_SPARE: usize = 32 * 1024;

/// How many slots' looking each call pays for.
const LOOKED_PER_CALL: usize = 64;

/// The whole numbers a script holds past 64 bits.
#[derive(Clone, Debug, Default)]
pub struct Wholes {
    /// The band's first slot.
    band: u64,
    kept: Vec<Option<Big>>,
    free: Vec<u32>,
    /// What the numbers kept since unused ones were last let go cost, and how much of it is enough to look again.
    fresh: usize,
    enough: usize,
    /// How many slots were looked at then, and how much of looking again the calls since have paid for.
    looked: usize,
    paid: usize,
    /// Numbers let go, whose room the next ones are made in, and how many bytes of it there are.
    spare: Vec<Big>,
    spare_room: usize,
    changed_in_place: Arc<InPlace>,
}

/// trace: Building rule 5. Which of a script's instructions change a number that nothing else can hold, a bit for each,
/// so the number is changed where it is. Worked out once, the first time a script needs it, from the instructions
/// themselves: a register whose every value is made there by whole-number maths, and is only ever read by more of it,
/// is a number's one holder.
#[derive(Debug, Default)]
pub struct InPlace(Vec<u64>);

impl InPlace {
    fn has(&self, pc: usize) -> bool {
        self.0.get(pc / 64).is_some_and(|bits| bits >> (pc % 64) & 1 == 1)
    }

    fn of(compiled: &Compiled) -> InPlace {
        let code: &[Instruction] = &compiled.code;
        let mut starts: Vec<usize> = compiled.entries.iter().map(|entry| entry.entry as usize).collect();
        starts.extend([compiled.top_level_entry as usize, code.len()]);
        starts.sort_unstable();
        let mut found = InPlace(vec![0; code.len().div_ceil(64)]);
        let mut shared: Vec<bool> = Vec::new();
        for (&start, &end) in starts.iter().zip(starts.iter().skip(1)) {
            // What a procedure is given comes from its caller, which may hold it too.
            let given = compiled.procedures.iter().find(|procedure| procedure.entry as usize == start);
            let given = match given {
                Some(procedure) => procedure.parameters.len() + 1,
                None if start == compiled.top_level_entry as usize => 1,
                None => continue,
            };
            shared.clear();
            shared.resize(given, true);
            // Past this register, some instruction reads a run of registers it doesn't name.
            let mut run_from = usize::from(Register::MAX);
            let body = code.get(start..end).unwrap_or(&[]);
            for &instruction in body {
                if only_maths(instruction) {
                    continue;
                }
                if let Some(base) = run_of(instruction) {
                    run_from = run_from.min(usize::from(base));
                }
                for register in facts(instruction).registers.map(usize::from) {
                    if shared.len() < register + 2 {
                        shared.resize(register + 2, false);
                    }
                    // Its neighbour too, which a few read without naming it.
                    for slot in shared.iter_mut().skip(register).take(2) {
                        *slot = true;
                    }
                }
            }
            for (pc, &instruction) in (start..end).zip(body) {
                let (Instruction::AddInt { to, left, .. }
                | Instruction::SubtractInt { to, left, .. }
                | Instruction::MultiplyInt { to, left, .. }
                | Instruction::AddIntSmall { to, left, .. }
                | Instruction::AddIntConstant { to, left, .. }
                | Instruction::MultiplyIntConstant { to, left, .. }) = instruction
                else {
                    continue;
                };
                let register = usize::from(to);
                let alone = to == left && register < run_from && !shared.get(register).is_some_and(|shared| *shared);
                if alone && let Some(bits) = found.0.get_mut(pc / 64) {
                    *bits |= 1 << (pc % 64);
                }
            }
        }
        found
    }
}

/// Whether an instruction only makes whole numbers, or reads them without keeping them.
fn only_maths(instruction: Instruction) -> bool {
    use Instruction as I;
    matches!(
        instruction,
        I::AddInt { .. }
            | I::SubtractInt { .. }
            | I::MultiplyInt { .. }
            | I::DivideInt { .. }
            | I::DivideFloor { .. }
            | I::DivideTrunc { .. }
            | I::RemainderFloor { .. }
            | I::RemainderTrunc { .. }
            | I::AddIntSmall { .. }
            | I::AddIntConstant { .. }
            | I::MultiplyIntConstant { .. }
            | I::DivideFloorConstant { .. }
            | I::RemainderFloorConstant { .. }
            | I::DivideFloorByPowerOfTwo { .. }
            | I::RemainderFloorByPowerOfTwo { .. }
            | I::NegateInt { .. }
            | I::CheckLimits { .. }
            | I::LoadSmall { .. }
            | I::LoadConstant { .. }
            | I::LoadWhole { .. }
            | I::IntToBinRat { .. }
            | I::EqualInt { .. }
            | I::NotEqualInt { .. }
            | I::LessInt { .. }
            | I::AtMostInt { .. }
            | I::JumpIfEqualInt { .. }
            | I::JumpIfNotEqualInt { .. }
            | I::JumpIfLessInt { .. }
            | I::JumpIfAtMostInt { .. }
            | I::JumpIfEqualIntSmall { .. }
            | I::JumpIfNotEqualIntSmall { .. }
            | I::JumpIfLessIntSmall { .. }
            | I::JumpIfAtMostIntSmall { .. }
            | I::JumpIfGreaterIntSmall { .. }
            | I::JumpIfAtLeastIntSmall { .. }
            | I::JoinPieces { .. }
            | I::AppendPieces { .. }
            | I::Return { .. }
            | I::ReturnIfIntSmall { .. }
            | I::ReturnAddInt { .. }
    )
}

/// The first of the registers an instruction reads or writes in a row, naming only that one.
fn run_of(instruction: Instruction) -> Option<Register> {
    use Instruction as I;
    match instruction {
        I::UnpackItemAtPosition { base, .. }
        | I::UnpackItemAtOffset { base, .. }
        | I::Call { base, .. }
        | I::CallAdding { base, .. }
        | I::CallDoor { base, .. }
        | I::Maths { base, .. }
        | I::NewList { base, .. }
        | I::NewReferenceList { base, .. }
        | I::NextItem { base, .. }
        | I::PrepareRangeTo { base }
        | I::PrepareRangeBefore { base }
        | I::NextInRange { base, .. }
        | I::NextEntry { base, .. }
        | I::NewRecord { base, .. }
        | I::NewCase { base, .. }
        | I::UnpackRecord { base, .. }
        | I::PackIntoItemAtPosition { base, .. }
        | I::PackIntoItemAtOffset { base, .. }
        | I::SumItems { base, .. } => Some(base),
        _ => None,
    }
}

/// A slot of a whole number, read.
pub enum Whole<'a> {
    /// It fits in 64 bits.
    Slot(i64),
    Kept(&'a Big),
}

fn cost(value: &Big) -> usize {
    VALUE_COST.saturating_add(value.size())
}

impl Heap {
    /// The band's first slot, for the loop that can hold bigger numbers.
    #[must_use]
    pub fn band(&self) -> u64 {
        self.wholes.as_ref().map_or(0, |wholes| wholes.band)
    }

    /// Whether the script may hold a whole number past 64 bits.
    #[must_use]
    #[inline]
    pub fn has_wholes(&self) -> bool {
        self.wholes.is_some()
    }

    /// The whole number a slot of an `Int` holds.
    #[must_use]
    #[inline]
    pub fn whole(&self, slot: u64) -> Whole<'_> {
        if let Some(wholes) = &self.wholes
            && let index = slot.wrapping_sub(wholes.band)
            && index < BAND
            && let Some(Some(kept)) = usize::try_from(index).ok().and_then(|index| wholes.kept.get(index))
        {
            return Whole::Kept(kept);
        }
        Whole::Slot(slot.cast_signed())
    }

    /// The whole number a slot holds, as one of any size.
    #[must_use]
    pub fn whole_big(&self, slot: u64) -> Big {
        match self.whole(slot) {
            Whole::Slot(value) => Big::from_i64(value),
            Whole::Kept(value) => value.clone(),
        }
    }

    /// The whole number a slot holds, written onto the end of `out`.
    #[inline(never)]
    pub fn write_whole(&self, slot: u64, out: &mut String) {
        match self.whole(slot) {
            Whole::Slot(value) => super::machine::append_int(out, value),
            Whole::Kept(value) => value.write_decimal_to(out),
        }
    }

    #[must_use]
    pub fn whole_text(&self, slot: u64) -> String {
        let mut text = String::new();
        self.write_whole(slot, &mut text);
        text
    }

    /// Whether two slots hold the same whole number.
    #[must_use]
    #[inline]
    pub fn same_whole(&self, left: u64, right: u64) -> bool {
        left == right
            || matches!((self.whole(left), self.whole(right)), (Whole::Kept(left), Whole::Kept(right)) if left == right)
    }

    /// How a whole number is looked up as a `Dict`'s key: the same for the same number, wherever it's kept.
    #[must_use]
    #[inline]
    pub fn whole_probe(&self, slot: u64) -> super::dict::Probe {
        match self.whole(slot) {
            Whole::Slot(_) => super::dict::Probe::of_bits(slot),
            Whole::Kept(value) => super::dict::Probe::of_text(&value.to_decimal()),
        }
    }

    /// The slot of a whole number of any size.
    ///
    /// # Errors
    ///
    /// `Widen` when it's past 64 bits and the script can't hold one yet, or when letting go of unused numbers would
    /// make room for it: the instruction is then run again. Otherwise, when the script would hold more than its cap.
    pub fn keep_whole(&mut self, value: Big) -> Result<u64, HeapError> {
        let fits = value.to_i64().map(i64::cast_unsigned);
        let Some(wholes) = &mut self.wholes else { return fits.ok_or(HeapError::Widen) };
        if let Some(slot) = fits.filter(|slot| slot.wrapping_sub(wholes.band) >= BAND) {
            return Ok(slot);
        }
        let cost = cost(&value);
        let had = wholes.fresh;
        if let Err(error) = self.charge(cost) {
            return Err(if had > 0 { HeapError::Widen } else { error });
        }
        let Some(wholes) = &mut self.wholes else { return Err(HeapError::Broken("numbers kept nowhere")) };
        wholes.fresh = wholes.fresh.saturating_add(cost);
        let index = if let Some(index) = wholes.free.pop() {
            if let Some(place) = wholes.kept.get_mut(index as usize) {
                *place = Some(value);
            }
            u64::from(index)
        } else {
            wholes.kept.push(Some(value));
            wholes.kept.len() as u64 - 1
        };
        if index >= BAND {
            return Err(HeapError::Broken("more numbers than the band has slots"));
        }
        Ok(wholes.band.wrapping_add(index))
    }

    /// A number to make a new one in, with room when some is spare.
    fn spare_whole(&mut self) -> Big {
        let Some(wholes) = &mut self.wholes else { return Big::default() };
        let Some(spare) = wholes.spare.pop() else { return Big::default() };
        wholes.spare_room = wholes.spare_room.saturating_sub(spare.room());
        spare
    }

    /// trace: Building rule 5. `left + right`, `left - right`, or `left × right` for a `right` within 64 bits, made in
    /// a spare number's room; nothing for a product of two bigger ones.
    #[must_use]
    pub fn whole_made(&mut self, operation: u8, left: u64, right: u64) -> Option<Big> {
        let factor = match self.whole(right) {
            Whole::Slot(factor) if operation == op::MULTIPLY => Some(factor),
            _ if operation == op::MULTIPLY => return None,
            _ => None,
        };
        let mut made = self.spare_whole();
        let (small_left, small_right);
        let left = match self.whole(left) {
            Whole::Kept(left) => left,
            Whole::Slot(left) => {
                small_left = Big::from_i64(left);
                &small_left
            }
        };
        if let Some(factor) = factor {
            made.set_product(left, factor);
            return Some(made);
        }
        let right = match self.whole(right) {
            Whole::Kept(right) => right,
            Whole::Slot(right) => {
                small_right = Big::from_i64(right);
                &small_right
            }
        };
        made.set_sum(left, right, operation == op::SUBTRACT);
        Some(made)
    }

    /// trace: Building rule 5. `left + right`, `left - right` or `left × right` where `left`'s number is, when nothing
    /// else holds it, giving its slot after. Nothing, with nothing changed, when it can't be.
    fn change_whole(&mut self, operation: u8, left: u64, right: u64, pc: usize) -> Option<u64> {
        let wholes = self.wholes.as_mut()?;
        let index = usize::try_from(left.wrapping_sub(wholes.band)).ok()?;
        if left == right || !wholes.changed_in_place.has(pc) || index >= wholes.kept.len() {
            return None;
        }
        // Counted before it's changed, as the most it can grow to, so nothing is left half done.
        let grows = match self.whole(right) {
            Whole::Slot(_) => 12,
            Whole::Kept(_) if operation == op::MULTIPLY => return None,
            Whole::Kept(right) => right.size().saturating_add(4),
        };
        self.charge(grows).ok()?;
        let mut value = self.wholes.as_mut()?.kept.get_mut(index)?.take()?;
        let before = value.size();
        match self.whole(right) {
            Whole::Slot(factor) if operation == op::MULTIPLY => value.multiply_in_place(factor),
            Whole::Slot(right) => value.add_in_place(&Big::from_i64(right), operation == op::SUBTRACT),
            Whole::Kept(right) => value.add_in_place(right, operation == op::SUBTRACT),
        }
        self.refund(before.saturating_add(grows).saturating_sub(value.size()));
        // trace: D14. Each of these goes through the number once.
        self.work = self.work.saturating_add(value.size() as u64 / 4 + 1);
        let wholes = self.wholes.as_mut()?;
        if let Some(slot) = value.to_i64().map(i64::cast_unsigned).filter(|slot| slot.wrapping_sub(wholes.band) >= BAND)
        {
            // It fits in 64 bits again.
            let size = cost(&value);
            wholes.free.push(u32::try_from(index).ok()?);
            self.refund(size);
            return Some(slot);
        }
        *wholes.kept.get_mut(index)? = Some(value);
        Some(left)
    }

    /// How two slots' whole numbers compare.
    #[must_use]
    pub fn whole_order(&self, left: u64, right: u64) -> std::cmp::Ordering {
        match (self.whole(left), self.whole(right)) {
            (Whole::Slot(left), Whole::Slot(right)) => left.cmp(&right),
            (Whole::Kept(left), Whole::Kept(right)) => left.compare(right),
            (Whole::Kept(left), Whole::Slot(right)) => against(left, right),
            (Whole::Slot(left), Whole::Kept(right)) => against(right, left).reverse(),
        }
    }

    /// The slot of a whole number that fits in 64 bits, which is itself unless it lands in the band.
    ///
    /// # Errors
    ///
    /// As [`Heap::keep_whole`].
    #[inline]
    pub fn whole_slot(&mut self, value: i64) -> Result<u64, HeapError> {
        let slot = value.cast_unsigned();
        if self.wholes.as_ref().is_some_and(|wholes| slot.wrapping_sub(wholes.band) < BAND) {
            return self.keep_whole(Big::from_i64(value));
        }
        Ok(slot)
    }

    /// The whole number a slot holds, for the host.
    ///
    /// # Errors
    ///
    /// When it's past what a host's own holds.
    pub fn host_whole(&self, slot: u64) -> Result<i64, HeapError> {
        match self.whole(slot) {
            Whole::Slot(value) => Ok(value),
            Whole::Kept(value) => value.to_i64().ok_or_else(|| HeapError::PastHost(shortened(&value.to_decimal()))),
        }
    }

    /// Whether enough new numbers are kept to look for the ones nothing uses.
    #[must_use]
    #[inline]
    pub fn wholes_due(&self) -> bool {
        self.wholes.as_ref().is_some_and(|wholes| wholes.fresh >= wholes.enough)
    }

    /// Whether to look for unused numbers now that a call is over. Every call pays for [`LOOKED_PER_CALL`] slots, so
    /// a script with little on its heap looks after each one, and one with much never slows its calls down.
    #[must_use]
    pub fn wholes_due_after_call(&mut self) -> bool {
        self.wholes.as_mut().is_some_and(|wholes| {
            wholes.paid = wholes.paid.saturating_add(LOOKED_PER_CALL);
            wholes.paid >= wholes.looked
        })
    }

    /// Calls `look` with every slot inside the heap that may hold an `Int`.
    fn each_plain_slot(&self, look: &mut impl FnMut(u64)) {
        for object in self.objects() {
            match object {
                Object::List { items, references: false } => items.iter().copied().for_each(&mut *look),
                Object::Record { fields, .. } | Object::Case { fields, .. } => {
                    fields.iter().copied().for_each(&mut *look);
                }
                Object::Dict(dict) => {
                    for (key, value) in dict.pairs() {
                        look(key);
                        look(value);
                    }
                }
                _ => {}
            }
        }
    }
}

/// How a kept number compares with one in 64 bits: by its sign alone, unless it's one kept for where its slot lands.
fn against(kept: &Big, value: i64) -> std::cmp::Ordering {
    match kept.to_i64() {
        Some(kept) => kept.cmp(&value),
        None if kept.is_negative() => std::cmp::Ordering::Less,
        None => std::cmp::Ordering::Greater,
    }
}

/// A long number's first and last digits, for a message.
fn shortened(digits: &str) -> String {
    match (digits.get(..20), digits.get(digits.len().saturating_sub(5)..)) {
        (Some(first), Some(last)) if digits.len() > 45 => format!("{first}…{last}"),
        _ => digits.to_owned(),
    }
}

/// The first band none of `slots` is in.
fn free_band(each: &impl Fn(&mut dyn FnMut(u64))) -> Option<u64> {
    for bands in [FIRST_BANDS, OTHER_BANDS] {
        let mut taken = Vec::new();
        each(&mut |slot| {
            #[allow(clippy::cast_possible_truncation)] // a slot's upper half
            let upper = (slot >> 32) as u32;
            if bands.contains(&upper) {
                taken.push(upper);
            }
        });
        taken.sort_unstable();
        taken.dedup();
        let free = bands.clone().zip(taken.iter().map(Some).chain(std::iter::repeat(None)));
        for (band, taken) in free {
            if taken != Some(&band) {
                return Some(u64::from(band) << 32);
            }
        }
    }
    None
}

impl Machine {
    /// Makes the script able to hold whole numbers past 64 bits, or, when it is already, lets go of the ones nothing
    /// uses. `stacks` are its tasks' stacks. The work is counted against the script's steps (D14).
    ///
    /// # Errors
    ///
    /// A bug in Lohk.
    pub fn widen(&mut self, stacks: &[&[u64]], compiled: &Compiled) -> Result<(), Stop> {
        let outside = stacks.iter().map(|stack| stack.len()).sum::<usize>() + self.globals.len();
        let globals = &self.globals;
        let heap = &self.heap;
        let looked = std::cell::Cell::new(outside);
        let each = |look: &mut dyn FnMut(u64)| {
            stacks.iter().copied().flatten().copied().for_each(&mut *look);
            globals.iter().copied().for_each(&mut *look);
            heap.each_plain_slot(&mut |slot| {
                looked.set(looked.get() + 1);
                look(slot);
            });
        };
        if let Some(wholes) = &heap.wholes {
            let mut used = vec![false; wholes.kept.len()];
            let band = wholes.band;
            each(&mut |slot| {
                if let Some(used) = usize::try_from(slot.wrapping_sub(band)).ok().and_then(|index| used.get_mut(index))
                {
                    *used = true;
                }
            });
            self.let_go(&used, looked.get());
        } else {
            let band = free_band(&each).ok_or_else(|| Stop::Internal("no band left for big numbers".to_owned()))?;
            let changed_in_place = compiled.changed_in_place.get_or_init(|| Arc::new(InPlace::of(compiled))).clone();
            self.heap.wholes =
                Some(Box::new(Wholes { band, enough: LEAST_FRESH, changed_in_place, ..Wholes::default() }));
        }
        self.heap.work = self.heap.work.saturating_add(looked.get() as u64);
        Ok(())
    }

    /// Lets go of the kept numbers not `used`. With none left, the script goes back to the loop that needs none.
    fn let_go(&mut self, used: &[bool], looked: usize) {
        let Some(mut wholes) = self.heap.wholes.take() else { return };
        let (mut freed, mut left) = (0usize, 0usize);
        for ((index, place), used) in (0u32..).zip(&mut wholes.kept).zip(used) {
            let Some(value) = place else { continue };
            if *used {
                left = left.saturating_add(cost(value));
                continue;
            }
            freed = freed.saturating_add(cost(value));
            let room = value.room();
            if room > 0 && wholes.spare_room.saturating_add(room) <= MOST_SPARE {
                wholes.spare_room += room;
                wholes.spare.extend(place.take());
            }
            *place = None;
            wholes.free.push(index);
        }
        self.heap.refund(freed);
        if left == 0 {
            return;
        }
        // Looked for again only once as much is new as was looked through or kept, so it costs a fixed amount per
        // number on average; but unused numbers never take more than an eighth of the room the script has left.
        let worth = left.max(looked.saturating_mul(super::heap::SLOT_COST)).max(LEAST_FRESH);
        wholes.enough = worth.min(self.heap.room_left() / 8).max(1024);
        wholes.fresh = 0;
        (wholes.looked, wholes.paid) = (looked, 0);
        self.heap.wholes = Some(wholes);
    }
}

/// What the run loop does after an instruction worked outside it.
pub enum Next {
    Done,
    Jump(i16),
    Call {
        base: Register,
        procedure: u16,
    },
    Return,
    /// A return that's not taken, which counts a step (D14).
    Stay,
}

/// Runs an instruction on whole numbers of any size, for the loop that can hold them.
///
/// # Errors
///
/// A failed check, the memory cap or the step budget being reached, or a bug in Lohk.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_lines)] // one case per instruction on whole numbers
pub fn instruction(
    instruction: Instruction,
    registers: &mut [u64],
    heap: &mut Heap,
    compiled: &Compiled,
    pc: usize,
) -> Result<Next, Stopped> {
    let stop = |stop: Stop| (stop, pc);
    let slot = |register: Register| registers.get(usize::from(register)).copied().unwrap_or(0);
    let constant = |place: u16| compiled.constants.get(usize::from(place)).copied().unwrap_or(0);
    let divisor =
        |place: u16| compiled.divisors.get(usize::from(place)).map_or(0, |divisor| divisor.number.cast_unsigned());
    let order = |left: Register, right: Register| heap.whole_order(slot(left), slot(right));
    let jump = |go: bool, offset: i16| Ok(if go { Next::Jump(offset) } else { Next::Done });
    let with_small = |left: Register, right: i64| heap.whole_order(slot(left), right.cast_unsigned());
    let (to, operation, left, right) = match instruction {
        Instruction::AddInt { to, left, right } => (to, op::ADD, slot(left), slot(right)),
        Instruction::SubtractInt { to, left, right } => (to, op::SUBTRACT, slot(left), slot(right)),
        Instruction::MultiplyInt { to, left, right } => (to, op::MULTIPLY, slot(left), slot(right)),
        Instruction::DivideInt { to, left, right } => (to, op::DIVIDE, slot(left), slot(right)),
        Instruction::DivideFloor { to, left, right } => (to, op::DIVIDE_FLOOR, slot(left), slot(right)),
        Instruction::DivideTrunc { to, left, right } => (to, op::DIVIDE_TRUNC, slot(left), slot(right)),
        Instruction::RemainderFloor { to, left, right } => (to, op::REMAINDER_FLOOR, slot(left), slot(right)),
        Instruction::RemainderTrunc { to, left, right } => (to, op::REMAINDER_TRUNC, slot(left), slot(right)),
        Instruction::AddIntSmall { to, left, right } => (to, op::ADD, slot(left), i64::from(right).cast_unsigned()),
        Instruction::AddIntConstant { to, left, constant: place } => (to, op::ADD, slot(left), constant(place)),
        Instruction::MultiplyIntConstant { to, left, constant: place } => {
            (to, op::MULTIPLY, slot(left), constant(place))
        }
        Instruction::DivideFloorConstant { to, left, divisor: place } => {
            (to, op::DIVIDE_FLOOR, slot(left), divisor(place))
        }
        Instruction::RemainderFloorConstant { to, left, divisor: place } => {
            (to, op::REMAINDER_FLOOR, slot(left), divisor(place))
        }
        Instruction::DivideFloorByPowerOfTwo { to, left, shift } => {
            (to, op::DIVIDE_FLOOR, slot(left), 1u64.wrapping_shl(u32::from(shift)))
        }
        Instruction::RemainderFloorByPowerOfTwo { to, left, bits } => {
            (to, op::REMAINDER_FLOOR, slot(left), 1u64.wrapping_shl(u32::from(bits)))
        }
        Instruction::NegateInt { to, from } => (to, op::SUBTRACT, 0, slot(from)),
        Instruction::ReturnAddInt { left, right } => (0, op::ADD, slot(left), slot(right)),
        Instruction::CallAdding { base, from, add, .. } => {
            (base + 1, op::ADD, slot(from), i64::from(add).cast_unsigned())
        }
        Instruction::NextInRange { to, base, .. } => (to, op::ADD, slot(base), slot(base + 2)),
        Instruction::EqualInt { to, left, right } => (to, op::EQUAL, slot(left), slot(right)),
        Instruction::NotEqualInt { to, left, right } => (to, op::NOT_EQUAL, slot(left), slot(right)),
        Instruction::LessInt { to, left, right } => (to, op::LESS, slot(left), slot(right)),
        Instruction::AtMostInt { to, left, right } => (to, op::AT_MOST, slot(left), slot(right)),
        Instruction::JumpIfEqualInt { left, right, offset } => return jump(order(left, right).is_eq(), offset),
        Instruction::JumpIfNotEqualInt { left, right, offset } => return jump(order(left, right).is_ne(), offset),
        Instruction::JumpIfLessInt { left, right, offset } => return jump(order(left, right).is_lt(), offset),
        Instruction::JumpIfAtMostInt { left, right, offset } => return jump(order(left, right).is_le(), offset),
        Instruction::JumpIfLessIntSmall { left, right, offset } => {
            return jump(with_small(left, i64::from(right)).is_lt(), offset);
        }
        Instruction::JumpIfAtMostIntSmall { left, right, offset } => {
            return jump(with_small(left, i64::from(right)).is_le(), offset);
        }
        Instruction::JumpIfGreaterIntSmall { left, right, offset } => {
            return jump(with_small(left, i64::from(right)).is_gt(), offset);
        }
        Instruction::JumpIfAtLeastIntSmall { left, right, offset } => {
            return jump(with_small(left, i64::from(right)).is_ge(), offset);
        }
        Instruction::ReturnIfIntSmall { from, left, right, compare } => {
            let order = with_small(left, i64::from(right));
            // Compared as the instruction would: by which side of 0 the difference is.
            if !compare.holds(order as i64, 0) {
                return Ok(Next::Stay);
            }
            let value = slot(from);
            if let Some(result) = registers.first_mut() {
                *result = value;
            }
            return Ok(Next::Return);
        }
        Instruction::IntToBinRat { to, from } => {
            let value = crate::decimal::Exact::from_big(heap.whole_big(slot(from))).to_bin_rat();
            if !value.is_finite() {
                // trace: D18
                return Err(stop(Stop::CheckFailed {
                    what: "the result is too big, or isn't a real number".to_owned(),
                    when: Some("a whole number turned into one written with a point".to_owned()),
                    why: Some(super::machine::BIN_RAT_RANGE.to_owned()),
                }));
            }
            if let Some(result) = registers.get_mut(usize::from(to)) {
                *result = value.to_bits();
            }
            return Ok(Next::Done);
        }
        Instruction::LoadWhole { to, site } => {
            let Some(value) = compiled.wholes.get(usize::from(site)) else {
                return Err(stop(Stop::Internal("a number written out that isn't there".to_owned())));
            };
            let made = heap.keep_whole(value.clone()).map_err(|error| stop(error.into()))?;
            if let Some(result) = registers.get_mut(usize::from(to)) {
                *result = made;
            }
            return Ok(Next::Done);
        }
        // trace: Unio D178
        Instruction::BinRatToInt { to, from, rounding } => {
            let value = crate::decimal::Exact::from_bin_rat(f64::from_bits(slot(from)));
            let whole = value.to_int(super::machine::bin_rat_rounding(rounding).0);
            let made = heap.keep_whole(whole).map_err(|error| stop(error.into()))?;
            if let Some(result) = registers.get_mut(usize::from(to)) {
                *result = made;
            }
            return Ok(Next::Done);
        }
        Instruction::PrepareRangeTo { base } | Instruction::PrepareRangeBefore { base } => {
            let inclusive = matches!(instruction, Instruction::PrepareRangeTo { .. });
            let numbers = [base, base + 1, base + 2].map(|register| heap.whole_big(slot(register)));
            let passes = super::numbers::passes(&numbers, inclusive).map_err(stop)?;
            if let Some(result) = registers.get_mut(usize::from(base) + 1) {
                *result = passes;
            }
            return Ok(Next::Done);
        }
        _ => return Err(stop(Stop::Internal("an instruction on whole numbers that isn't one".to_owned()))),
    };
    let made = match heap.change_whole(operation, left, right, pc.wrapping_sub(1)) {
        Some(made) => made,
        None => super::numbers::whole_operation(operation, left, right, heap).map_err(stop)?,
    };
    if let Instruction::NextInRange { to, base, offset } = instruction {
        // The number of this pass goes out, and the next one's takes its place.
        for (register, value) in [(to, left), (base, made), (base + 1, slot(base + 1).wrapping_sub(1))] {
            if let Some(result) = registers.get_mut(usize::from(register)) {
                *result = value;
            }
        }
        return Ok(Next::Jump(offset));
    }
    if let Some(result) = registers.get_mut(usize::from(to)) {
        *result = made;
    }
    Ok(match instruction {
        Instruction::ReturnAddInt { .. } => Next::Return,
        Instruction::CallAdding { base, procedure, .. } => Next::Call { base, procedure },
        _ => Next::Done,
    })
}
