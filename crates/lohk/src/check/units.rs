//! Units: optional, part of a number's type, written bare after a number, converting by themselves where nothing is
//! lost, and worked out by the same maths as their numbers (D111 to D113, D120 to D123, D267, D273 to D275).
//!
//! A value with a unit is a bare number in that unit when the script runs; every conversion is worked out here and
//! becomes a multiplication by an exact integer, or a scaling rounded once.

use super::Checker;
use super::tree::{Conversion, Expression, ExpressionKind};
use super::types::{
    BIN_RAT, DECIMAL, INT, LOHK_PREFIXES, MOST_UNITS, Size, Type, TypeId, TypeTable, Unit, UnitGroupType,
    UnitMemberType, UnitRef,
};
use crate::big::Big;
use crate::message::{Message, Place};
use crate::syntax::tree::{self as syntax, BinaryOperator};

/// Whether a number type is one kept on the heap: an exact number, or one of any size (D115, D116).
pub(super) fn is_big(base: TypeId) -> bool {
    base == DECIMAL
}

/// trace: D116, D244. An exact number or one of any size times a unit's size: multiplied by what's over the line, then
/// divided by what's under it, each only where it changes anything, as the number's own `*` and `/` do. `plain` is the
/// number's type without its unit.
#[cold]
pub(super) fn scaled_exactly(value: Expression, size: Size, plain: TypeId, type_id: TypeId) -> Expression {
    let place = value.place;
    let base = value.type_id;
    let steps = [(BinaryOperator::Multiply, size.numerator), (BinaryOperator::Divide, size.denominator)];
    let mut scaled = value;
    for (operator, amount) in steps {
        if amount == 1 {
            continue;
        }
        let amount = super::numbers::constant(&Big::from_u128(amount), plain, place);
        scaled = Expression {
            kind: ExpressionKind::Binary { operator, left: Box::new(scaled), right: Box::new(amount) },
            type_id: base,
            place,
        };
    }
    Expression { type_id, ..scaled }
}

/// The number of `to` in one `from`, when both have a fixed size in one group.
fn ratio(groups: &[UnitGroupType], from: UnitRef, to: UnitRef) -> Option<Size> {
    if from == to {
        return Some(Size::ONE);
    }
    if from.group != to.group {
        return None;
    }
    let group = groups.get(usize::from(from.group))?;
    let from_size = group.members.get(usize::from(from.member))?.size?;
    let to_size = group.members.get(usize::from(to.member))?.size?;
    from_size.over(to_size)
}

/// The units on one side of two lines, matched up: each the same as one on the other side, or another of its group with a
/// fixed size. Gives the pairs that aren't the same, or nothing when some unit has no match.
#[cold]
fn matched(groups: &[UnitGroupType], left: &[UnitRef], right: &[UnitRef]) -> Option<Vec<(UnitRef, UnitRef)>> {
    if left.len() != right.len() {
        return None;
    }
    let mut right = right.to_vec();
    let mut waiting = Vec::new();
    for unit in left {
        match right.iter().position(|other| other == unit) {
            Some(same) => {
                right.remove(same);
            }
            None => waiting.push(*unit),
        }
    }
    waiting
        .into_iter()
        .map(|unit| {
            let other = right.iter().position(|&other| ratio(groups, unit, other).is_some())?;
            Some((unit, right.remove(other)))
        })
        .collect()
}

/// trace: D120, D221, D267. How a value in one unit becomes one in another: the factor to multiply by, when there's a
/// fixed one.
#[cold]
pub(super) fn unit_factor(groups: &[UnitGroupType], from: Unit, to: Unit) -> Option<Size> {
    if from.point != to.point {
        return None;
    }
    let side = |from: &[UnitRef], to: &[UnitRef]| {
        let pairs = matched(groups, from, to)?;
        pairs.into_iter().try_fold(Size::ONE, |factor, (from, to)| factor.times(ratio(groups, from, to)?))
    };
    // Per one `from` is per so many `to`, so what's under the line divides.
    side(from.over(), to.over())?.over(side(from.under(), to.under())?)
}

/// trace: D274. How many of an earlier unit a unit named with a prefix is: the prefix's size, and which of `earlier` it's in
/// front of. Nothing when its name isn't one of them, or when it's more than one.
#[cold]
pub(crate) fn prefixed(name: &str, earlier: &[&str], own: &[(String, Size)]) -> Option<(Size, usize)> {
    let built_in = LOHK_PREFIXES.iter().filter_map(|(prefix, size)| Some((*prefix, Size::written(size)?)));
    let mut found =
        built_in.chain(own.iter().map(|(prefix, size)| (prefix.as_str(), *size))).filter_map(|(prefix, size)| {
            let rest = name.strip_prefix(prefix)?;
            Some((size, earlier.iter().position(|known| *known == rest)?))
        });
    let only = found.next()?;
    found.next().is_none().then_some(only)
}

/// Whether multiplying a number of a type by a factor loses nothing: always for one with a point, whose units convert into
/// any other with a fixed size, for a whole one by a whole factor, and for an exact one by a factor that ends in tens.
#[cold]
fn keeps_all(base: TypeId, factor: Size) -> bool {
    match base {
        INT => factor.is_int(),
        _ if is_big(base) => factor.ends_in_tens(),
        _ => true,
    }
}

/// trace: D246. What's wrong with measuring a value in `from`, whose unit has no fixed size, in `to`, and what to do about
/// it: divide or multiply by a rate between the two first. `who` is what would measure it. Nothing when both have a size.
#[cold]
pub(super) fn no_fixed_size(types: &TypeTable, from: Unit, to: Unit, who: &str) -> Option<(String, String)> {
    let size =
        |unit: UnitRef| types.unit_groups.get(usize::from(unit.group))?.members.get(usize::from(unit.member))?.size;
    let (from, to) = (from.single()?, to.single()?);
    if from.group != to.group {
        return None;
    }
    if size(from).is_some() && size(to).is_some() {
        return None;
    }
    let (from_text, to_text) = (types.unit_name(from), types.unit_name(to));
    if from_text == "frames" {
        let to_words = match to_text.as_str() {
            "secs" => "seconds",
            "ms" => "milliseconds",
            "mins" => "minutes",
            other => other,
        };
        return Some((
            format!("a frame has no fixed length, so {who} can't turn it into {to_words}"),
            "it depends on the frame rate. Divide by it first, as in `90.0 frames / fps`, with `fps` such as `60.0 frames per secs`.".to_owned(),
        ));
    }
    let loose = if size(from).is_none() { &from_text } else { &to_text };
    Some((
        format!("`{loose}` have no fixed size, so {who} can't turn `{from_text}` into `{to_text}`"),
        format!(
            "how many of one is in the other is up to the script. Multiply by it first, as in `3.0 {from_text} * rate`, with `rate` such as `16.0 {to_text} per {from_text}`."
        ),
    ))
}

/// Whether a unit is smaller than another of its group: the finer of the two.
fn finer(groups: &[UnitGroupType], first: UnitRef, second: UnitRef) -> bool {
    ratio(groups, first, second).is_some_and(|size| size.rough() < 1.0)
}

