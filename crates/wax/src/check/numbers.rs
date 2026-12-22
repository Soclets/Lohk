//! `HugeInt`, `Decimal` and `HugeDecimal` in a script (D115, D116, D119, D125 to D127): where a number becomes a
//! bigger type by itself, what a number written out becomes beside one, the operations each takes, and `as`, which
//! turns a value into another type (D247, D248, D250).

use super::tree::{Conversion, Expression, ExpressionKind, NumberConversion, NumberHow, NumberType, Rounding};
use super::types::{BOOL, DECIMAL, ERROR, FLOAT, HUGE_DECIMAL, HUGE_INT, INT, TEXT, TypeId};
use super::{Checker, Requirement};
use crate::decimal::{Decimal, HugeDecimal, Number};
use crate::message::{Message, Place};
use crate::syntax::tree::{self as syntax, BinaryOperator, UnaryOperator};

/// Why a whole number and one with a point don't mix (D16, D247, Unio D162).
pub(super) const MIXED: &str = "a whole number (`Int`) and one written with a point (`Float`) don't mix quietly: write the point, as `2.0`, or turn the whole number into one, as in\nspeed * (lives as `0.0`)";

/// The ways a number with a fraction becomes a whole number (D248, Unio D178).
const ROUNDING_WAYS: &str = "`as.floor` goes down, `as.ceil` up, `as.trunc` cuts the end off, `as.nearest` takes the nearest, halves away from zero, and `as.nearest.even` halves to the even one, as in\nwhole = speed as.floor `0`";

/// The type a number type is.
fn type_of(number: NumberType) -> TypeId {
    match number {
        NumberType::Int => INT,
        NumberType::Float => FLOAT,
        NumberType::Text => TEXT,
        NumberType::Huge => HUGE_INT,
        NumberType::Decimal => DECIMAL,
        NumberType::HugeDecimal => HUGE_DECIMAL,
    }
}

/// trace: D115, D116. Whether a number of one type always fits exactly in another, so it becomes one by itself.
fn widens(from: NumberType, to: NumberType) -> bool {
    matches!(
        (from, to),
        (NumberType::Int, NumberType::Huge | NumberType::Decimal | NumberType::HugeDecimal)
            | (NumberType::Huge | NumberType::Decimal, NumberType::HugeDecimal)
    )
}

/// Whether a number type always fits exactly in another, by their types (D115, D116).
pub(super) fn type_widens(from: TypeId, to: TypeId) -> bool {
    let number = |type_id: TypeId| match type_id {
        INT => Some(NumberType::Int),
        HUGE_INT => Some(NumberType::Huge),
        DECIMAL => Some(NumberType::Decimal),
        HUGE_DECIMAL => Some(NumberType::HugeDecimal),
        _ => None,
    };
    matches!((number(from), number(to)), (Some(from), Some(to)) if widens(from, to))
}

/// A whole amount as a constant of the number type `type_id`, for a unit's size (D244).
pub(super) fn constant(amount: crate::big::Big, type_id: TypeId, place: Place) -> Expression {
    let exact = HugeDecimal::from_big(amount);
    let number = match type_id {
        DECIMAL => Decimal::rounded(&exact).map_or_else(|_| Number::HugeDecimal(exact), Number::Decimal),
        HUGE_DECIMAL => Number::HugeDecimal(exact),
        _ => Number::Huge(exact.coefficient),
    };
    Expression { kind: ExpressionKind::Number(number), type_id, place }
}

/// Whether an expression is a number written out with its unit, or one with a `-` in front (D119, D244).
pub(super) fn is_measured_literal(expression: &syntax::Expression) -> bool {
    match &expression.kind {
        syntax::ExpressionKind::Measured { .. } => true,
        syntax::ExpressionKind::Unary { operator: UnaryOperator::Negate, operand } => {
            matches!(operand.kind, syntax::ExpressionKind::Measured { .. })
        }
        _ => false,
    }
}

