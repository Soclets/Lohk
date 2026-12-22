//! Units: optional, part of a number's type, written bare after a number, converting by themselves where nothing is
//! lost, and worked out through `*` and `/` (D111 to D113, D120 to D123).
//!
//! A value with a unit is a bare number in that unit when the script runs; every conversion is worked out here and
//! becomes a multiplication by an exact integer, or a scaling rounded once.

use super::Checker;
use super::tree::{Conversion, Expression, ExpressionKind};
use super::types::{
    DECIMAL, FLOAT, HUGE_DECIMAL, HUGE_INT, INT, Size, Type, TypeId, TypeTable, Unit, UnitGroupType, UnitMemberType,
    UnitRef,
};
use crate::big::Big;
use crate::message::{Message, Place};
use crate::syntax::tree::{self as syntax, BinaryOperator};

/// Whether a number type is one kept on the heap: an exact number, or one of any size (D115, D116).
pub(super) fn is_big(base: TypeId) -> bool {
    matches!(base, HUGE_INT | DECIMAL | HUGE_DECIMAL)
}

/// trace: D116, D244. An exact number or one of any size times a unit's size: multiplied by what's over the line, then
/// divided by what's under it, each only where it changes anything, as the number's own `*` and `/` do. `plain` is the
/// number's type without its unit.
pub(super) fn scaled_exactly(value: Expression, size: Size, plain: TypeId, type_id: TypeId) -> Expression {
    let place = value.place;
    let base = value.type_id;
    let steps = [(BinaryOperator::Multiply, size.numerator), (BinaryOperator::Divide, size.denominator)];
    let mut scaled = value;
    for (operator, amount) in steps {
        if amount == 1 {
            continue;
        }
        let amount = super::numbers::constant(Big::from_u128(amount), plain, place);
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

/// trace: D120, D221. How a value in one unit becomes one in another: the factor to multiply by, when there's a
/// fixed one.
pub(super) fn unit_factor(groups: &[UnitGroupType], from: Unit, to: Unit) -> Option<Size> {
    if from.point != to.point {
        return None;
    }
    let top = ratio(groups, from.top, to.top)?;
    let per = match (from.per, to.per) {
        (None, None) => Size::ONE,
        // Per one `from.per` is per `ratio` of `to.per`, so the value is divided by that ratio.
        (Some(from_per), Some(to_per)) => ratio(groups, from_per, to_per)?,
        _ => return None,
    };
    top.over(per)
}

/// trace: D246. What's wrong with measuring a value in `from`, whose unit has no fixed size, in `to`, and what to do about
/// it: divide or multiply by a rate between the two first. `who` is what would measure it. Nothing when both have a size.
pub(super) fn no_fixed_size(types: &TypeTable, from: Unit, to: Unit, who: &str) -> Option<(String, String)> {
    let size =
        |unit: UnitRef| types.unit_groups.get(usize::from(unit.group))?.members.get(usize::from(unit.member))?.size;
    if from.top.group != to.top.group || from.per.is_some() || to.per.is_some() {
        return None;
    }
    if size(from.top).is_some() && size(to.top).is_some() {
        return None;
    }
    let (from_text, to_text) = (types.unit_name(from.top), types.unit_name(to.top));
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
    let loose = if size(from.top).is_none() { &from_text } else { &to_text };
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
    /// trace: D123. Each `group.unit`: exactly one member marked `base`, and each other so many of an earlier one,
    /// exactly; one written with `~` has no fixed size, so it never converts by itself.
    pub(super) fn declare_unit_groups(&mut self, script: &'a syntax::Script<'a>) {
        // trace: D111, D123. The host's groups first, checked when it declared them.
        for group in self.host_units {
            let mut members: Vec<UnitMemberType> = Vec::new();
            for (name, size) in &group.members {
                let size = match size.split_once(' ') {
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
        for item in &script.items {
            let syntax::Item::UnitGroup(group) = item else { continue };
            if self.program.types.unit_groups.iter().any(|known| known.name == group.name.text) {
                self.refuse_why(
                    group.name.place,
                    format!("the unit group `{}` is declared twice, or is one of Wax's own", group.name.text),
                    "each unit group is declared once; `time`, `angle` and `distance` are Wax's own.",
                );
                continue;
            }
            let bases = group.members.iter().filter(|member| member.size.is_none()).count();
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
                    None => Some(Size::ONE),
                    Some((amount, unit)) => {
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
            self.program.types.unit_groups_mut().push(UnitGroupType { name: group.name.text.to_owned(), members });
        }
    }

    /// An amount as written in a unit's definition times an earlier unit's size: the number as written, marked
    /// inexact when it's written with `~` (D123).
    fn amount_times(&mut self, amount: &syntax::Expression<'a>, size: Option<Size>) -> Option<Size> {
        let size = size?;
        let (amount_numerator, amount_denominator, inexact) = match &amount.kind {
            syntax::ExpressionKind::Int(digits) => (digits.replace('_', "").parse::<u128>().ok()?, 1, false),
            syntax::ExpressionKind::Float { text, approximate } => {
                let text = text.replace('_', "");
                let text = text.trim_start_matches('~');
                let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
                let digits = format!("{whole}{fraction}").parse::<u128>().ok()?;
                (digits, 10u128.checked_pow(u32::try_from(fraction.len()).ok()?)?, *approximate)
            }
            _ => {
                self.refuse_why(
                    amount.place,
                    "a unit's size is a number written out",
                    "a unit is so many of an earlier one, as `_::dollars = 100 cents`.",
                );
                return None;
            }
        };
        if amount_numerator == 0 {
            self.refuse(amount.place, "a unit's size can't be 0");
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
        let mut found: Vec<UnitRef> = Vec::new();
        for (group_index, group) in groups.iter().enumerate() {
            if name.group.as_ref().is_some_and(|written| written.text != group.name) {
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
                    Some(group) if !groups.iter().any(|known| known.name == group.text) => {
                        format!("there's no unit group named `{}`", group.text)
                    }
                    Some(group) => format!("the unit group `{}` has no unit `{}`", group.text, name.name.text),
                    None => format!("there's no unit named `{}`", name.name.text),
                };
                self.refuse_why(
                    name.name.place,
                    what,
                    "Wax's units are `ms`, `secs`, `mins`, `frames`, `degs`, `rads`, `turns`, `px` and `tiles`; a script declares its own with `group.unit`.",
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
                "a unit to be filled in is declared in `< >` right after its procedure's name, and stands after a number, as in\nproc biggest<?U: any.unit>(a `0.0 ?U`) `0.0 ?U`",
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

    /// A unit as written, found: `secs`, `px.point`, `px per secs` (D112, D120, D121).
    pub(super) fn resolve_unit(&mut self, written: &syntax::UnitWritten<'a>) -> Option<Unit> {
        let top = self.unit_ref(&written.top)?;
        let per = match &written.per {
            Some(per) => Some(self.unit_ref(per)?),
            None => None,
        };
        if written.point && per.is_some() {
            self.refuse_why(
                written.place,
                "a rate isn't a point",
                "`.point` marks a place counted from a fixed one, as `px.point`; a rate, as `px per secs`, is an amount.",
            );
            return None;
        }
        Some(Unit { top, per, point: written.point })
    }

    /// A unit a host wrote for a door's value (D111), found as a script's is; a refusal names the host's unit.
    pub(super) fn host_unit(&mut self, text: &'a str) -> Option<Unit> {
        fn name(text: &str) -> syntax::UnitName<'_> {
            syntax::UnitName {
                group: text.split_once("::").map(|(group, _)| syntax::Word { text: group, place: Place::default() }),
                name: syntax::Word {
                    text: text.split_once("::").map_or(text, |(_, name)| name),
                    place: Place::default(),
                },
            }
        }
        let (top, per) = text.split_once(" per ").map_or((text, None), |(top, per)| (top, Some(per)));
        let (top, point) = top.strip_suffix(".point").map_or((top, false), |top| (top, true));
        let written = syntax::UnitWritten { top: name(top), point, per: per.map(name), place: Place::default() };
        let before = self.messages.len();
        let unit = self.resolve_unit(&written);
        for message in self.messages.iter_mut().skip(before) {
            message.file = format!("the host's unit `{text}`");
        }
        unit
    }

    /// The type of an `Int` or `Float` with a unit.
    pub(super) fn measured_type(&mut self, base: TypeId, unit: Unit) -> TypeId {
        self.program.types.intern(Type::Measured { base, unit })
    }

    /// How a value in one unit becomes a value in another of the same groups: the factor to multiply by, as a
    /// fraction, when there's a fixed one (D120).
    fn factor(&self, from: Unit, to: Unit) -> Option<Size> {
        unit_factor(&self.program.types.unit_groups, from, to)
    }

    /// A value moved into another unit of its groups, or `Err` with why it can't be (D120): into an `Int` only by
    /// an integer of times, into a `Float` by any fixed fraction, rounded once.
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
        // trace: D227. A unit never changes which number types mix: an `Int` goes into a `Float` only written out.
        if from_base == INT && to_base == FLOAT {
            return Err("a whole number doesn't become one with a point by itself, unit or not".to_owned());
        }
        let Some(size) = self.factor(from, to) else {
            let (from_text, to_text) = (self.program.types.unit_text(from), self.program.types.unit_text(to));
            return Err(format!("`{from_text}` doesn't convert to `{to_text}` by itself"));
        };
        let to_float = to_base == FLOAT;
        if from_base == FLOAT && !to_float {
            return Err("a number with a point doesn't become a whole one by itself".to_owned());
        }
        if from_base == INT && to_base == INT && !size.is_int() {
            let (from_text, to_text) = (self.program.types.unit_text(from), self.program.types.unit_text(to));
            return Err(format!("`{from_text}` in `{to_text}` isn't always a whole number"));
        }
        let place = value.place;
        Ok(Expression {
            kind: ExpressionKind::Convert {
                conversion: Conversion::Scale { size, from_int: from_base == INT, to_float },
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
        let fits = if to_base == HUGE_INT { size.is_int() } else { size.ends_in_tens() };
        if !fits {
            return Err(format!("`{from_text}` in `{to_text}` isn't always exact"));
        }
        Ok(scaled_exactly(value, size, to_base, target))
    }

    /// A number, with a unit or without, made the bigger number type `to_base`, with the same unit (D115, D116, D244).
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
        let works_out = |unit: Unit| {
            unit.top.group == super::types::UNIT_VARIABLE
                || unit.per.is_some_and(|per| per.group == super::types::UNIT_VARIABLE)
        };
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
            } else if found_unit.per.is_some() && wanted_unit.per.is_none() {
                (
                    format!("this is in `{found_text}`, a rate, but a unit to be filled in here is one unit"),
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
                if plain != INT && plain != FLOAT && !is_big(plain) && !self.program.types.is_open(plain) {
                    return value;
                }
                if self.program.types.is_open(plain) {
                    return value;
                }
                let unit_text = self.program.types.unit_text(unit);
                let mut message = Message::refused(value.place, format!("this plain number goes where `{unit_text}` is wanted"))
                    .with_why("where something takes a unit, the number says it, so seconds and milliseconds, or degrees and radians, can't be mixed up.");
                // An integer written where a `Float` with a unit goes gets its `.0` in the fix too (D16).
                let point = if plain == INT && base == FLOAT { ".0" } else { "" };
                if matches!(value.kind, ExpressionKind::Int(_) | ExpressionKind::Float(_) | ExpressionKind::Number(_))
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
                if plain == INT || plain == FLOAT || is_big(plain) {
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
    fn refuse_landing(&mut self, value: &Expression, wanted: TypeId, base: TypeId, why: &str) {
        let (found, wanted_text) = (self.describe(value.type_id), self.describe(wanted));
        let found_base = self.program.types.measured(value.type_id).map(|(found_base, _)| found_base);
        let mut message =
            Message::refused(value.place, format!("this is {found}, but {wanted_text} goes here, and {why}"));
        if found_base == Some(INT) && base == FLOAT {
            // trace: D227. An `Int` with a unit is written as a `Float` where one goes: the number
            // written out gets its `.0`.
            message = message.with_why("a whole number (`Int`) and one written with a point (`Float`) don't mix quietly, unit or not, so the point is written, as `2.0 secs`.");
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
        if base != INT && base != FLOAT && !is_big(base) {
            return Self::error(place);
        }
        let type_id = self.measured_type(base, unit);
        Expression { type_id, place, ..checked }
    }

    /// trace: D122. `value in unit`: the plain number a value is, measured in a unit of its own group. It's a
    /// `Int` when the count is always an integer, and a `Float` otherwise.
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
        let target = Unit { point: from.point, ..target };
        if self.factor(from, target).is_none() && from.top.group == super::types::UNIT_PARAMETER {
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
            // trace: D115, D244. One of any size is measured in a finer unit by a whole number of times; an exact number
            // divides as its own `/` does (D116).
            if base == HUGE_INT && !size.is_int() {
                self.not_designed(
                    unit.place,
                    "a whole number of any size measured in a unit it isn't always a whole number of",
                );
                return Self::error(place);
            }
            if size.inexact || size.pi != 0 {
                self.not_designed(unit.place, "an exact number measured in a unit whose size isn't exact");
                return Self::error(place);
            }
            return Expression { place, ..scaled_exactly(Expression { type_id: base, ..checked }, size, base, base) };
        }
        let whole = base == INT && size.is_int();
        let plain = if whole { INT } else { FLOAT };
        if size == Size::ONE && base == plain {
            return Expression { type_id: plain, place, ..checked };
        }
        Expression {
            kind: ExpressionKind::Convert {
                conversion: Conversion::Scale { size, from_int: base == INT, to_float: !whole },
                value: Box::new(checked),
            },
            type_id: plain,
            place,
        }
    }

    /// trace: D221. A value whose unit is filled in, `?U`, measured in a named unit: allowed only where `?U` is
    /// limited to that unit's group, checked once, here in the body; the factor comes with each instance.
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
        let limit = types.unit_parameter_limit(from.top.member).flatten();
        let group_name =
            |group: u16| types.unit_groups.get(usize::from(group)).map_or("?", |found| found.name.as_str());
        let why = match limit {
            _ if from.per.is_some() || target.per.is_some() => {
                format!("a value in `{from_text}` is measured `to {from_text}`, its own unit.")
            }
            None => format!(
                "`{from_text}` takes any unit, so it's measured only `to {from_text}`; one limited to a group, as `<{from_text}: time>`, is measured in that group's units too."
            ),
            Some(group) if group != target.top.group => format!(
                "`{from_text}` is a unit of `{}`, so it's measured in `{}`'s units, or `to {from_text}`.",
                group_name(group),
                group_name(group)
            ),
            Some(_) => {
                return Expression {
                    kind: ExpressionKind::Convert {
                        conversion: Conversion::ScaleLater { from, to: target, from_int: base == INT },
                        value: Box::new(checked),
                    },
                    type_id: if is_big(base) { base } else { FLOAT },
                    place,
                };
            }
        };
        self.refuse_why(unit_place, format!("a value in `{from_text}` isn't measured in `{to_text}`"), &why);
        Self::error(place)
    }

    /// Two values with units brought to one unit for adding, subtracting or comparing: the finer of the two, and
    /// for a rate the coarser per, so `Int`s stay exact (D120).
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
        let groups = &self.program.types.unit_groups;
        let same_groups = left_unit.top.group == right_unit.top.group
            && left_unit.per.map(|unit| unit.group) == right_unit.per.map(|unit| unit.group);
        if !same_groups || left_base != right_base {
            let (left_text, right_text) = (self.describe(left.type_id), self.describe(right.type_id));
            self.refuse_why(
                right.place,
                format!("`{operator}` has {left_text} on its left, but {right_text} on its right"),
                "units of different groups, as seconds and pixels, don't go together, and a whole number and one written with a point don't mix quietly.",
            );
            return None;
        }
        let top = if finer(groups, right_unit.top, left_unit.top) { right_unit.top } else { left_unit.top };
        let per = match (left_unit.per, right_unit.per) {
            (Some(left_per), Some(right_per)) => {
                Some(if finer(groups, left_per, right_per) { right_per } else { left_per })
            }
            (per, _) => per,
        };
        let point = left_unit.point;
        let mut results = Vec::new();
        for value in [left, right] {
            let own = self.program.types.measured(value.type_id).map_or(left_unit, |(_, unit)| unit);
            let place = value.place;
            match self.converted(value, Unit { top, per, point: own.point }, left_base) {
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
        Some((left, right, Unit { top, per, point }))
    }

    /// trace: D111, D120, D121. Maths and comparing with values that have units: the same group adds and compares
    /// in the finer unit; a point and an amount make a point, and two points' difference is an amount; a number
    /// scales an amount; a rate times its own unit, or an amount divided by another of a different group, works the
    /// units out. Anything whose unit has no written form stops as not designed yet.
    #[allow(clippy::too_many_lines)] // one case per operator, each with its own rules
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
            if [(INT, FLOAT), (FLOAT, INT)].contains(&(left_base, right_base)) {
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
            checker.not_designed(
                operator_place,
                format!("{quoted} on these units, whose answer's unit has no written form,"),
            );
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
                let type_id = self.measured_type(left_base, Unit { point, ..unit });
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
            BinaryOperator::Multiply => match (left_measured, right_measured) {
                (Some((_, unit)), None) | (None, Some((_, unit))) => {
                    if unit.point {
                        return not_designed(self);
                    }
                    let type_id = self.measured_type(left_base, unit);
                    binary(left, right, type_id)
                }
                (Some((_, first)), Some((_, second))) => {
                    self.cancelled(operator, (left, first), (right, second), operator_place, place)
                }
                (None, None) => binary(left, right, left_base),
            },
            BinaryOperator::Divide | BinaryOperator::DivFloor | BinaryOperator::DivTrunc => {
                match (left_measured, right_measured) {
                    (Some((_, unit)), None) => {
                        if unit.point {
                            return not_designed(self);
                        }
                        let type_id = self.measured_type(left_base, unit);
                        binary(left, right, type_id)
                    }
                    (Some((_, first)), Some((_, second)))
                        if first.per.is_none() && second.per.is_none() && !first.point && !second.point =>
                    {
                        if first.top.group == second.top.group {
                            // An amount divided by another of its group is a plain number.
                            let Some((left, right, _)) = self.common(left, right, operator.text()) else {
                                return Self::error(place);
                            };
                            binary(left, right, left_base)
                        } else if operator == BinaryOperator::Divide {
                            // trace: D120. An amount divided by another of a different group is a rate.
                            let type_id = self
                                .measured_type(left_base, Unit { top: first.top, per: Some(second.top), point: false });
                            binary(left, right, type_id)
                        } else {
                            not_designed(self)
                        }
                    }
                    (Some((_, first)), Some((_, second))) => {
                        self.cancelled(operator, (left, first), (right, second), operator_place, place)
                    }
                    // trace: D246. A plain number divided by a rate turns it over: `1.0 / fps` is `secs per frames`.
                    (None, Some((_, Unit { top, per: Some(per), point: false }))) => {
                        let type_id = self.measured_type(left_base, Unit { top: per, per: Some(top), point: false });
                        binary(left, right, type_id)
                    }
                    _ => not_designed(self),
                }
            }
            _ => not_designed(self),
        }
    }

    /// trace: D113, D120, D246. Two values with units multiplied or divided, where a rate is one of them: units cancel as
    /// in maths, one over the line against the same one, or another of its group with a fixed size, under it. What's
    /// left is an amount, a rate or a plain number; anything else has no written form.
    fn cancelled(
        &mut self,
        operator: BinaryOperator,
        (left, left_unit): (Expression, Unit),
        (right, right_unit): (Expression, Unit),
        operator_place: Place,
        place: Place,
    ) -> Expression {
        let base = self.program.types.measured(left.type_id).map_or(FLOAT, |(base, _)| base);
        let groups = std::sync::Arc::clone(&self.program.types.unit_groups);
        let same = |first: UnitRef, second: UnitRef| ratio(&groups, first, second).is_some();
        let dividing = operator != BinaryOperator::Multiply;
        // Dividing turns the right side over, so its unit goes under the line and its `per` over it.
        let (right_over, right_under) =
            if dividing { (right_unit.per, Some(right_unit.top)) } else { (Some(right_unit.top), right_unit.per) };
        let (mut over, mut under) = (Some(left_unit.top), left_unit.per);
        let (mut more_over, mut more_under) = (right_over, right_under);
        // Each unit that cancels is brought to the other side's: an amount to the rate's, and of two rates the right.
        let (mut left_to, mut right_to) = (left_unit, right_unit);
        let left_is_amount = left_unit.per.is_none();
        if let (Some(first), Some(second)) = (over, more_under)
            && same(first, second)
        {
            if left_is_amount {
                left_to.top = second;
            } else if dividing {
                right_to.top = first;
            } else {
                right_to.per = Some(first);
            }
            (over, more_under) = (None, None);
        }
        if let (Some(first), Some(second)) = (under, more_over)
            && same(first, second)
        {
            if dividing {
                right_to.per = Some(first);
            } else {
                right_to.top = first;
            }
            (under, more_over) = (None, None);
        }
        let result = match (over.xor(more_over), under.xor(more_under)) {
            _ if left_unit.point || right_unit.point => None,
            _ if (over.is_some() && more_over.is_some()) || (under.is_some() && more_under.is_some()) => None,
            (Some(top), per) => Some(self.measured_type(base, Unit { top, per, point: false })),
            (None, None) => Some(base),
            (None, Some(_)) => None,
        };
        let Some(type_id) = result else {
            self.not_designed(
                operator_place,
                format!("`{}` on these units, whose answer's unit has no written form,", operator.text()),
            );
            return Self::error(place);
        };
        let mut sides = Vec::with_capacity(2);
        for (value, to) in [(left, left_to), (right, right_to)] {
            let at = value.place;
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
            type_id,
            place,
        }
    }

    /// The angle built-ins' unit for an angle with one: 0 for `rads`, 1 for `degs`, 2 for `turns` (D113).
    pub(super) fn angle_unit(&self, type_id: TypeId) -> Option<Result<u8, ()>> {
        let (_, unit) = self.program.types.measured(type_id)?;
        let group = self.program.types.unit_groups.get(usize::from(unit.top.group))?;
        if group.name != "angle" || unit.per.is_some() || unit.point || unit.top.group != 1 {
            return Some(Err(()));
        }
        let member = group.members.get(usize::from(unit.top.member))?;
        Some(match member.name.as_str() {
            "rads" => Ok(0),
            "degs" => Ok(1),
            "turns" => Ok(2),
            _ => Err(()),
        })
    }

    /// `rads`, the unit `asin`, `acos` and `atan2` give their angle in (D113).
    pub(super) fn radians(&mut self) -> TypeId {
        let unit = Unit { top: UnitRef { group: 1, member: 2 }, per: None, point: false };
        self.measured_type(FLOAT, unit)
    }
}