impl<'a> Checker<'a> {
    /// trace: D111, D123. The host's unit groups, checked when it declared them, after Lohk's own.
    pub(super) fn declare_host_units(&mut self) {
        for group in self.host_units {
            let mut members: Vec<UnitMemberType> = Vec::new();
            for (name, size) in &group.members {
                let size = match size.rsplit_once(' ') {
                    // trace: D274. A unit whose name says how many of an earlier one it is.
                    None if size.is_empty() => {
                        let earlier: Vec<&str> = members.iter().map(|known| known.name.as_str()).collect();
                        prefixed(name, &earlier, &[]).and_then(|(prefix, unit)| members.get(unit)?.size?.times(prefix))
                    }
                    None => Some(Size::ONE),
                    Some((amount, earlier)) => {
                        let earlier = members.iter().find(|known| known.name == earlier).and_then(|known| known.size);
                        match (earlier, Size::written(amount)) {
                            (Some(earlier), Some(amount)) => earlier.times(amount),
                            _ => None,
                        }
                    }
                };
                members.push(UnitMemberType { name: name.clone(), size });
            }
            self.program.types.unit_groups_mut().push(UnitGroupType { name: group.name.clone(), members });
        }
        if self.in_several_files() {
            // trace: D276. Every file sees Lohk's own groups and the host's; a script's, only where they're taken out.
            let groups = self.program.types.unit_groups.iter().zip(0u16..);
            self.unit_groups = groups.map(|(group, number)| (group.name.clone().into(), number)).collect();
        }
    }

    /// trace: D112. A unit group's number, by the name this file knows it by.
    pub(super) fn unit_group_numbered(&self, name: &str) -> Option<usize> {
        if self.in_several_files() {
            return self.unit_groups.iter().find(|(known, _)| known == name).map(|&(_, number)| usize::from(number));
        }
        self.program.types.unit_groups.iter().position(|known| known.name == name)
    }

    /// trace: D123. Each `group.unit`: exactly one member marked `base`, and each other so many of an earlier one,
    /// exactly; one written with `~` has no fixed size, so it never converts by itself.
    pub(super) fn declare_unit_groups(&mut self, script: &'a syntax::Script<'a>) {
        // Most scripts have none, and there's nothing to do for them.
        let made = |item: &syntax::Item| matches!(item, syntax::Item::UnitGroup(_) | syntax::Item::PrefixGroup(_));
        if script.items.iter().any(made) {
            self.declare_units_of(script);
        }
    }

    /// [`Checker::declare_unit_groups`] for a script with some of its own.
    #[cold]
    #[inline(never)]
    fn declare_units_of(&mut self, script: &'a syntax::Script<'a>) {
        let prefixes = self.declare_prefixes(script);
        for item in &script.items {
            let syntax::Item::UnitGroup(group) = item else { continue };
            if self.unit_group_numbered(group.name.text).is_some() {
                self.refuse_why(
                    group.name.place,
                    format!("the unit group `{}` is declared twice, or is one of Lohk's own", group.name.text),
                    "each unit group is declared once; `time`, `angle` and `distance` are Lohk's own.",
                );
                continue;
            }
            let bases = group.members.iter().filter(|member| matches!(member.size, syntax::UnitSize::Base)).count();
            if bases != 1 {
                self.refuse_why(
                    group.place,
                    format!("`{}` has {bases} units marked `base`, where it needs exactly one", group.name.text),
                    "a unit group's base is the unit every other one is counted in, so there's exactly one.",
                );
                continue;
            }
            let mut members: Vec<UnitMemberType> = Vec::new();
            for member in &group.members {
                if members.iter().any(|known| known.name == member.name.text) {
                    self.refuse_why(
                        member.name.place,
                        format!("the unit `_::{}` is listed twice in `{}`", member.name.text, group.name.text),
                        "each unit in a group has a name of its own.",
                    );
                    continue;
                }
                let size = match &member.size {
                    syntax::UnitSize::Base => Some(Size::ONE),
                    syntax::UnitSize::Named => {
                        let Some(size) = self.size_by_name(&member.name, &members, &prefixes) else { continue };
                        size
                    }
                    syntax::UnitSize::Amount(amount, unit) => {
                        let Some(earlier) = members.iter().find(|known| known.name == unit.name.text) else {
                            self.refuse_why(
                                unit.name.place,
                                format!("`{}` isn't a unit listed above in `{}`", unit.name.text, group.name.text),
                                "each unit is counted in one listed before it, so every size is known.",
                            );
                            continue;
                        };
                        self.amount_times(amount, earlier.size)
                    }
                };
                members.push(UnitMemberType { name: member.name.text.to_owned(), size });
            }
            let number = u16::try_from(self.program.types.unit_groups.len()).unwrap_or(u16::MAX);
            self.program.types.unit_groups_mut().push(UnitGroupType { name: group.name.text.to_owned(), members });
            if self.in_several_files() {
                self.unit_groups.push((group.name.text.into(), number));
            }
        }
    }

    /// trace: D273, D274. The script's own prefixes: each a number above 0 with a name none of the others has.
    #[cold]
    fn declare_prefixes(&mut self, script: &'a syntax::Script<'a>) -> Vec<(String, Size)> {
        // The ones taken out of other files come first (D276).
        let mut prefixes: Vec<(String, Size)> =
            self.prefixes.iter().flat_map(|(_, prefixes)| prefixes.iter().cloned()).collect();
        for item in &script.items {
            let syntax::Item::PrefixGroup(group) = item else { continue };
            let before = prefixes.len();
            for (name, amount) in &group.members {
                let known = LOHK_PREFIXES.iter().any(|(known, _)| *known == name.text)
                    || prefixes.iter().any(|(known, _)| known == name.text);
                if known {
                    self.refuse_why(
                        name.place,
                        format!("the prefix `{}` is made twice, or is one of Lohk's own", name.text),
                        "each prefix is made once; `micro`, `milli`, `centi`, `kilo`, `mega`, `giga`, `kibi`, `mebi` and `gibi` are Lohk's own.",
                    );
                    continue;
                }
                if let Some(size) = self.amount_times(amount, Some(Size::ONE)) {
                    prefixes.push((name.text.to_owned(), size));
                }
            }
            self.prefixes.push((group.name.text, prefixes.get(before..).unwrap_or(&[]).to_vec()));
        }
        prefixes
    }

    /// trace: D274. The size of a unit whose line has no number: its name is a prefix in front of an earlier unit. The
    /// size is nothing when that unit has none; the whole is nothing when the name was refused.
    #[allow(clippy::option_option)] // refused, or a size, which may not be fixed
    #[cold]
    fn size_by_name(
        &mut self,
        name: &syntax::Word<'a>,
        members: &[UnitMemberType],
        prefixes: &[(String, Size)],
    ) -> Option<Option<Size>> {
        let earlier: Vec<&str> = members.iter().map(|known| known.name.as_str()).collect();
        if let Some((prefix, unit)) = prefixed(name.text, &earlier, prefixes) {
            let size = members.get(unit).and_then(|unit| unit.size)?;
            let whole = size.times(prefix);
            if whole.is_none() {
                self.refuse_too_big(name);
            }
            return whole.map(Some);
        }
        self.refuse_why(
            name.place,
            format!("nothing says how many `{}` is", name.text),
            "a unit says how many of an earlier one it is, as `_::dollars = 100 cents`, unless its name does, with a prefix in front of an earlier unit, as `_::kilograms` after `_::grams base`.",
        );
        None
    }