/// Whether an expression is a number written out, or one with a `-` in front.
pub(super) fn is_literal(expression: &syntax::Expression) -> bool {
    match &expression.kind {
        syntax::ExpressionKind::Int(_) | syntax::ExpressionKind::Float { .. } => true,
        syntax::ExpressionKind::Unary { operator: UnaryOperator::Negate, operand } => {
            matches!(operand.kind, syntax::ExpressionKind::Int(_) | syntax::ExpressionKind::Float { .. })
        }
        _ => false,
    }
}

/// A constant widened to a bigger type.
fn widened_constant(value: &ExpressionKind, to: NumberType) -> Option<Number> {
    let exact = match value {
        ExpressionKind::Int(whole) => HugeDecimal::from_int(*whole),
        ExpressionKind::Number(Number::Huge(big)) => HugeDecimal::from_big(big.clone()),
        ExpressionKind::Number(Number::Decimal(decimal)) => decimal.exact(),
        _ => return None,
    };
    Some(match to {
        NumberType::Huge => Number::Huge(exact.coefficient),
        NumberType::Decimal => Number::Decimal(Decimal::rounded(&exact).ok()?),
        NumberType::HugeDecimal => Number::HugeDecimal(exact),
        _ => return None,
    })
}

impl<'a> Checker<'a> {
    /// The number type a value's type is, when it's one of them, or text.
    pub(super) fn number_type(&mut self, type_id: TypeId) -> Option<NumberType> {
        match self.program.types.resolve(type_id) {
            INT => Some(NumberType::Int),
            FLOAT => Some(NumberType::Float),
            TEXT => Some(NumberType::Text),
            HUGE_INT => Some(NumberType::Huge),
            DECIMAL => Some(NumberType::Decimal),
            HUGE_DECIMAL => Some(NumberType::HugeDecimal),
            _ => None,
        }
    }

    /// Which of the three new number types a type is, when it's one.
    pub(super) fn big_number(&mut self, type_id: TypeId) -> Option<NumberType> {
        self.number_type(type_id)
            .filter(|number| matches!(number, NumberType::Huge | NumberType::Decimal | NumberType::HugeDecimal))
    }

    /// A value made the bigger number type it fits in exactly (D115, D116).
    fn widen(value: Expression, from: NumberType, to: NumberType) -> Expression {
        let place = value.place;
        if let Some(constant) = widened_constant(&value.kind, to) {
            return Expression { kind: ExpressionKind::Number(constant), type_id: type_of(to), place };
        }
        Expression {
            kind: ExpressionKind::Convert {
                conversion: Conversion::Number(NumberConversion { from, to, how: NumberHow::Exact }),
                value: Box::new(value),
            },
            type_id: type_of(to),
            place,
        }
    }

    /// trace: D115, D116. A value landing where a bigger number type is wanted becomes one, where it always fits.
    pub(super) fn land_number(&mut self, value: Expression, wanted: TypeId) -> Expression {
        let Some(to) = self.big_number(wanted) else { return value };
        let Some(from) = self.number_type(value.type_id) else { return value };
        if widens(from, to) { Self::widen(value, from, to) } else { value }
    }

    /// trace: D115, D116, D119. A number written out where a `HugeInt`, `Decimal` or `HugeDecimal` is wanted is
    /// one, exactly as written; nothing when none is wanted, or a `HugeInt` is wanted and it has a point.
    pub(super) fn number_literal(
        &mut self,
        literal: &syntax::ExpressionKind<'a>,
        negative: bool,
        wanted: Option<TypeId>,
        place: Place,
    ) -> Option<Expression> {
        let to = self.big_number(wanted?)?;
        let (text, approximate) = match literal {
            syntax::ExpressionKind::Int(digits) => (*digits, false),
            syntax::ExpressionKind::Float { .. } if to == NumberType::Huge => return None,
            syntax::ExpressionKind::Float { text, approximate } => (*text, *approximate),
            _ => return None,
        };
        if approximate {
            self.refuse_why(
                place,
                "a number beside an exact one is exact as it's written, so it takes no `~`",
                "a `~` marks a number that's only close to what's written; an exact number (`Decimal`, IEEE 754 decimal128) counts in tens, so `0.1` is exact.",
            );
            return Some(Self::error(place));
        }
        let Some(exact) = HugeDecimal::read(text) else { return Some(Self::error(place)) };
        let exact = if negative { exact.negated() } else { exact };
        let number = match to {
            NumberType::Huge => Number::Huge(exact.coefficient),
            NumberType::Decimal => match Decimal::rounded(&exact) {
                Ok(decimal) if decimal.exact().compare(&exact) == std::cmp::Ordering::Equal => Number::Decimal(decimal),
                _ => {
                    self.refuse_why(
                        place,
                        format!("`{text}` has more digits than an exact number keeps"),
                        "an exact number (`Decimal`, IEEE 754 decimal128) keeps 34 digits.",
                    );
                    return Some(Self::error(place));
                }
            },
            _ => Number::HugeDecimal(exact),
        };
        Some(Expression { kind: ExpressionKind::Number(number), type_id: type_of(to), place })
    }

    /// trace: D115, D116, D127. Maths and comparisons where one side is a `HugeInt`, `Decimal` or `HugeDecimal`:
    /// the other side becomes its type when it fits exactly, and each operation is one the type takes.
    pub(super) fn number_binary(
        &mut self,
        operator: BinaryOperator,
        left: Expression,
        right: Expression,
        operator_place: Place,
        place: Place,
    ) -> Expression {
        let quoted = format!("`{}`", operator.text());
        let (Some(left_number), Some(right_number)) = (self.number_type(left.type_id), self.number_type(right.type_id))
        else {
            let (left_type, right_type) = (self.describe(left.type_id), self.describe(right.type_id));
            self.refuse(operator_place, format!("{quoted} has {left_type} on its left, but {right_type} on its right"));
            return Self::error(place);
        };
        let target = if left_number == right_number || widens(right_number, left_number) {
            left_number
        } else if widens(left_number, right_number) {
            right_number
        } else {
            let (left_type, right_type) = (self.describe(type_of(left_number)), self.describe(type_of(right_number)));
            // trace: D116, Unio D162
            self.refuse_why(
                operator_place,
                format!("{quoted} has {left_type} on its left, but {right_type} on its right"),
                "a number becomes another kind by itself only where it always fits, as a whole number becomes an exact one; `as` turns it the other ways, and one written with a point mixes with no exact number.",
            );
            return Self::error(place);
        };
        let left = if left_number == target { left } else { Self::widen(left, left_number, target) };
        let right = if right_number == target { right } else { Self::widen(right, right_number, target) };
        let type_id = if operator.is_comparison() { BOOL } else { type_of(target) };
        Expression {
            kind: ExpressionKind::Binary { operator, left: Box::new(left), right: Box::new(right) },
            type_id,
            place,
        }
    }

    /// trace: D127. `**` on a `HugeInt`, `Decimal` or `HugeDecimal`: a whole power.
    pub(super) fn number_power(
        &mut self,
        left: Expression,
        right: &syntax::Expression<'a>,
        operator_place: Place,
        place: Place,
    ) -> Expression {
        let right = self.expression(right, Some(INT));
        if !self.program.types.unify(right.type_id, INT) {
            let found = self.describe(right.type_id);
            self.refuse_why(
                operator_place,
                format!("`**` on an exact number takes a whole power, but this is {found}"),
                "an exact number is raised to a whole number, as `price ** 2`.",
            );
            return Self::error(place);
        }
        if let ExpressionKind::Int(power) = right.kind
            && power < 0
            && self.big_number(left.type_id) == Some(NumberType::Huge)
        {
            // trace: D108, D127. A negative power of an integer isn't an integer.
            self.refuse_why(
                right.place,
                "a whole number to a negative power isn't a whole number",
                "a negative power is one over the number, as `2 ** -3` is `1 / 8`.",
            );
            return Self::error(place);
        }
        let type_id = left.type_id;
        Expression {
            kind: ExpressionKind::Binary {
                operator: BinaryOperator::Power,
                left: Box::new(left),
                right: Box::new(right),
            },
            type_id,
            place,
        }
    }