    /// A unit so many times its group's base that its size can't be kept.
    fn refuse_too_big(&mut self, name: &syntax::Word<'a>) {
        self.messages.push(Message::not_built_yet(
            name.place,
            "a unit whose size in its group's base has more than 38 digits isn't",
        ));
    }

    /// An amount as written in a unit's definition times an earlier unit's size: the number as written, marked
    /// inexact when it's written with `~` (D123).
    #[cold]
    fn amount_times(&mut self, amount: &syntax::Expression<'a>, size: Option<Size>) -> Option<Size> {
        let size = size?;
        let (amount_numerator, amount_denominator, inexact) = match &amount.kind {
            syntax::ExpressionKind::Int(digits) => (digits.replace('_', "").parse::<u128>().ok()?, 1, false),
            syntax::ExpressionKind::BinRat { text, .. } | syntax::ExpressionKind::Exact(text) => {
                let approximate = matches!(amount.kind, syntax::ExpressionKind::BinRat { approximate: true, .. });
                let text = text.replace('_', "");
                let text = text.trim_start_matches('~');
                let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
                let digits = format!("{whole}{fraction}").parse::<u128>().ok()?;
                (digits, 10u128.checked_pow(u32::try_from(fraction.len()).ok()?)?, approximate)
            }
            _ => {
                self.refuse_why(
                    amount.place,
                    "a unit's or a prefix's size is a number written out",
                    "a unit is so many of an earlier one, as `_::dollars = 100 cents`, and a prefix a number, as `_::dozen = 12`.",
                );
                return None;
            }
        };
        if amount_numerator == 0 {
            self.refuse(amount.place, "a unit's or a prefix's size can't be 0");
            return None;
        }
        let amount = Size { numerator: amount_numerator, denominator: amount_denominator, pi: 0, inexact };
        size.times(amount.over(Size::ONE)?)
    }

    /// A unit's name as written, found among the groups: its group is needed only when two groups have a unit of
    /// the same name (D112).
    fn unit_ref(&mut self, name: &syntax::UnitName<'a>) -> Option<UnitRef> {
        if name.name.text.starts_with('?') {
            return self.unit_parameter(&name.name);
        }
        let groups = &self.program.types.unit_groups;
        let several = self.in_several_files();
        let count = if several { self.unit_groups.len() } else { groups.len() };
        let mut found: Vec<UnitRef> = Vec::new();
        for at in 0..count {
            // The groups this file sees, by the names it knows them by: every one, in a script in one file.
            let (known, group_index) = if several {
                self.unit_groups.get(at).map_or(("", 0), |(name, number)| (&**name, usize::from(*number)))
            } else {
                (groups.get(at).map_or("", |group| group.name.as_str()), at)
            };
            let Some(group) = groups.get(group_index) else { continue };
            if name.group.as_ref().is_some_and(|written| written.text != known) {
                continue;
            }
            if let Some(member) = group.members.iter().position(|member| member.name == name.name.text) {
                found.push(UnitRef {
                    group: u16::try_from(group_index).unwrap_or(u16::MAX),
                    member: u16::try_from(member).unwrap_or(u16::MAX),
                });
            }
        }
        match found.as_slice() {
            [only] => Some(*only),
            [] => {
                let what = match &name.group {
                    Some(group) if self.unit_group_numbered(group.text).is_none() => {
                        format!("there's no unit group named `{}`", group.text)
                    }
                    Some(group) => format!("the unit group `{}` has no unit `{}`", group.text, name.name.text),
                    None => format!("there's no unit named `{}`", name.name.text),
                };
                self.refuse_why(
                    name.name.place,
                    what,
                    "Lohk's units are `ms`, `secs`, `mins`, `frames`, `degs`, `rads`, `turns`, `px` and `tiles`; a script declares its own with `group.unit`.",
                );
                None
            }
            several => {
                let groups: Vec<String> = several
                    .iter()
                    .filter_map(|unit| self.program.types.unit_groups.get(usize::from(unit.group)))
                    .map(|group| format!("`{}::{}`", group.name, name.name.text))
                    .collect();
                // trace: D112. The group settles a clash.
                self.refuse_why(
                    name.name.place,
                    format!("`{}` could be {}", name.name.text, groups.join(" or ")),
                    "when two groups have a unit of the same name, the group is written before it, with `::`.",
                );
                None
            }
        }
    }

    /// trace: D218. A unit to be filled in where a unit is written: one the procedure declared with `any.unit` or a
    /// unit group.
    fn unit_parameter(&mut self, name: &syntax::Word<'a>) -> Option<UnitRef> {
        let declared = match self.context.procedure {
            Some(id) if self.header_parameters.is_empty() => {
                self.program.procedure(id).map(|procedure| procedure.type_parameters.clone()).unwrap_or_default()
            }
            _ => self.header_parameters.clone(),
        };
        let found = declared.into_iter().find(|&parameter| self.program.types.written(parameter) == name.text);
        let Some(found) = found else {
            self.refuse_why(
                name.place,
                format!("`{}` isn't one of this procedure's type parameters", name.text),
                "a unit to be filled in is declared in `< >` right after its procedure's name, and is used in a number type's `[ ]`, as `proc half<?U: any.unit>(a : BinRat[unit: ?U]) -> BinRat[unit: ?U]`.",
            );
            return None;
        };
        let Type::Parameter(number) = self.program.types.get(found) else { return None };
        let number = *number;
        if self.program.types.requirement_of(found).and_then(super::types::unit_limit).is_none() {
            self.refuse_why(
                name.place,
                format!("`{}` stands for a type, so it can't be a unit", name.text),
                &format!(
                    "a unit to be filled in says so, as `<{0}: any.unit>`, or names a unit group, as `<{0}: time>`.",
                    name.text
                ),
            );
            return None;
        }
        match u16::try_from(number) {
            Ok(member) if member < super::types::UNIT_VARIABLE => {
                Some(UnitRef { group: super::types::UNIT_PARAMETER, member })
            }
            _ => {
                self.messages
                    .push(Message::not_built_yet(name.place, "more than 65,000 type parameters in one script aren't"));
                None
            }
        }
    }