    /// A whole number and one with a point on the two sides of an operator (D16, Unio D162).
    pub(super) fn refuse_mixed(&mut self, operator_place: Place, quoted: &str) {
        self.refuse_why(
            operator_place,
            format!("{quoted} has a whole number on one side and a number written with a point on the other"),
            MIXED,
        );
    }

    /// trace: Unio D22. A value turned into the type it already is.
    pub(super) fn refuse_already(&mut self, place: Place, type_id: TypeId) {
        let found = self.found(place, type_id);
        self.refuse_why(
            place,
            format!("{found} already, so `as` does nothing"),
            "it gives back the same value, so the `as` can go.",
        );
    }

    /// trace: D247, D248, D250. `` value as `0` ``: the value turned into another type, with the way after the dot, as
    /// `as.floor`, where the type can't hold all of it.
    pub(super) fn convert(
        &mut self,
        value: &syntax::Expression<'a>,
        way: Option<&syntax::Word<'a>>,
        target: &syntax::TypeExpression<'a>,
        place: Place,
    ) -> Expression {
        let to = self.written_type(target);
        let checked = self.expression(value, None);
        // What's refused still gives the type written, so nothing else is refused for it.
        let refused = Expression { kind: ExpressionKind::Error, type_id: to, place };
        if to == ERROR || matches!(checked.kind, ExpressionKind::Error) {
            return refused;
        }
        if self.program.types.limits(to).is_some() || self.program.types.measured(to).is_some() {
            self.not_designed(target.place, "`as` into a type with a unit or a limit");
            return refused;
        }
        self.converted_to(checked, way.map(|way| (way.text, way.place)), to, place).unwrap_or(refused)
    }