    /// A unit as written, found: `secs`, `px.point`, `px times px`, `px per secs per secs` (D112, D121, D267, D275).
    #[cold]
    pub(super) fn resolve_unit(&mut self, written: &syntax::UnitWritten<'a>) -> Option<Unit> {
        let side = |checker: &mut Self, units: &[syntax::UnitName<'a>]| -> Option<Vec<UnitRef>> {
            units.iter().map(|unit| checker.unit_ref(unit)).collect()
        };
        let (over, under) = (side(self, &written.over)?, side(self, &written.under)?);
        if written.point && (over.len() > 1 || !under.is_empty()) {
            self.refuse_why(
                written.place,
                "only one unit by itself is a point",
                "`.point` marks a place counted from a fixed one, as `px.point`; a rate, as `px per secs`, is an amount.",
            );
            return None;
        }
        // trace: D246, D267. There's one way to write a unit, and one that's on both sides of the line is on neither.
        if let Some(both) = over.iter().find(|unit| under.contains(unit)) {
            let name = self.program.types.unit_name(*both);
            self.refuse_why(
                written.place,
                format!("`{name}` is multiplied and divided by here, so it cancels out"),
                "a unit is written with what's left of it, as `px` and not `px times secs per secs`.",
            );
            return None;
        }
        let unit = Unit::of(&over, &under);
        if unit.is_none() {
            self.refuse_long_unit(written.place);
        }
        unit.map(|unit| unit.with_point(written.point))
    }

    /// A unit made of more units than one can be.
    fn refuse_long_unit(&mut self, place: Place) {
        self.messages.push(Message::not_built_yet(place, format!("a unit made of more than {MOST_UNITS} units isn't")));
    }

    /// A unit a host wrote for a door's value (D111), found as a script's is; a refusal names the host's unit.
    #[cold]
    pub(super) fn host_unit(&mut self, text: &'a str) -> Option<Unit> {
        let written = super::expressions::unit_from_text(text, 0, 0)?;
        let before = self.messages.len();
        let unit = self.resolve_unit(&written);
        for message in self.messages.iter_mut().skip(before) {
            message.file = format!("the host's unit `{text}`");
        }
        unit
    }

    /// The type of an `Int` or `BinRat` with a unit.
    pub(super) fn measured_type(&mut self, base: TypeId, unit: Unit) -> TypeId {
        self.program.types.measured_type(base, unit)
    }

    /// How a value in one unit becomes a value in another of the same groups: the factor to multiply by, as a
    /// fraction, when there's a fixed one (D120).
    fn factor(&self, from: Unit, to: Unit) -> Option<Size> {
        unit_factor(&self.program.types.unit_groups, from, to)
    }

    /// A value moved into another unit of its groups, or `Err` with why it can't be (D120): into an `Int` only by
    /// an integer of times, into a `BinRat` by any fixed fraction, rounded once.
    #[cold]
    fn converted(&mut self, value: Expression, to: Unit, to_base: TypeId) -> Result<Expression, String> {
        let types = &self.program.types;
        let Some((from_base, from)) = types.measured(value.type_id) else {
            return Err("it has no unit".to_owned());
        };
        let target = self.measured_type(to_base, to);
        if from == to && from_base == to_base {
            return Ok(Expression { type_id: target, ..value });
        }
        if is_big(from_base) || is_big(to_base) {
            return self.converted_exactly(value, (from_base, from), (to_base, to), target);
        }
        // trace: D227. A unit never changes which number types mix: an `Int` goes into a `BinRat` only written out.
        if from_base == INT && to_base == BIN_RAT {
            return Err("a whole number doesn't become one with a point by itself, unit or not".to_owned());
        }
        let Some(size) = self.factor(from, to) else {
            let (from_text, to_text) = (self.program.types.unit_text(from), self.program.types.unit_text(to));
            return Err(format!("`{from_text}` doesn't convert to `{to_text}` by itself"));
        };
        let to_bin_rat = to_base == BIN_RAT;
        if from_base == BIN_RAT && !to_bin_rat {
            return Err("a number with a point doesn't become a whole one by itself".to_owned());
        }
        if from_base == INT && to_base == INT && !size.is_int() {
            let (from_text, to_text) = (self.program.types.unit_text(from), self.program.types.unit_text(to));
            return Err(format!("`{from_text}` in `{to_text}` isn't always a whole number"));
        }
        let place = value.place;
        Ok(Expression {
            kind: ExpressionKind::Convert {
                conversion: Conversion::Scale { size: Box::new(size), from_int: from_base == INT, to_bin_rat },
                value: Box::new(value),
            },
            type_id: target,
            place,
        })
    }

    /// trace: D115, D120, D244. A value with a unit becoming an exact number, or one of any size, in another unit: a
    /// smaller number type widens first, as a plain one does, and the unit changes only where nothing is lost.
    fn converted_exactly(
        &mut self,
        value: Expression,
        (from_base, from): (TypeId, Unit),
        (to_base, to): (TypeId, Unit),
        target: TypeId,
    ) -> Result<Expression, String> {
        let value = if from_base == to_base {
            value
        } else if super::numbers::type_widens(from_base, to_base) {
            self.widen_measured(value, to_base)
        } else {
            let (from_text, to_text) = (self.describe(from_base), self.describe(to_base));
            return Err(format!("{from_text} doesn't become {to_text} by itself"));
        };
        if from == to {
            return Ok(Expression { type_id: target, ..value });
        }
        let (from_text, to_text) = (self.program.types.unit_text(from), self.program.types.unit_text(to));
        let Some(size) = self.factor(from, to) else {
            return Err(format!("`{from_text}` doesn't convert to `{to_text}` by itself"));
        };
        if !size.ends_in_tens() {
            return Err(format!("`{from_text}` in `{to_text}` isn't always exact"));
        }
        Ok(scaled_exactly(value, size, to_base, target))
    }

    /// A number, with a unit or without, made the bigger number type `to_base`, with the same unit (D115, D116, D244).
    #[cold]
    fn widen_measured(&mut self, value: Expression, to_base: TypeId) -> Expression {
        let (base, unit) = match self.program.types.measured(value.type_id) {
            Some((base, unit)) => (base, Some(unit)),
            None => (self.program.types.resolve(value.type_id), None),
        };
        let widened = self.land_number(Expression { type_id: base, ..value }, to_base);
        match unit {
            Some(unit) => Expression { type_id: self.measured_type(to_base, unit), ..widened },
            None => widened,
        }
    }

    /// trace: D111, D120. A value landing where a unit is wanted: converted when it's another unit of the group and
    /// nothing is lost; a plain number where a unit is wanted is refused, with the unit added as the fix.
    pub(super) fn land_unit(&mut self, value: Expression, wanted: TypeId) -> Expression {
        if matches!(value.kind, ExpressionKind::Error) {
            return value;
        }
        let wanted_measured = self.program.types.measured(wanted);
        let found_measured = self.program.types.measured(value.type_id);
        // trace: D218. A unit a call works out is the one its argument has: bound, not converted to.
        let works_out = |unit: Unit| unit.parts().any(|part| part.group == super::types::UNIT_VARIABLE);
        if let (Some((_, wanted_unit)), Some((_, found_unit))) = (wanted_measured, found_measured)
            && (works_out(wanted_unit) || works_out(found_unit))
        {
            if self.program.types.unify(value.type_id, wanted) {
                return value;
            }
            // trace: D218, D220. A unit to be filled in is one unit, a span; its point is written `?U.point`.
            let found_text = self.program.types.unit_text(found_unit);
            let (what, why) = if found_unit.point && !wanted_unit.point {
                (
                    format!("this is in `{found_text}`, a point, but a unit to be filled in here is a span"),
                    "a unit to be filled in, as `?U`, stands for a span; its point is written `?U.point`.",
                )
            } else if found_unit.single().is_none() && wanted_unit.single().is_some() {
                (
                    format!("this is in `{found_text}`, but a unit to be filled in here is one unit by itself"),
                    "a unit to be filled in, as `?U`, stands for one unit, and a rate of it is written `?U per secs`.",
                )
            } else {
                let wanted_text = self.describe(wanted);
                (format!("this is in `{found_text}`, but {wanted_text} goes here"), "")
            };
            if why.is_empty() {
                self.refuse(value.place, what);
            } else {
                self.refuse_why(value.place, what, why);
            }
            return Self::error(value.place);
        }
        match (wanted_measured, found_measured) {
            (Some((base, unit)), Some(_)) => match self.converted(value.clone(), unit, base) {
                Ok(converted) => converted,
                Err(why) => {
                    if self.program.types.resolve(value.type_id) != self.program.types.resolve(wanted) {
                        self.refuse_landing(&value, wanted, base, &why);
                        return Self::error(value.place);
                    }
                    value
                }
            },
            (Some((base, unit)), None) => {
                let plain = self.program.types.resolve(value.type_id);
                if plain != INT && plain != BIN_RAT && !is_big(plain) && !self.program.types.is_open(plain) {
                    return value;
                }
                if self.program.types.is_open(plain) {
                    return value;
                }
                let unit_text = self.program.types.unit_text(unit);
                let mut message = Message::refused(value.place, format!("this plain number goes where `{unit_text}` is wanted"))
                    .with_why("where something takes a unit, the number says it, so seconds and milliseconds, or degrees and radians, can't be mixed up.");
                // An integer written where a `BinRat` with a unit goes gets its `.0` in the fix too (D16).
                let point = if plain == INT && base == BIN_RAT { ".0" } else { "" };
                if matches!(value.kind, ExpressionKind::Int(_) | ExpressionKind::BinRat(_) | ExpressionKind::Number(_))
                    && (plain == base || !point.is_empty())
                {
                    let line: Vec<char> = self.source_line(value.place.line).chars().collect();
                    let end = (value.place.column + value.place.width).saturating_sub(1) as usize;
                    if end <= line.len() {
                        let fixed: String = line.get(..end).unwrap_or(&[]).iter().collect::<String>()
                            + point
                            + " "
                            + &unit_text
                            + &line.get(end..).unwrap_or(&[]).iter().collect::<String>();
                        message = message.with_fix(fixed);
                    }
                }
                self.messages.push(message);
                Self::error(value.place)
            }
            (None, Some((_, unit))) => {
                let plain = self.program.types.resolve(wanted);
                if plain == INT || plain == BIN_RAT || is_big(plain) {
                    let unit_text = self.program.types.unit_text(unit);
                    self.refuse_why(
                        value.place,
                        format!("this has a unit, `{unit_text}`, where a plain number goes"),
                        &format!("a value with a unit gives its plain number when it's measured in one, as `value to {unit_text}`."),
                    );
                    return Self::error(value.place);
                }
                value
            }
            (None, None) => value,
        }
    }

    /// A value with a unit that doesn't land where another is wanted, and `why`.
    #[cold]
    fn refuse_landing(&mut self, value: &Expression, wanted: TypeId, base: TypeId, why: &str) {
        let (found, wanted_text) = (self.describe(value.type_id), self.describe(wanted));
        let found_base = self.program.types.measured(value.type_id).map(|(found_base, _)| found_base);
        let mut message =
            Message::refused(value.place, format!("this is {found}, but {wanted_text} goes here, and {why}"));
        if found_base == Some(INT) && base == BIN_RAT {
            // trace: D227. An `Int` with a unit is written as a `BinRat` where one goes: the number
            // written out gets its `.0`.
            message = message.with_why("a whole number (`Int`) and one written with a point (`BinRat`) don't mix quietly, unit or not, so the point is written, as `2.0 secs`.");
            if let ExpressionKind::Int(_) = value.kind
                && let Some(fixed) = self.with_point(value.place)
            {
                message = message.with_fix(fixed);
            }
        } else {
            message = message.with_why("units of one group convert by themselves only where nothing is lost: a whole number into a finer unit, and one written with a point into any unit with a fixed size.");
        }
        self.messages.push(message);
    }

    /// trace: D227. The line with the whole number written at `place` given a point, as `2 secs` becoming `2.0 secs`.
    fn with_point(&self, place: Place) -> Option<String> {
        let line: Vec<char> = self.source_line(place.line).chars().collect();
        let start = place.column.checked_sub(1)? as usize;
        let digits = line.get(start..)?.iter().take_while(|character| character.is_ascii_digit()).count();
        if digits == 0 {
            return None;
        }
        let end = start + digits;
        Some(line.get(..end)?.iter().collect::<String>() + ".0" + &line.get(end..)?.iter().collect::<String>())
    }

    /// trace: D112. A number written with its unit, as `2 secs` or `120.0 px per secs`.
    pub(super) fn measured_literal(
        &mut self,
        number: &syntax::Expression<'a>,
        unit: &syntax::UnitWritten<'a>,
        wanted: Option<TypeId>,
        place: Place,
    ) -> Expression {
        // trace: D119, D227, D244. Beside an exact number, one written out is exact too, unit or not.
        let beside = wanted.and_then(|wanted| self.program.types.measured(wanted)).map(|(base, _)| base);
        let checked = self.expression_as_written(number, beside.filter(|&base| is_big(base)));
        let Some(unit) = self.resolve_unit(unit) else { return Self::error(place) };
        let base = self.program.types.resolve(checked.type_id);
        // trace: D244. An exact number takes a unit too.
        if base != INT && base != BIN_RAT && !is_big(base) {
            return Self::error(place);
        }
        let type_id = self.measured_type(base, unit);
        Expression { type_id, place, ..checked }
    }

    /// trace: D122. `value in unit`: the plain number a value is, measured in a unit of its own group. It's a
    /// `Int` when the count is always an integer, and a `BinRat` otherwise.
    #[cold]
    pub(super) fn measure_to(
        &mut self,
        value: &syntax::Expression<'a>,
        unit: &syntax::UnitWritten<'a>,
        place: Place,
    ) -> Expression {
        let checked = self.expression(value, None);
        let Some(target) = self.resolve_unit(unit) else { return Self::error(place) };
        let Some((base, from)) = self.program.types.measured(checked.type_id) else {
            if !self.program.types.is_error(checked.type_id) {
                let found = self.describe(checked.type_id);
                self.refuse_why(
                    checked.place,
                    format!("`to` measures a value with a unit, but this is {found}"),
                    "`value to unit` gives the plain number a value with a unit is, as `total to secs`.",
                );
            }
            return Self::error(place);
        };
        let target = target.with_point(from.point);
        let filled_in = from.parts().any(|part| part.group == super::types::UNIT_PARAMETER);
        if filled_in && self.factor(from, target).is_none() {
            return self.measure_filled_in(checked, (base, from), target, unit.place, place);
        }
        let Some(size) = self.factor(from, target) else {
            let (what, why) = match no_fixed_size(&self.program.types, from, target, "`to`") {
                // trace: D246
                Some(said) => said,
                None => (
                    format!(
                        "a value in `{}` isn't measured in `{}`",
                        self.program.types.unit_text(from),
                        self.program.types.unit_text(target)
                    ),
                    "only a unit of the value's own group measures it.".to_owned(),
                ),
            };
            self.refuse_why(unit.place, what, &why);
            return Self::error(place);
        };
        if is_big(base) {
            // trace: D244. An exact number divides as its own `/` does (D116).
            if size.inexact || size.pi != 0 {
                self.not_designed(unit.place, "an exact number measured in a unit whose size isn't exact");
                return Self::error(place);
            }
            return Expression { place, ..scaled_exactly(Expression { type_id: base, ..checked }, size, base, base) };
        }
        let whole = base == INT && size.is_int();
        let plain = if whole { INT } else { BIN_RAT };
        if size == Size::ONE && base == plain {
            return Expression { type_id: plain, place, ..checked };
        }
        Expression {
            kind: ExpressionKind::Convert {
                conversion: Conversion::Scale { size: Box::new(size), from_int: base == INT, to_bin_rat: !whole },
                value: Box::new(checked),
            },
            type_id: plain,
            place,
        }
    }