    /// A checked value turned into the type `to`, or nothing where that's refused.
    #[allow(clippy::too_many_lines)] // one case per pair of types, each with its own refusal
    pub(super) fn converted_to(
        &mut self,
        value: Expression,
        way: Option<(&str, Place)>,
        to: TypeId,
        place: Place,
    ) -> Option<Expression> {
        // trace: D166. Converting is something not every type can do.
        if self.program.types.has_parameter(value.type_id) {
            self.refuse_on_parameter(value.type_id, value.place, "`as`");
            return None;
        }
        let rounding = way.and_then(|(way, _)| match way {
            "floor" => Some(Rounding::Floor),
            "ceil" => Some(Rounding::Ceil),
            "trunc" => Some(Rounding::Trunc),
            "nearest" => Some(Rounding::Nearest),
            "nearest.even" => Some(Rounding::NearestEven),
            _ => None,
        });
        // A value whose type a later line settles is read as text here, the one thing every type converts from; a way
        // to round says it's a number with a point.
        if self.program.types.is_open(value.type_id) && to != TEXT {
            let source = match (way, to) {
                (Some(_), _) => FLOAT,
                (None, FLOAT) => INT,
                (None, _) => TEXT,
            };
            self.program.types.unify(value.type_id, source);
        }
        let from = self.number_type(value.type_id);
        let target = self.number_type(to);
        let plain = |conversion: Conversion, value: Expression| Expression {
            kind: ExpressionKind::Convert { conversion, value: Box::new(value) },
            type_id: to,
            place,
        };
        if let Some((written, way_place)) = way {
            let allowed = matches!(
                (from, target, written),
                (
                    Some(NumberType::Float | NumberType::Decimal | NumberType::HugeDecimal),
                    Some(NumberType::Int),
                    "floor" | "ceil" | "trunc" | "nearest" | "nearest.even"
                ) | (Some(NumberType::Float), Some(NumberType::Decimal), "shown" | "nearest")
            );
            if !allowed {
                let (found, wanted) = (self.found(value.place, value.type_id), self.describe(to));
                self.refuse_why(
                    way_place,
                    format!("`as.{written}` doesn't fit here: {found}, turned into {wanted}"),
                    "`as.floor`, `as.ceil`, `as.trunc`, `as.nearest` and `as.nearest.even` turn a number with a fraction into a whole one, and `as.shown` and `as.nearest` one written with a point into an exact one; anything else is a plain `as`.",
                );
                return None;
            }
        }
        if self.program.types.resolve(value.type_id) == self.program.types.resolve(to) {
            self.refuse_already(value.place, to);
            return None;
        }
        // trace: D100, D101. Any value can be turned into text, shown as it's written.
        if to == TEXT {
            self.require(value.type_id, Requirement::Textable, value.place, "`as` turns a value into text");
            return Some(plain(Conversion::ToText, value));
        }
        match (from, target) {
            (Some(NumberType::Text), Some(NumberType::Int)) => Some(plain(Conversion::TextToInt, value)),
            (Some(NumberType::Text), None) if to == BOOL => Some(plain(Conversion::TextToBool, value)),
            (Some(NumberType::Int), Some(NumberType::Float)) => Some(plain(Conversion::IntToFloat, value)),
            (Some(NumberType::Float), Some(NumberType::Int)) => {
                let Some(rounding) = rounding else {
                    // trace: D248, Unio D178
                    let found = self.found(value.place, value.type_id);
                    self.refuse_why(
                        place,
                        format!("{found}, and nothing says how it becomes a whole one"),
                        ROUNDING_WAYS,
                    );
                    return None;
                };
                Some(plain(Conversion::FloatToInt(rounding), value))
            }
            (Some(from @ (NumberType::Decimal | NumberType::HugeDecimal)), Some(NumberType::Int)) => {
                let Some(rounding) = rounding else {
                    // trace: D126, D248
                    let found = self.found(value.place, value.type_id);
                    self.refuse_why(
                        place,
                        format!("{found}, and nothing says how it becomes a whole one"),
                        ROUNDING_WAYS,
                    );
                    return None;
                };
                Some(self.number_conversion(value, from, NumberType::Int, NumberHow::Round(rounding), place))
            }
            (Some(NumberType::Float), Some(NumberType::Decimal)) => {
                // trace: D126, D250. Which exact number it becomes is said.
                let how = match way {
                    Some(("shown", _)) => NumberHow::Shown,
                    Some(_) => NumberHow::Nearest,
                    None => {
                        let found = self.found(value.place, value.type_id);
                        self.refuse_why(
                            place,
                            format!("{found}, and nothing says which exact number it becomes"),
                            "`as.shown` takes the number it shows, so `~0.1` gives exactly `0.1`, and `as.nearest` the exact number nearest to what it holds, as in\nprice = speed as.shown `exactly 0.0`",
                        );
                        return None;
                    }
                };
                Some(self.number_conversion(value, NumberType::Float, NumberType::Decimal, how, place))
            }
            (Some(from), Some(target @ (NumberType::Int | NumberType::Decimal)))
            | (
                Some(from @ (NumberType::Huge | NumberType::Decimal | NumberType::HugeDecimal)),
                Some(target @ NumberType::Float),
            ) => Some(self.number_conversion(value, from, target, NumberHow::Exact, place)),
            _ => {
                // trace: D101
                let (found, wanted) = (self.found(value.place, value.type_id), self.describe(to));
                let why = if self.program.types.measured(value.type_id).is_some() {
                    "a value with a unit gives its plain number when it's measured in one, as `(moved to px)`, and that can be turned into another type."
                } else if to == BOOL {
                    "only text reading `\"true\"` or `\"false\"` turns into true or false; a number is compared, as `n not_eq 0`."
                } else {
                    "`as` turns any value into text, text into a number or into true or false, and one kind of number into another; other values are built as they're written."
                };
                self.refuse_why(value.place, format!("{found}, and there's no turning that into {wanted}"), why);
                None
            }
        }
    }