    /// trace: D221. A value whose unit is filled in, `?U`, measured in a named unit: allowed only where `?U` is
    /// limited to that unit's group, checked once, here in the body; the factor comes with each instance.
    #[cold]
    fn measure_filled_in(
        &mut self,
        checked: Expression,
        (base, from): (TypeId, Unit),
        target: Unit,
        unit_place: Place,
        place: Place,
    ) -> Expression {
        let types = &self.program.types;
        let (from_text, to_text) = (types.unit_text(from), types.unit_text(target));
        let limit = from.single().and_then(|unit| types.unit_parameter_limit(unit.member)).flatten();
        let group_name =
            |group: u16| types.unit_groups.get(usize::from(group)).map_or("?", |found| found.name.as_str());
        let why = match limit {
            _ if from.single().is_none() || target.single().is_none() => {
                format!("a value in `{from_text}` is measured `to {from_text}`, its own unit.")
            }
            None => format!(
                "`{from_text}` takes any unit, so it's measured only `to {from_text}`; one limited to a group, as `<{from_text}: time>`, is measured in that group's units too."
            ),
            Some(group) if target.single().is_none_or(|unit| unit.group != group) => format!(
                "`{from_text}` is a unit of `{}`, so it's measured in `{}`'s units, or `to {from_text}`.",
                group_name(group),
                group_name(group)
            ),
            Some(_) => {
                return Expression {
                    kind: ExpressionKind::Convert {
                        conversion: Conversion::ScaleLater {
                            from: Box::new(from),
                            to: Box::new(target),
                            from_int: base == INT,
                        },
                        value: Box::new(checked),
                    },
                    type_id: if is_big(base) { base } else { BIN_RAT },
                    place,
                };
            }
        };
        self.refuse_why(unit_place, format!("a value in `{from_text}` isn't measured in `{to_text}`"), &why);
        Self::error(place)
    }

    /// Two values with units brought to one unit for adding, subtracting or comparing: the finer of each two over the
    /// line, and the coarser of each two under it, so `Int`s stay exact (D120, D267).
    #[cold]
    fn common(
        &mut self,
        left: Expression,
        right: Expression,
        operator: &str,
    ) -> Option<(Expression, Expression, Unit)> {
        let (Some((left_base, left_unit)), Some((right_base, right_unit))) =
            (self.program.types.measured(left.type_id), self.program.types.measured(right.type_id))
        else {
            return None;
        };
        let groups = std::sync::Arc::clone(&self.program.types.unit_groups);
        let same_groups = |left: &[UnitRef], right: &[UnitRef]| {
            left.iter().map(|unit| unit.group).eq(right.iter().map(|unit| unit.group))
        };
        if !same_groups(left_unit.over(), right_unit.over())
            || !same_groups(left_unit.under(), right_unit.under())
            || left_base != right_base
        {
            let (left_text, right_text) = (self.describe(left.type_id), self.describe(right.type_id));
            self.refuse_why(
                right.place,
                format!("`{operator}` has {left_text} on its left, but {right_text} on its right"),
                "units of different groups, as seconds and pixels, don't go together, and a whole number and one written with a point don't mix quietly.",
            );
            return None;
        }
        // Each side's units with the right's in place of the left's where that's the one both go to.
        let brought = |left: &[UnitRef], right: &[UnitRef], finest: bool| {
            let mut units = left.to_vec();
            for (from, to) in matched(&groups, left, right).unwrap_or_default() {
                if finer(&groups, to, from) == finest
                    && let Some(slot) = units.iter_mut().find(|unit| **unit == from)
                {
                    *slot = to;
                }
            }
            units
        };
        let over = brought(left_unit.over(), right_unit.over(), true);
        let under = brought(left_unit.under(), right_unit.under(), false);
        let unit = Unit::of(&over, &under)?.with_point(left_unit.point);
        let mut results = Vec::new();
        for value in [left, right] {
            let own = self.program.types.measured(value.type_id).map_or(left_unit, |(_, unit)| unit);
            let place = value.place;
            match self.converted(value, unit.with_point(own.point), left_base) {
                Ok(converted) => results.push(converted),
                Err(why) => {
                    self.refuse_why(
                        place,
                        format!("this can't be brought to the other side's unit for `{operator}`: {why}"),
                        "units of one group combine where they convert exactly, in the finer unit.",
                    );
                    return None;
                }
            }
        }
        let right = results.pop()?;
        let left = results.pop()?;
        Some((left, right, unit))
    }

    /// trace: D111, D120, D121. Maths and comparing with values that have units: the same group adds and compares
    /// in the finer unit; a point and an amount make a point, and two points' difference is an amount; a number
    /// scales an amount; and multiplying, dividing or raising two values does the same to their units (D267). Maths on
    /// points beyond a span stops as not designed yet.
    #[allow(clippy::too_many_lines)] // one case per operator, each with its own rules
    #[cold]
    pub(super) fn measured_binary(
        &mut self,
        operator: BinaryOperator,
        left: Expression,
        right: Expression,
        operator_place: Place,
        place: Place,
    ) -> Expression {
        let quoted = format!("`{}`", operator.text());
        // trace: D115, D116, D227. A number beside a bigger type that always fits it becomes one, units and all.
        let base_of = |checker: &Self, value: &Expression| {
            checker
                .program
                .types
                .measured(value.type_id)
                .map_or_else(|| checker.program.types.resolve(value.type_id), |(base, _)| base)
        };
        let (left, right) = match (base_of(self, &left), base_of(self, &right)) {
            (first, second) if super::numbers::type_widens(first, second) => (self.widen_measured(left, second), right),
            (first, second) if super::numbers::type_widens(second, first) => (left, self.widen_measured(right, first)),
            _ => (left, right),
        };
        let left_measured = self.program.types.measured(left.type_id);
        let right_measured = self.program.types.measured(right.type_id);
        let left_base = left_measured.map_or_else(|| self.program.types.resolve(left.type_id), |(base, _)| base);
        let right_base = right_measured.map_or_else(|| self.program.types.resolve(right.type_id), |(base, _)| base);
        let binary = |left: Expression, right: Expression, type_id: TypeId| Expression {
            kind: ExpressionKind::Binary { operator, left: Box::new(left), right: Box::new(right) },
            type_id,
            place,
        };
        if left_base != right_base
            && !self.program.types.is_error(left.type_id)
            && !self.program.types.is_error(right.type_id)
        {
            if [(INT, BIN_RAT), (BIN_RAT, INT)].contains(&(left_base, right_base)) {
                self.refuse_mixed(operator_place, &quoted);
            } else {
                let (left_text, right_text) = (self.describe(left.type_id), self.describe(right.type_id));
                self.refuse_why(
                    operator_place,
                    format!("{quoted} has {left_text} on its left, but {right_text} on its right"),
                    "a number written with a point mixes with no exact number, unit or not.",
                );
            }
            return Self::error(place);
        }
        let not_designed = |checker: &mut Self| {
            let what = if left_measured.is_some_and(|(_, unit)| unit.point)
                || right_measured.is_some_and(|(_, unit)| unit.point)
            {
                format!("{quoted} on a point, beyond adding or taking away an amount,")
            } else {
                format!("{quoted} on a value with a unit and a plain number")
            };
            checker.not_designed(operator_place, what);
            Self::error(place)
        };
        match operator {
            BinaryOperator::Add | BinaryOperator::Subtract | BinaryOperator::RemFloor | BinaryOperator::RemTrunc
                if left_measured.is_some() && right_measured.is_some() =>
            {
                let (left_point, right_point) = (
                    left_measured.is_some_and(|(_, unit)| unit.point),
                    right_measured.is_some_and(|(_, unit)| unit.point),
                );
                let point = match (operator, left_point, right_point) {
                    (BinaryOperator::Add, true, true) => {
                        // trace: D121. Two places added is the classic slip.
                        self.refuse_why(
                            operator_place,
                            "`+` adds two points, and two places can't be added",
                            "a point plus an amount is a point, and a point minus a point is the amount between them; two points aren't added.",
                        );
                        return Self::error(place);
                    }
                    (BinaryOperator::Subtract, true, true) => false,
                    (BinaryOperator::Add | BinaryOperator::Subtract, left_point, false) => left_point,
                    (BinaryOperator::Add, false, true) => true,
                    _ if left_point || right_point => return not_designed(self),
                    _ => false,
                };
                let Some((left, right, unit)) = self.common(left, right, operator.text()) else {
                    return Self::error(place);
                };
                let type_id = self.measured_type(left_base, unit.with_point(point));
                // The operands each keep their own point-ness: only the answer's unit changes.
                binary(left, right, type_id)
            }
            BinaryOperator::Add | BinaryOperator::Subtract => {
                // trace: D111. Where something takes a unit, a plain number is refused.
                let plain = if left_measured.is_some() { &right } else { &left };
                self.refuse_why(
                    plain.place,
                    format!("{quoted} has a value with a unit on one side and a plain number on the other"),
                    "a number with a unit is added only to another of its group, so the unit is written on both, as `2 secs + 500 ms`.",
                );
                Self::error(place)
            }
            _ if operator.is_comparison() => {
                if left_measured.is_none() || right_measured.is_none() {
                    self.refuse_why(
                        operator_place,
                        format!("{quoted} compares a value with a unit and a plain number"),
                        "a number with a unit is compared only with another of its group, so the unit is written on both.",
                    );
                    return Self::error(place);
                }
                if left_measured.map(|(_, unit)| unit.point) != right_measured.map(|(_, unit)| unit.point) {
                    return not_designed(self);
                }
                let Some((left, right, _)) = self.common(left, right, operator.text()) else {
                    return Self::error(place);
                };
                binary(left, right, super::types::BOOL)
            }
            BinaryOperator::Multiply | BinaryOperator::Divide | BinaryOperator::DivFloor | BinaryOperator::DivTrunc => {
                let plain = Unit::of(&[], &[]);
                let unit = |measured: Option<(TypeId, Unit)>| measured.map_or(plain, |(_, unit)| Some(unit));
                let (Some(left_unit), Some(right_unit)) = (unit(left_measured), unit(right_measured)) else {
                    return Self::error(place);
                };
                if left_unit.point || right_unit.point {
                    return not_designed(self);
                }
                self.worked_out(operator, (left, left_unit), (right, right_unit), left_base, place)
            }
            _ => not_designed(self),
        }
    }