    /// trace: D247, D248, D250. A conversion as `be.` wrote it until D247, refused with its `as` form as the fix. The value
    /// is still converted, so nothing else is refused for it.
    pub(super) fn refuse_be(
        &mut self,
        path: &[&str],
        arguments: &[syntax::Entry<'a>],
        wanted: Option<TypeId>,
        place: Place,
    ) -> Expression {
        let target = match path.get(1).copied() {
            Some("Int") => Some((INT, "`0`")),
            Some("Float") => Some((FLOAT, "`0.0`")),
            Some("Text") => Some((TEXT, "`\"\"`")),
            Some("Bool") => Some((BOOL, "`false`")),
            Some("Decimal") => Some((DECIMAL, "`exactly 0.0`")),
            Some(name @ ("HugeInt" | "HugeDecimal")) => {
                // trace: D243, D245
                self.not_designed(place, format!("how a `{name}` is written as a type"));
                None
            }
            _ => {
                self.refuse_why(
                    place,
                    "a value is turned into another type with `as`",
                    "`be` was the word for it, and is gone.",
                );
                None
            }
        };
        let value = match arguments {
            [entry] if entry.label.is_none() => self.expression(&entry.value, None),
            _ => {
                for entry in arguments {
                    self.expression(&entry.value, None);
                }
                return Self::error(place);
            }
        };
        let Some((to, written)) = target else {
            return Expression { type_id: wanted.unwrap_or(ERROR), ..Self::error(place) };
        };
        let way = path.get(2..).unwrap_or(&[]).join(".");
        let mut message = Message::refused(place, "a value is turned into another type with `as`")
            .with_why("`a as b` gives `a` in the form `b`, with the way after a dot where there's more than one, as in\nguess = answer as `0` ?? 0\nwhole = speed as.floor `0`");
        let dotted = if way.is_empty() { "as".to_owned() } else { format!("as.{way}") };
        let fixed = arguments.first().and_then(|entry| {
            let held = self.written_at(entry.value.place)?;
            let alone = matches!(
                entry.value.kind,
                syntax::ExpressionKind::Binary { .. }
                    | syntax::ExpressionKind::MeasureTo { .. }
                    | syntax::ExpressionKind::Slide { .. }
                    | syntax::ExpressionKind::As { .. }
            );
            let held = if alone { format!("({held})") } else { held };
            self.line_with_piped(place, &format!("{held} {dotted} {written}"))
        });
        if let Some(fixed) = fixed.filter(|_| self.slide_depth == 0) {
            message = message.with_fix(fixed);
        }
        self.messages.push(message);
        if matches!(value.kind, ExpressionKind::Error) {
            return Expression { type_id: to, ..Self::error(place) };
        }
        let before = self.messages.len();
        let way = (!way.is_empty()).then_some((way.as_str(), place));
        let converted = self.converted_to(value, way, to, place);
        self.messages.truncate(before);
        converted.unwrap_or(Expression { type_id: to, ..Self::error(place) })
    }

    fn number_conversion(
        &mut self,
        value: Expression,
        from: NumberType,
        to: NumberType,
        how: NumberHow,
        place: Place,
    ) -> Expression {
        let conversion = NumberConversion { from, to, how };
        if let Some(failure) = conversion.failure() {
            self.failure(failure);
        }
        Expression {
            kind: ExpressionKind::Convert { conversion: Conversion::Number(conversion), value: Box::new(value) },
            type_id: type_of(to),
            place,
        }
    }

    /// trace: D127. Whether `sqrt` and `lerp` take a value of this number type.
    pub(super) fn takes_decimal(&mut self, type_id: TypeId, lerp: bool) -> bool {
        match self.big_number(type_id) {
            Some(NumberType::Decimal) => true,
            Some(NumberType::HugeDecimal) => !lerp,
            _ => false,
        }
    }
}