    /// trace: D113, D120, D246, D267. Two values multiplied or divided, and their units with them: one over the line cancels
    /// the same one under it, or another of its group with a fixed size, which it's brought to first; two of one group on
    /// the same side of the line are brought to one of them where nothing is lost; and the rest stay as they are.
    #[allow(clippy::too_many_lines)] // what cancels, then what meets, then what's left, in order
    #[cold]
    fn worked_out(
        &mut self,
        operator: BinaryOperator,
        (left, left_unit): (Expression, Unit),
        (right, right_unit): (Expression, Unit),
        base: TypeId,
        place: Place,
    ) -> Expression {
        let groups = std::sync::Arc::clone(&self.program.types.unit_groups);
        let dividing = operator != BinaryOperator::Multiply;
        let both_amounts = left_unit.single().is_some() && right_unit.single().is_some();
        // Each side's units, in place, which change as they're brought to the other side's: over the line, then under.
        let mut left_to = [left_unit.over().to_vec(), left_unit.under().to_vec()];
        let mut right_to = [right_unit.over().to_vec(), right_unit.under().to_vec()];
        let mut left_gone = [vec![false; left_to[0].len()], vec![false; left_to[1].len()]];
        let mut right_gone = [vec![false; right_to[0].len()], vec![false; right_to[1].len()]];
        // Whether changing one unit into another, on the side of the line it's on, loses nothing.
        let fits = |from: UnitRef, to: UnitRef, line: usize| {
            let factor = if line == 0 { ratio(&groups, from, to) } else { ratio(&groups, to, from) };
            factor.is_some_and(|factor| keeps_all(base, factor))
        };
        // Where a unit on the left's line stands against one on the right's: dividing turns the right side over.
        let across = |line: usize| if dividing { line } else { 1 - line };
        for same in [true, false] {
            for line in [0, 1] {
                for at in 0..left_to[line].len() {
                    let other = across(line);
                    let unit = left_to[line][at];
                    let found = (0..right_to[other].len()).find(|&index| {
                        !right_gone[other][index]
                            && if same {
                                right_to[other][index] == unit
                            } else {
                                ratio(&groups, unit, right_to[other][index]).is_some()
                            }
                    });
                    let Some(index) = found.filter(|_| !left_gone[line][at]) else { continue };
                    let theirs = right_to[other][index];
                    // An amount goes to a rate's unit, two amounts to the finer, and of two rates the right goes to the
                    // left's; the other way round where that would lose something.
                    let left_moves =
                        if both_amounts { finer(&groups, theirs, unit) } else { left_unit.single().is_some() };
                    let (left_fits, right_fits) = (fits(unit, theirs, line), fits(theirs, unit, other));
                    if if left_moves { left_fits || !right_fits } else { left_fits && !right_fits } {
                        left_to[line][at] = theirs;
                    } else {
                        right_to[other][index] = unit;
                    }
                    left_gone[line][at] = true;
                    right_gone[other][index] = true;
                }
            }
        }
        // What's left on the same side of the line in one group: the finer over it and the coarser under it, or the other
        // where that would lose something, or each as it is.
        for line in [0, 1] {
            for at in 0..left_to[line].len() {
                let other = 1 - across(line);
                for index in 0..right_to[other].len() {
                    let (unit, theirs) = (left_to[line][at], right_to[other][index]);
                    if left_gone[line][at]
                        || right_gone[other][index]
                        || unit == theirs
                        || ratio(&groups, unit, theirs).is_none()
                    {
                        continue;
                    }
                    let left_moves = finer(&groups, theirs, unit) == (line == 0);
                    let (left_fits, right_fits) = (fits(unit, theirs, line), fits(theirs, unit, other));
                    if left_fits && (left_moves || !right_fits) {
                        left_to[line][at] = theirs;
                    } else if right_fits {
                        right_to[other][index] = unit;
                    }
                }
            }
        }
        let kept = |units: &[UnitRef], gone: &[bool]| -> Vec<UnitRef> {
            units.iter().zip(gone).filter(|(_, gone)| !**gone).map(|(unit, _)| *unit).collect()
        };
        let side = |line: usize| {
            let other = 1 - across(line);
            [kept(&left_to[line], &left_gone[line]), kept(&right_to[other], &right_gone[other])].concat()
        };
        let (Some(result), Some(left_to), Some(right_to)) = (
            Unit::cancelled(&side(0), &side(1)),
            Unit::of(&left_to[0], &left_to[1]),
            Unit::of(&right_to[0], &right_to[1]),
        ) else {
            self.refuse_long_unit(place);
            return Self::error(place);
        };
        let mut sides = Vec::with_capacity(2);
        for (value, to) in [(left, left_to), (right, right_to)] {
            let at = value.place;
            if to.is_plain() {
                sides.push(value);
                continue;
            }
            match self.converted(value, to, base) {
                Ok(converted) => sides.push(converted),
                Err(why) => {
                    self.refuse_why(
                        at,
                        format!("this can't be brought to the other side's unit: {why}"),
                        "units cancel where one is the same as the other, or another of its group that converts exactly, as `px per secs` times `secs` gives `px`.",
                    );
                    return Self::error(place);
                }
            }
        }
        let (Some(right), Some(left)) = (sides.pop(), sides.pop()) else { return Self::error(place) };
        Expression {
            kind: ExpressionKind::Binary { operator, left: Box::new(left), right: Box::new(right) },
            type_id: self.measured_type(base, result),
            place,
        }
    }

    /// trace: D267, D275. A value with a unit raised to a whole number written out, and its unit with it, as `(4.0 px) ** 2`,
    /// which is in `px times px`.
    #[cold]
    pub(super) fn measured_power(
        &mut self,
        left: Expression,
        right: &syntax::Expression<'a>,
        place: Place,
    ) -> Expression {
        let Some((base, unit)) = self.program.types.measured(left.type_id) else { return Self::error(place) };
        if unit.point {
            self.not_designed(place, "`**` on a point, beyond adding or taking away an amount,");
            return Self::error(place);
        }
        let exponent = self.expression(right, Some(INT));
        let ExpressionKind::Int(power) = exponent.kind else {
            if !matches!(exponent.kind, ExpressionKind::Error) {
                let unit_text = self.program.types.unit_text(unit);
                self.refuse_why(
                    right.place,
                    "a value with a unit is raised to a whole number written out",
                    &format!("the answer's unit goes by the power, as `{unit_text}` to the power of 2 is {}, so it has to be known before the script runs.", self.squared_text(unit)),
                );
            }
            return Self::error(place);
        };
        if base == INT && power < 0 {
            self.refuse_why(
                right.place,
                "a whole number to a negative power isn't a whole number",
                "a whole number's power is 0 or more; a number written with a point, as `2.0`, can be raised to a negative one.",
            );
            return Self::error(place);
        }
        let times = usize::try_from(power.unsigned_abs()).unwrap_or(usize::MAX).min(MOST_UNITS + 1);
        let (over, under) = (unit.over().repeat(times), unit.under().repeat(times));
        let raised = if power < 0 { Unit::of(&under, &over) } else { Unit::of(&over, &under) };
        let Some(raised) = raised else {
            self.refuse_long_unit(place);
            return Self::error(place);
        };
        // A number with a point is raised to one with a point, as plain ones are (D50).
        #[allow(clippy::cast_precision_loss, reason = "past 8 the unit is refused, unless there's none left")]
        let exponent = if base == BIN_RAT {
            Expression { kind: ExpressionKind::BinRat(power as f64), type_id: BIN_RAT, ..exponent }
        } else {
            exponent
        };
        Expression {
            kind: ExpressionKind::Binary {
                operator: BinaryOperator::Power,
                left: Box::new(left),
                right: Box::new(exponent),
            },
            type_id: self.measured_type(base, raised),
            place,
        }
    }

    /// A unit multiplied by itself, as a message shows it.
    #[cold]
    fn squared_text(&self, unit: Unit) -> String {
        Unit::of(&unit.over().repeat(2), &unit.under().repeat(2))
            .map_or_else(|| "longer".to_owned(), |unit| format!("`{}`", self.program.types.unit_text(unit)))
    }

    /// trace: D267. The unit whose square a unit is, as `px` for `px times px`: each of its units there twice as often.
    #[cold]
    pub(super) fn square_root_of(unit: Unit) -> Option<Unit> {
        let half = |units: &[UnitRef]| -> Option<Vec<UnitRef>> {
            units.chunks(2).map(|pair| matches!(pair, [first, second] if first == second).then(|| pair[0])).collect()
        };
        if unit.point { None } else { Unit::of(&half(unit.over())?, &half(unit.under())?) }
    }

    /// The angle built-ins' unit for an angle with one: 0 for `rads`, 1 for `degs`, 2 for `turns` (D113).
    pub(super) fn angle_unit(&self, type_id: TypeId) -> Option<Result<u8, ()>> {
        let (_, unit) = self.program.types.measured(type_id)?;
        let Some(angle) = unit.single().filter(|angle| angle.group == 1 && !unit.point) else { return Some(Err(())) };
        let group = self.program.types.unit_groups.get(usize::from(angle.group))?;
        let member = group.members.get(usize::from(angle.member))?;
        Some(match member.name.as_str() {
            "rads" => Ok(0),
            "degs" => Ok(1),
            "turns" => Ok(2),
            _ => Err(()),
        })
    }

    /// `rads`, the unit `asin`, `acos` and `atan2` give their angle in (D113).
    #[cold]
    pub(super) fn radians(&mut self) -> TypeId {
        let unit = Unit::one(UnitRef { group: 1, member: 2 });
        self.measured_type(BIN_RAT, unit)
    }
}
