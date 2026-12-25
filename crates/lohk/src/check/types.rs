//! Lohk's types (D16), and working them out (D5, D6).
//!
//! Every type has a [`TypeId`]. A type that isn't worked out yet is a variable, bound later by [`TypeTable::unify`];
//! once a script is checked, no variable is left and every type is fully static.

use std::collections::HashMap;

use crate::message::Place;

/// A type's number in its [`TypeTable`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TypeId(pub u32);

/// What a refused expression gets, so that nothing more is refused for using it (Unio D55).
pub const ERROR: TypeId = TypeId(0);
/// What a procedure that gives no result gives (D6).
pub const NOTHING: TypeId = TypeId(1);
pub const INT: TypeId = TypeId(2);
pub const BIN_RAT: TypeId = TypeId(3);
pub const BOOL: TypeId = TypeId(4);
pub const TEXT: TypeId = TypeId(5);
/// An exact number (D116, D254).
pub const DECIMAL: TypeId = TypeId(6);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    /// A type still being worked out.
    Variable(u32),
    Error,
    Nothing,
    Int,
    BinRat,
    Bool,
    Text,
    /// An exact number (D116, D254).
    Decimal,
    /// `List<T>`, with the most it may hold when it has `len.max` (Unio D167).
    List {
        item: TypeId,
        max: Option<i64>,
    },
    /// `Array<T>[len: n]` (Unio D167).
    Array {
        item: TypeId,
        length: i64,
    },
    /// `Dict<key: K, value: V>` (D32).
    Dict {
        key: TypeId,
        value: TypeId,
    },
    /// A record, by its number among the script's records (D27).
    Record(u32),
    /// A `one_of`, by its number among the script's (D35).
    OneOf(u32),
    /// `Maybe<T>` (D38).
    Maybe(TypeId),
    /// An `Int` or a `BinRat` with a unit, as `BinRat[unit: px per secs]` (D111, D112, D120, D121). Its value is a bare
    /// number in that unit.
    Measured {
        base: TypeId,
        unit: Unit,
    },
    /// A generic procedure's type parameter, as `?Item`, by its number among the script's (D161). It's the same only
    /// as itself while its procedure is checked; each call works out what it stands for.
    Parameter(u32),
    /// An `Int` or a `BinRat` with limits, as `Int[min: 0]` (D107). It's its plain type plus a check wherever a
    /// value lands (D128), so resolving it gives the plain type, and only [`TypeTable::limits`] sees the limits.
    Ranged {
        base: TypeId,
        limits: Limits,
    },
}

/// The built-in requirement `Number` (D166), beside the script's own, which are numbered from 0 (D168).
pub const NUMBER: u32 = u32::MAX;

/// trace: D218, D219. What `<?U: any.unit>` takes: any unit. A unit group's name takes only its units, as
/// [`unit_group_requirement`] numbers them, below this.
pub const ANY_UNIT: u32 = u32::MAX - 1;

/// trace: D219. The requirement `<?U: time>` writes: only the units of that group.
#[must_use]
pub fn unit_group_requirement(group: u16) -> u32 {
    ANY_UNIT - 1 - u32::from(group)
}

/// trace: D218, D219. What a unit parameter's requirement allows: `Some(None)` for `any.unit`, `Some(Some(group))`
/// for a group's units, and `None` for a requirement that isn't about units.
#[must_use]
pub fn unit_limit(requirement: u32) -> Option<Option<u16>> {
    if requirement == ANY_UNIT {
        return Some(None);
    }
    let group = (ANY_UNIT - 1).checked_sub(requirement)?;
    u16::try_from(group).ok().map(Some)
}

/// trace: D218. The group number a [`UnitRef`] has when it's a unit parameter, `?U`, its member the parameter's number.
pub const UNIT_PARAMETER: u16 = u16::MAX;

/// The group number a [`UnitRef`] has when it's a unit a call works out, its member the unit variable's number.
pub const UNIT_VARIABLE: u16 = u16::MAX - 1;

/// One unit: a member of a unit group, by their numbers in [`TypeTable::unit_groups`] (D111, D113, D123), or a unit
/// parameter or a unit a call works out (D218).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UnitRef {
    pub group: u16,
    pub member: u16,
}

/// How many units one number's unit is made of at most: far past any a script needs, so a number's type stays small.
pub const MOST_UNITS: usize = 8;

/// A number's unit: the units over the line and the ones under it, each as often as it's there, as `px per secs per secs` has
/// one over and two under, and whether it's a point, counted from a fixed place, rather than an amount (D112, D121, D267,
/// D275). They're kept in one order, so a unit is the same however it was reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Unit {
    parts: [UnitRef; MOST_UNITS],
    over: u8,
    under: u8,
    pub point: bool,
}

impl Unit {
    const NOTHING: UnitRef = UnitRef { group: 0, member: 0 };

    /// One unit by itself.
    #[must_use]
    pub fn one(unit: UnitRef) -> Unit {
        let mut parts = [Unit::NOTHING; MOST_UNITS];
        parts[0] = unit;
        Unit { parts, over: 1, under: 0, point: false }
    }

    /// The units over the line and under it, as they are; nothing when there are more than one unit can be made of.
    #[must_use]
    pub fn of(over: &[UnitRef], under: &[UnitRef]) -> Option<Unit> {
        let mut parts = [Unit::NOTHING; MOST_UNITS];
        let count = over.len() + under.len();
        for (slot, unit) in parts.get_mut(..count)?.iter_mut().zip(over.iter().chain(under)) {
            *slot = *unit;
        }
        let order = |unit: &UnitRef| (unit.group, unit.member);
        let (first, rest) = parts.split_at_mut(over.len());
        first.sort_unstable_by_key(order);
        rest.get_mut(..under.len())?.sort_unstable_by_key(order);
        Some(Unit { parts, over: u8::try_from(over.len()).ok()?, under: u8::try_from(under.len()).ok()?, point: false })
    }

    /// trace: D246, D267. The units over the line and under it, with each that's on both sides gone from both.
    #[must_use]
    #[cold]
    pub fn cancelled(over: &[UnitRef], under: &[UnitRef]) -> Option<Unit> {
        let mut left = Vec::with_capacity(over.len());
        let mut under = under.to_vec();
        for unit in over {
            match under.iter().position(|other| other == unit) {
                Some(same) => {
                    under.swap_remove(same);
                }
                None => left.push(*unit),
            }
        }
        Unit::of(&left, &under)
    }

    /// The units over the line.
    #[must_use]
    pub fn over(&self) -> &[UnitRef] {
        self.parts.get(..usize::from(self.over)).unwrap_or(&[])
    }

    /// The units under the line, each after a `per`.
    #[must_use]
    pub fn under(&self) -> &[UnitRef] {
        self.parts.get(usize::from(self.over)..usize::from(self.over + self.under)).unwrap_or(&[])
    }

    /// Every unit it's made of.
    pub fn parts(&self) -> impl Iterator<Item = UnitRef> + '_ {
        self.over().iter().chain(self.under()).copied()
    }

    /// The one unit it is, when it's not made of more.
    #[must_use]
    pub fn single(&self) -> Option<UnitRef> {
        match (self.over(), self.under()) {
            ([only], []) => Some(*only),
            _ => None,
        }
    }

    /// Whether everything in it cancelled out, so a number in it is a plain one (D246).
    #[must_use]
    pub fn is_plain(&self) -> bool {
        self.over == 0 && self.under == 0
    }

    /// The same unit as a point, or as an amount.
    #[must_use]
    pub fn with_point(self, point: bool) -> Unit {
        Unit { point, ..self }
    }

    /// The unit with each unit it's made of changed, and any that are then on both sides gone.
    #[must_use]
    fn mapped(self, change: impl Fn(UnitRef) -> UnitRef) -> Unit {
        let changed = |units: &[UnitRef]| units.iter().map(|&unit| change(unit)).collect::<Vec<_>>();
        Unit::cancelled(&changed(self.over()), &changed(self.under())).unwrap_or(self).with_point(self.point)
    }
}

/// A unit group: what its units measure (D113, D123).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitGroupType {
    pub name: String,
    pub members: Vec<UnitMemberType>,
}

/// A unit in its group, with its size in the group's base unit, when it has a fixed one (D113, D120, D123).
/// `frames` and `tiles` have none: they convert only through a rate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitMemberType {
    pub name: String,
    pub size: Option<Size>,
}

/// A unit's size, or the factor between two units: `numerator / denominator × π^pi`, exactly. It's `inexact` when
/// it comes from a size written with `~` (D123) or has π in it, and then a value converted by it is a `BinRat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Size {
    pub numerator: u128,
    pub denominator: u128,
    pub pi: i8,
    pub inexact: bool,
}

impl Size {
    pub const ONE: Size = Size { numerator: 1, denominator: 1, pi: 0, inexact: false };

    #[must_use]
    pub fn whole(numerator: u128) -> Size {
        Size { numerator, ..Size::ONE }
    }

    /// This size times another, when it fits.
    #[must_use]
    pub fn times(self, other: Size) -> Option<Size> {
        Some(Size::reduced(
            self.numerator.checked_mul(other.numerator)?,
            self.denominator.checked_mul(other.denominator)?,
            self.pi.checked_add(other.pi)?,
            self.inexact || other.inexact,
        ))
    }

    /// This size divided by another, when it fits: the number of `other` in one `self`.
    #[must_use]
    pub fn over(self, other: Size) -> Option<Size> {
        Some(Size::reduced(
            self.numerator.checked_mul(other.denominator)?,
            self.denominator.checked_mul(other.numerator)?,
            self.pi.checked_sub(other.pi)?,
            self.inexact || other.inexact,
        ))
    }

    fn reduced(numerator: u128, denominator: u128, pi: i8, inexact: bool) -> Size {
        let (mut a, mut b) = (numerator, denominator);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let divisor = a.max(1);
        Size { numerator: numerator / divisor, denominator: denominator / divisor, pi, inexact: inexact || pi != 0 }
    }

    /// An amount as written in a unit's size: an integer or one with a point, `_` between digits, and `exactly`
    /// before it for an exact one or `~` for an inexact one (D123, D274).
    #[must_use]
    #[cold]
    pub fn written(amount: &str) -> Option<Size> {
        let amount = amount.strip_prefix("exactly ").unwrap_or(amount);
        let (inexact, amount) = match amount.strip_prefix('~') {
            Some(rest) => (true, rest),
            None => (false, amount),
        };
        let amount = amount.replace('_', "");
        let (whole, fraction) = amount.split_once('.').unwrap_or((&amount, ""));
        if whole.is_empty() || !whole.bytes().chain(fraction.bytes()).all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let numerator = format!("{whole}{fraction}").parse::<u128>().ok()?;
        if numerator == 0 {
            return None;
        }
        let denominator = 10u128.checked_pow(u32::try_from(fraction.len()).ok()?)?;
        Some(Size::reduced(numerator, denominator, 0, inexact))
    }

    /// Whether this is an integer exactly, so an `Int` stays an `Int` when converted by it.
    #[must_use]
    pub fn is_int(self) -> bool {
        self.denominator == 1 && self.pi == 0 && !self.inexact
    }

    /// Whether this ends when written in tens, so an exact number, which counts in them, takes it with nothing lost
    /// (D124, D244).
    #[must_use]
    #[cold]
    pub fn ends_in_tens(self) -> bool {
        let mut under = self.denominator.max(1);
        for factor in [2, 5] {
            while under.is_multiple_of(factor) {
                under /= factor;
            }
        }
        under == 1 && self.pi == 0 && !self.inexact
    }

    /// Roughly how big it is, only for choosing the finer of two units.
    #[must_use]
    pub fn rough(self) -> f64 {
        #[allow(clippy::cast_precision_loss, reason = "only compared, never shown or kept")]
        let fraction = self.numerator as f64 / self.denominator as f64;
        fraction * std::f64::consts::PI.powi(i32::from(self.pi))
    }
}

/// Lohk's own prefixes (D274): each one's name and how many of a unit it makes, as a script would write it.
pub const LOHK_PREFIXES: [(&str, &str); 9] = [
    ("micro", "exactly 0.000001"),
    ("milli", "exactly 0.001"),
    ("centi", "exactly 0.01"),
    ("kilo", "1_000"),
    ("mega", "1_000_000"),
    ("giga", "1_000_000_000"),
    ("kibi", "1_024"),
    ("mebi", "1_048_576"),
    ("gibi", "1_073_741_824"),
];

/// Lohk's own unit groups (D113): `time`, `angle` and `distance`, each unit's size in the group's first. A radian
/// is 180/π degrees.
#[must_use]
pub fn lohk_unit_groups() -> Vec<UnitGroupType> {
    let member = |name: &str, size: Option<u128>| UnitMemberType { name: name.to_owned(), size: size.map(Size::whole) };
    let radian = Size { numerator: 180, denominator: 1, pi: -1, inexact: true };
    vec![
        UnitGroupType {
            name: "time".to_owned(),
            members: vec![
                member("ms", Some(1)),
                member("secs", Some(1000)),
                member("mins", Some(60_000)),
                member("frames", None),
            ],
        },
        UnitGroupType {
            name: "angle".to_owned(),
            members: vec![
                member("degs", Some(1)),
                member("turns", Some(360)),
                UnitMemberType { name: "rads".to_owned(), size: Some(radian) },
            ],
        },
        UnitGroupType { name: "distance".to_owned(), members: vec![member("px", Some(1)), member("tiles", None)] },
    ]
}

/// A ranged number's limits (D107): each edge, when it has one, as its value's bits, and whether it pulls a value
/// back (`.clamp`) instead of stopping the script.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Limits {
    pub min: Option<Edge>,
    pub max: Option<Edge>,
    /// Which kind of number they're for.
    pub kind: LimitKind,
}

/// The kinds of number limits are for, each with its own way to keep an edge (D107, D256).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LimitKind {
    Whole,
    /// Each edge is a `BinRat`'s bits.
    BinRat,
    /// Each edge's `bits` is its place among the table's exact edges.
    Exact,
}

impl Limits {
    /// trace: D115, D243. Whether an edge is past 64 bits.
    #[must_use]
    pub fn has_big_edge(&self) -> bool {
        [self.min, self.max].iter().flatten().any(|edge| edge.big)
    }
}

/// One edge of a ranged number (D107).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Edge {
    pub bits: u64,
    pub clamp: bool,
    /// An `Int`'s edge past 64 bits (D115, D243): `bits` is then its place among the table's big edges.
    pub big: bool,
}

/// A record's declaration (D27).
#[derive(Clone, Debug)]
pub struct RecordType {
    pub name: String,
    pub fields: Vec<(String, TypeId)>,
    /// trace: D222. A generic record: the one declared, with its own type parameters, or one filled in from it.
    pub generic: Option<Generic>,
}

/// trace: D222. A generic record's or `one_of`'s link to the one declared, by its number, and the types it's filled
/// in with, which for the one declared are its own type parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generic {
    pub template: u32,
    pub args: Vec<TypeId>,
}

/// One case of a `one_of` (D35).
#[derive(Clone, Debug)]
pub struct CaseType {
    pub name: String,
    pub fields: Vec<(String, TypeId)>,
}

/// A `one_of`'s declaration (D35, D36).
#[derive(Clone, Debug)]
pub struct OneOfType {
    pub name: String,
    pub cases: Vec<CaseType>,
    /// trace: D222. A generic `one_of`: the one declared, or one filled in from it.
    pub generic: Option<Generic>,
}

#[derive(Clone, Debug)]
pub struct TypeTable {
    types: Vec<Type>,
    interned: HashMap<Type, TypeId>,
    /// What each variable is bound to, once it is.
    bindings: Vec<Option<TypeId>>,
    pub records: Vec<RecordType>,
    pub one_ofs: Vec<OneOfType>,
    /// Lohk's unit groups, then the host's and the script's own (D113, D123), shared until one is added.
    pub unit_groups: std::sync::Arc<Vec<UnitGroupType>>,
    /// The `Int` edges past 64 bits, each once, so equal limits make the same type (D115).
    big_edges: Vec<crate::big::Big>,
    /// The exact numbers' edges, each once as it's written (D256).
    exact_edges: Vec<crate::decimal::Exact>,
    /// Each generic procedure's type parameters, as written, `?` and all, each a [`Type::Parameter`] (D161).
    pub parameters: Vec<String>,
    /// What each type parameter requires: [`NUMBER`], or one of the script's requirements by its number (D166).
    pub required: Vec<Option<u32>>,
    /// The script's requirements' names, by their numbers (D168).
    pub requirement_names: Vec<String>,
    /// Which of the script's types meets which requirement (D167).
    pub meets: Vec<(TypeId, u32)>,
    /// trace: D218. What each unit a call works out is bound to, once it is.
    unit_bindings: Vec<Option<UnitRef>>,
    /// trace: D222. Each generic record and `one_of` filled in, by whether it's a `one_of`, the one declared and the
    /// types filled in, so the same types make the same type.
    filled_in: HashMap<(bool, u32, Vec<TypeId>), u32>,
    /// trace: D239. The types a name made from an empty `{}`, `{:}` or `Maybe.none` waits for, by their variables'
    /// numbers, each with the line that settled it, once one has.
    waiting: Vec<(u32, Option<Place>)>,
    /// The line being checked, which settles what it works out.
    pub line: Place,
}

impl Default for TypeTable {
    /// An empty table, sharing one empty list of unit groups, so making one makes nothing (D140).
    fn default() -> Self {
        static NO_UNIT_GROUPS: std::sync::OnceLock<std::sync::Arc<Vec<UnitGroupType>>> = std::sync::OnceLock::new();
        TypeTable {
            types: Vec::new(),
            interned: HashMap::new(),
            bindings: Vec::new(),
            records: Vec::new(),
            one_ofs: Vec::new(),
            unit_groups: NO_UNIT_GROUPS.get_or_init(std::sync::Arc::default).clone(),
            big_edges: Vec::new(),
            exact_edges: Vec::new(),
            parameters: Vec::new(),
            required: Vec::new(),
            requirement_names: Vec::new(),
            meets: Vec::new(),
            unit_bindings: Vec::new(),
            filled_in: HashMap::new(),
            waiting: Vec::new(),
            line: Place::default(),
        }
    }
}

impl TypeTable {
    /// An `Int`'s edge with this value (D107, D115, D243): its bits when it fits in 64, and otherwise
    /// its place among the big edges.
    #[cold]
    pub fn whole_edge(&mut self, value: &crate::big::Big, clamp: bool) -> Edge {
        if let Some(small) = value.to_i64() {
            return Edge { bits: small.cast_unsigned(), clamp, big: false };
        }
        let known = self.big_edges.iter().position(|known| known.compare(value) == std::cmp::Ordering::Equal);
        let place = known.unwrap_or_else(|| {
            self.big_edges.push(value.clone());
            self.big_edges.len() - 1
        });
        Edge { bits: u64::try_from(place).unwrap_or(u64::MAX), clamp, big: true }
    }

    /// trace: D256. An exact number's edge, as it's written.
    #[cold]
    pub fn exact_edge(&mut self, value: crate::decimal::Exact, clamp: bool) -> Edge {
        let known = self.exact_edges.iter().position(|known| *known == value);
        let place = known.unwrap_or_else(|| {
            self.exact_edges.push(value);
            self.exact_edges.len() - 1
        });
        Edge { bits: u64::try_from(place).unwrap_or(u64::MAX), clamp, big: false }
    }

    /// An exact number's edge's value (D256).
    #[must_use]
    pub fn exact_edge_value(&self, edge: Edge) -> crate::decimal::Exact {
        usize::try_from(edge.bits).ok().and_then(|place| self.exact_edges.get(place)).cloned().unwrap_or_default()
    }

    /// An `Int` edge's value (D115).
    #[must_use]
    pub fn edge_value(&self, edge: Edge) -> crate::big::Big {
        if edge.big {
            usize::try_from(edge.bits)
                .ok()
                .and_then(|place| self.big_edges.get(place))
                .cloned()
                .unwrap_or_else(|| crate::big::Big::from_i64(0))
        } else {
            crate::big::Big::from_i64(edge.bits.cast_signed())
        }
    }

    #[must_use]
    pub fn new() -> Self {
        // Built once, then copied for each script: Lohk's own types and unit groups are the same every time.
        static BASE: std::sync::OnceLock<TypeTable> = std::sync::OnceLock::new();
        BASE.get_or_init(TypeTable::base).clone()
    }

    /// Lohk's own table, as `TypeTable::new` makes it, shared: what a compiled script that adds no types holds.
    #[must_use]
    pub fn shared_own() -> std::sync::Arc<TypeTable> {
        static OWN: std::sync::OnceLock<std::sync::Arc<TypeTable>> = std::sync::OnceLock::new();
        OWN.get_or_init(|| std::sync::Arc::new(TypeTable::new())).clone()
    }

    /// Whether this is the very table [`TypeTable::shared_own`] gives.
    #[must_use]
    pub fn is_shared_own(table: &std::sync::Arc<TypeTable>) -> bool {
        std::sync::Arc::ptr_eq(table, &Self::shared_own())
    }

    /// Whether the table holds Lohk's own types and unit groups and nothing else, as `TypeTable::new` makes it.
    fn only_lohk_own(&self) -> bool {
        self.types.len() == FIXED_TYPES
            && self.bindings.is_empty()
            && self.records.is_empty()
            && self.one_ofs.is_empty()
            && self.big_edges.is_empty()
            && self.exact_edges.is_empty()
            && self.parameters.is_empty()
            && self.requirement_names.is_empty()
            && self.meets.is_empty()
            && {
                let own = Self::lohk_groups();
                std::sync::Arc::ptr_eq(&self.unit_groups, &own) || *self.unit_groups == *own
            }
    }

    /// Lohk's own unit groups, shared, which every table starts with (D113).
    fn lohk_groups() -> std::sync::Arc<Vec<UnitGroupType>> {
        static BASE: std::sync::OnceLock<TypeTable> = std::sync::OnceLock::new();
        BASE.get_or_init(TypeTable::base).unit_groups.clone()
    }

    fn base() -> Self {
        let mut table = TypeTable::default();
        // In the order of their fixed numbers, `ERROR` first; they're found by those, never through the table.
        table.types.extend([
            Type::Error,
            Type::Nothing,
            Type::Int,
            Type::BinRat,
            Type::Bool,
            Type::Text,
            Type::Decimal,
        ]);
        table.unit_groups = std::sync::Arc::new(lohk_unit_groups());
        table
    }

    /// The unit groups, to add one to.
    #[cold]
    pub fn unit_groups_mut(&mut self) -> &mut Vec<UnitGroupType> {
        std::sync::Arc::make_mut(&mut self.unit_groups)
    }

    pub fn intern(&mut self, kind: Type) -> TypeId {
        // Lohk's own plain types have fixed numbers, so they're found without looking in the table (D140).
        let fixed = match kind {
            Type::Error => Some(ERROR),
            Type::Nothing => Some(NOTHING),
            Type::Int => Some(INT),
            Type::BinRat => Some(BIN_RAT),
            Type::Bool => Some(BOOL),
            Type::Text => Some(TEXT),
            Type::Decimal => Some(DECIMAL),
            _ => None,
        };
        if let Some(id) = fixed {
            return id;
        }
        if let Some(&id) = self.interned.get(&kind) {
            return id;
        }
        let id = TypeId(u32::try_from(self.types.len()).unwrap_or(u32::MAX));
        self.types.push(kind.clone());
        self.interned.insert(kind, id);
        id
    }

    /// trace: D161. A new type parameter, as `?Item`, of one generic procedure.
    #[cold]
    pub fn new_parameter(&mut self, name: &str, required: Option<u32>) -> TypeId {
        let number = u32::try_from(self.parameters.len()).unwrap_or(u32::MAX);
        self.parameters.push(name.to_owned());
        self.required.push(required);
        self.intern(Type::Parameter(number))
    }

    /// trace: D166, D168. What a type parameter requires, when the type is one that requires something.
    #[must_use]
    pub fn requirement_of(&self, id: TypeId) -> Option<u32> {
        match self.get(id) {
            Type::Parameter(parameter) => self.required.get(*parameter as usize).copied().flatten(),
            _ => None,
        }
    }

    /// trace: D166. Whether a type is a type parameter that requires a `Number`.
    #[must_use]
    pub fn is_number_parameter(&self, id: TypeId) -> bool {
        self.requirement_of(id) == Some(NUMBER)
    }

    /// trace: D166, D167. Whether a type meets a requirement: a number type meets `Number`, a script's type meets what
    /// its `meets { … }` line names, and a type parameter meets what it requires.
    #[must_use]
    #[cold]
    pub fn meets_requirement(&self, id: TypeId, requirement: u32) -> bool {
        if self.requirement_of(id) == Some(requirement) {
            return true;
        }
        // trace: D219. A unit fills in a unit parameter: any, or one of the group it's limited to.
        if let Some(limit) = unit_limit(requirement) {
            return match self.get(id) {
                Type::Measured { unit, .. } => {
                    let unit = self.resolved_unit(*unit);
                    // A generic procedure's own unit, passed on, is one of the group it's limited to.
                    // trace: D218. What fills one in is one unit.
                    let Some(unit) = unit.single() else { return false };
                    let group = if unit.group == UNIT_PARAMETER {
                        self.unit_parameter_limit(unit.member).flatten()
                    } else {
                        Some(unit.group)
                    };
                    limit.is_none_or(|wanted| group == Some(wanted))
                }
                _ => false,
            };
        }
        if requirement == NUMBER {
            return matches!(self.get(id), Type::Int | Type::BinRat | Type::Decimal);
        }
        let id = self.resolve(id);
        self.meets.iter().any(|&(meets, what)| self.resolve(meets) == id && what == requirement)
    }

    /// A requirement's name, `Number` included.
    #[must_use]
    #[cold]
    pub fn requirement_name(&self, requirement: u32) -> &str {
        if requirement == NUMBER {
            return "Number";
        }
        match unit_limit(requirement) {
            Some(None) => return "any.unit",
            Some(Some(group)) => {
                return self.unit_groups.get(usize::from(group)).map_or("?", |found| found.name.as_str());
            }
            None => {}
        }
        self.requirement_names.get(requirement as usize).map_or("?", String::as_str)
    }

    /// trace: D161. The type with each type parameter in `map` put in place of what it stands for, all the way down.
    #[cold]
    pub fn substitute(&mut self, id: TypeId, map: &[(u32, TypeId)]) -> TypeId {
        let id = self.resolve_variables(id);
        match self.raw(id).clone() {
            Type::Parameter(parameter) => map.iter().find(|(from, _)| *from == parameter).map_or(id, |(_, to)| *to),
            Type::List { item, max } => {
                let item = self.substitute(item, map);
                self.intern(Type::List { item, max })
            }
            Type::Array { item, length } => {
                let item = self.substitute(item, map);
                self.intern(Type::Array { item, length })
            }
            Type::Dict { key, value } => {
                let (key, value) = (self.substitute(key, map), self.substitute(value, map));
                self.intern(Type::Dict { key, value })
            }
            Type::Maybe(inner) => {
                let inner = self.substitute(inner, map);
                self.intern(Type::Maybe(inner))
            }
            // trace: D218. A unit parameter in a unit is put in place of what fills it in.
            Type::Measured { base, unit } => {
                let base = self.substitute(base, map);
                let unit = self.substitute_unit(unit, map);
                self.measured_type(base, unit)
            }
            // trace: D222. A generic record or `one_of` is filled in with what its types are filled in with.
            Type::Record(_) | Type::OneOf(_) => {
                match self.generic_of(id).map(|(one_of, found)| (one_of, found.clone())) {
                    Some((one_of, generic)) => {
                        let args = generic.args.iter().map(|&arg| self.substitute(arg, map)).collect::<Vec<_>>();
                        if args == generic.args { id } else { self.filled_in(one_of, generic.template, args) }
                    }
                    None => id,
                }
            }
            _ => id,
        }
    }

    /// trace: D218. A unit with each unit parameter in `map` put in place of the unit that fills it in.
    #[must_use]
    #[cold]
    pub fn substitute_unit(&self, unit: Unit, map: &[(u32, TypeId)]) -> Unit {
        let filled = |unit_ref: UnitRef| -> UnitRef {
            if unit_ref.group != UNIT_PARAMETER {
                return self.resolved_unit_ref(unit_ref);
            }
            map.iter()
                .find(|(from, _)| *from == u32::from(unit_ref.member))
                .and_then(|(_, to)| match self.get(*to) {
                    Type::Measured { unit, .. } => self.resolved_unit(*unit).single(),
                    _ => None,
                })
                .unwrap_or(unit_ref)
        };
        unit.mapped(filled)
    }

    /// The type of a number with a unit: a plain number when everything in the unit cancelled out (D246).
    pub fn measured_type(&mut self, base: TypeId, unit: Unit) -> TypeId {
        if unit.is_plain() { base } else { self.intern(Type::Measured { base, unit }) }
    }

    /// trace: D219. What a unit parameter, by its number, is limited to: `Some(None)` for any unit, `Some(Some(group))`
    /// for one group's.
    #[must_use]
    pub fn unit_parameter_limit(&self, number: u16) -> Option<Option<u16>> {
        self.required.get(usize::from(number)).copied().flatten().and_then(unit_limit)
    }

    /// trace: D222. A record's or `one_of`'s generic link, when it has one.
    #[must_use]
    pub fn generic_of(&self, id: TypeId) -> Option<(bool, &Generic)> {
        match self.get(id) {
            Type::Record(index) => self.records.get(*index as usize)?.generic.as_ref().map(|found| (false, found)),
            Type::OneOf(index) => self.one_ofs.get(*index as usize)?.generic.as_ref().map(|found| (true, found)),
            _ => None,
        }
    }

    /// trace: D222. The record or `one_of` declared that a filled-in one comes from, as a type, or the type itself.
    #[must_use]
    #[cold]
    pub fn template_of(&self, id: TypeId) -> TypeId {
        let Some((one_of, generic)) = self.generic_of(id) else { return self.resolve(id) };
        let declared = if one_of { Type::OneOf(generic.template) } else { Type::Record(generic.template) };
        self.interned.get(&declared).copied().unwrap_or_else(|| self.resolve(id))
    }

    /// trace: D222. A generic record (or, with `one_of`, a `one_of`) filled in with `args`: its fields' (or cases')
    /// types with the args in place of its type parameters. The same args always give the same type.
    #[cold]
    pub fn filled_in(&mut self, one_of: bool, template: u32, args: Vec<TypeId>) -> TypeId {
        let declared = if one_of {
            self.one_ofs.get(template as usize).map(|found| (found.name.clone(), found.generic.clone()))
        } else {
            self.records.get(template as usize).map(|found| (found.name.clone(), found.generic.clone()))
        };
        let Some((name, Some(generic))) = declared else {
            return self.intern(if one_of { Type::OneOf(template) } else { Type::Record(template) });
        };
        if generic.args == args {
            return self.intern(if one_of { Type::OneOf(template) } else { Type::Record(template) });
        }
        let key = (one_of, template, args.clone());
        if let Some(&known) = self.filled_in.get(&key) {
            return self.intern(if one_of { Type::OneOf(known) } else { Type::Record(known) });
        }
        let map: Vec<(u32, TypeId)> = generic
            .args
            .iter()
            .zip(&args)
            .filter_map(|(&parameter, &filled)| match self.get(parameter) {
                Type::Parameter(number) => Some((*number, filled)),
                _ => None,
            })
            .collect();
        // Made and remembered before its fields, so a field holding the same type finds it.
        let index = if one_of {
            let index = u32::try_from(self.one_ofs.len()).unwrap_or(u32::MAX);
            self.one_ofs.push(OneOfType { name, cases: Vec::new(), generic: Some(Generic { template, args }) });
            index
        } else {
            let index = u32::try_from(self.records.len()).unwrap_or(u32::MAX);
            self.records.push(RecordType { name, fields: Vec::new(), generic: Some(Generic { template, args }) });
            index
        };
        self.filled_in.insert(key, index);
        if one_of {
            let cases = self.one_ofs.get(template as usize).map(|found| found.cases.clone()).unwrap_or_default();
            let cases: Vec<CaseType> = cases
                .into_iter()
                .map(|case| CaseType {
                    name: case.name,
                    fields: case
                        .fields
                        .into_iter()
                        .map(|(field, type_id)| (field, self.substitute(type_id, &map)))
                        .collect(),
                })
                .collect();
            if let Some(slot) = self.one_ofs.get_mut(index as usize) {
                slot.cases = cases;
            }
            self.intern(Type::OneOf(index))
        } else {
            let fields = self.records.get(template as usize).map(|found| found.fields.clone()).unwrap_or_default();
            let fields: Vec<(String, TypeId)> =
                fields.into_iter().map(|(field, type_id)| (field, self.substitute(type_id, &map))).collect();
            if let Some(slot) = self.records.get_mut(index as usize) {
                slot.fields = fields;
            }
            self.intern(Type::Record(index))
        }
    }

    /// The types a generic record or `one_of` is filled in with, when it's one.
    fn generic_args(&self, id: TypeId) -> Option<Vec<TypeId>> {
        self.generic_of(id).map(|(_, generic)| generic.args.clone())
    }

    /// Whether the script declares a generic record or `one_of` (D222).
    #[must_use]
    pub fn has_generic_types(&self) -> bool {
        self.records.iter().any(|record| record.generic.is_some())
            || self.one_ofs.iter().any(|one_of| one_of.generic.is_some())
    }

    /// Whether any call has a unit to work out (D218).
    #[must_use]
    pub fn works_out_units(&self) -> bool {
        !self.unit_bindings.is_empty()
    }

    /// trace: D218. A unit a call works out, to be bound as its arguments are matched with its parameters.
    pub fn fresh_unit(&mut self) -> Option<UnitRef> {
        let member = u16::try_from(self.unit_bindings.len()).ok().filter(|&member| member < u16::MAX)?;
        self.unit_bindings.push(None);
        Some(UnitRef { group: UNIT_VARIABLE, member })
    }

    /// A unit with each unit a call works out that's bound followed to what it's bound to.
    #[must_use]
    #[cold]
    pub fn resolved_unit(&self, unit: Unit) -> Unit {
        if unit.parts().any(|part| part.group == UNIT_VARIABLE) {
            unit.mapped(|part| self.resolved_unit_ref(part))
        } else {
            unit
        }
    }

    fn resolved_unit_ref(&self, mut unit_ref: UnitRef) -> UnitRef {
        for _ in 0..=self.unit_bindings.len() {
            if unit_ref.group != UNIT_VARIABLE {
                return unit_ref;
            }
            match self.unit_bindings.get(usize::from(unit_ref.member)) {
                Some(Some(bound)) => unit_ref = *bound,
                _ => return unit_ref,
            }
        }
        unit_ref
    }

    /// trace: D218. Makes two units the same, binding a unit a call works out to the other; points and rates must
    /// match as they're written (D120, D220).
    #[cold]
    fn unify_units(&mut self, left: Unit, right: Unit) -> bool {
        let (left, right) = (self.resolved_unit(left), self.resolved_unit(right));
        left.point == right.point
            && self.unify_unit_sides(left.over(), right.over())
            && self.unify_unit_sides(left.under(), right.under())
    }

    /// The units on one side of two units' lines: what's on both is the same, and what's left is matched in order.
    #[cold]
    fn unify_unit_sides(&mut self, left: &[UnitRef], right: &[UnitRef]) -> bool {
        if left.len() != right.len() {
            return false;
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
        waiting.into_iter().zip(right).all(|(left, right)| self.unify_unit_refs(left, right))
    }

    fn unify_unit_refs(&mut self, left: UnitRef, right: UnitRef) -> bool {
        let (left, right) = (self.resolved_unit_ref(left), self.resolved_unit_ref(right));
        if left == right {
            return true;
        }
        let (variable, to) = match (left.group, right.group) {
            (UNIT_VARIABLE, _) => (left, right),
            (_, UNIT_VARIABLE) => (right, left),
            _ => return false,
        };
        match self.unit_bindings.get_mut(usize::from(variable.member)) {
            Some(slot) => {
                *slot = Some(to);
                true
            }
            None => false,
        }
    }

    /// How deeply a type nests, counted without nesting in the host's stack: `Int` is 0, `List<Int>` 1.
    #[must_use]
    pub fn depth(&self, id: TypeId) -> u32 {
        let mut deepest = 0;
        let mut waiting = vec![(id, 0u32)];
        while let Some((id, depth)) = waiting.pop() {
            deepest = deepest.max(depth);
            match self.get(id) {
                Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => {
                    waiting.push((*item, depth + 1));
                }
                Type::Dict { key, value } => {
                    waiting.push((*key, depth + 1));
                    waiting.push((*value, depth + 1));
                }
                Type::Record(_) | Type::OneOf(_) => {
                    for arg in self.generic_args(id).unwrap_or_default() {
                        waiting.push((arg, depth + 1));
                    }
                }
                _ => {}
            }
        }
        deepest
    }

    /// trace: D161. Whether one type parameter is anywhere in the type.
    #[must_use]
    #[cold]
    pub fn mentions_parameter(&self, id: TypeId, parameter: TypeId) -> bool {
        let (id, parameter) = (self.resolve(id), self.resolve(parameter));
        if id == parameter {
            return true;
        }
        match self.get(id) {
            Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => {
                self.mentions_parameter(*item, parameter)
            }
            Type::Dict { key, value } => {
                self.mentions_parameter(*key, parameter) || self.mentions_parameter(*value, parameter)
            }
            Type::Record(_) | Type::OneOf(_) => self
                .generic_args(id)
                .is_some_and(|args| args.iter().any(|&arg| self.mentions_parameter(arg, parameter))),
            // trace: D218. A unit parameter is mentioned in a unit's slot.
            Type::Measured { base, unit } => {
                let Type::Parameter(number) = self.get(parameter) else {
                    return self.mentions_parameter(*base, parameter);
                };
                let named =
                    |unit_ref: UnitRef| unit_ref.group == UNIT_PARAMETER && u32::from(unit_ref.member) == *number;
                unit.parts().any(named) || self.mentions_parameter(*base, parameter)
            }
            _ => false,
        }
    }

    /// trace: D161. The first type parameter in a type, the type itself when it is one.
    #[must_use]
    #[cold]
    pub fn first_parameter(&self, id: TypeId) -> Option<TypeId> {
        match self.get(id) {
            Type::Parameter(_) => Some(id),
            Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => self.first_parameter(*item),
            Type::Dict { key, value } => self.first_parameter(*key).or_else(|| self.first_parameter(*value)),
            Type::Record(_) | Type::OneOf(_) => {
                self.generic_args(id).unwrap_or_default().into_iter().find_map(|arg| self.first_parameter(arg))
            }
            _ => None,
        }
    }

    /// trace: D161. Whether a type parameter is anywhere in the type.
    #[must_use]
    pub fn has_parameter(&self, id: TypeId) -> bool {
        match self.get(id) {
            Type::Parameter(_) => true,
            Type::Measured { unit, .. } => unit.parts().any(|part| part.group == UNIT_PARAMETER),
            Type::Record(_) | Type::OneOf(_) => {
                self.generic_args(id).is_some_and(|args| args.iter().any(|&arg| self.has_parameter(arg)))
            }
            Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => self.has_parameter(*item),
            Type::Dict { key, value } => self.has_parameter(*key) || self.has_parameter(*value),
            _ => false,
        }
    }

    /// The type with every variable bound so far followed all the way down, so nothing in it changes later; one
    /// still open stays open.
    #[cold]
    pub fn settled_copy(&mut self, id: TypeId) -> TypeId {
        let id = self.resolve_variables(id);
        match self.raw(id).clone() {
            Type::List { item, max } => {
                let item = self.settled_copy(item);
                self.intern(Type::List { item, max })
            }
            Type::Array { item, length } => {
                let item = self.settled_copy(item);
                self.intern(Type::Array { item, length })
            }
            Type::Dict { key, value } => {
                let (key, value) = (self.settled_copy(key), self.settled_copy(value));
                self.intern(Type::Dict { key, value })
            }
            Type::Maybe(inner) => {
                let inner = self.settled_copy(inner);
                self.intern(Type::Maybe(inner))
            }
            // trace: D218. A unit a call worked out, put in place.
            Type::Measured { base, unit } => {
                let base = self.settled_copy(base);
                let unit = self.resolved_unit(unit);
                self.intern(Type::Measured { base, unit })
            }
            // trace: D222. A generic record or `one_of` with what it's filled in with worked out is the one type for
            // those types.
            Type::Record(_) | Type::OneOf(_) => {
                match self.generic_of(id).map(|(one_of, found)| (one_of, found.clone())) {
                    Some((one_of, generic)) => {
                        let args = generic.args.iter().map(|&arg| self.settled_copy(arg)).collect::<Vec<_>>();
                        self.filled_in(one_of, generic.template, args)
                    }
                    None => id,
                }
            }
            _ => id,
        }
    }

    /// Follows bound variables, but not a ranged number to its plain type.
    fn resolve_variables(&self, mut id: TypeId) -> TypeId {
        for _ in 0..=self.bindings.len() + 1 {
            match self.raw(id) {
                Type::Variable(variable) => match self.bindings.get(*variable as usize) {
                    Some(Some(bound)) => id = *bound,
                    _ => return id,
                },
                _ => return id,
            }
        }
        id
    }

    /// A new type to be worked out.
    pub fn fresh(&mut self) -> TypeId {
        let variable = u32::try_from(self.bindings.len()).unwrap_or(u32::MAX);
        self.bindings.push(None);
        // A type to be worked out is a new one every time, so it's never looked for, and isn't put in the table.
        let id = TypeId(u32::try_from(self.types.len()).unwrap_or(u32::MAX));
        self.types.push(Type::Variable(variable));
        id
    }

    pub fn list(&mut self, item: TypeId) -> TypeId {
        self.intern(Type::List { item, max: None })
    }

    pub fn maybe(&mut self, inner: TypeId) -> TypeId {
        self.intern(Type::Maybe(inner))
    }

    pub fn dict(&mut self, key: TypeId, value: TypeId) -> TypeId {
        self.intern(Type::Dict { key, value })
    }

    fn raw(&self, id: TypeId) -> &Type {
        self.types.get(id.0 as usize).unwrap_or(&Type::Error)
    }

    /// Whether a unit has cancelled to nothing, now that the units a call works out are bound. On its own, so that
    /// [`TypeTable::resolve`], asked of every type over and over, has nothing to set up for it.
    #[cold]
    #[inline(never)]
    fn cancels(&self, unit: &Unit) -> bool {
        self.resolved_unit(*unit).is_plain()
    }

    /// Follows bound variables until a real type, or a variable still open.
    #[must_use]
    #[inline]
    pub fn resolve(&self, id: TypeId) -> TypeId {
        // Most types stand for themselves, and this is asked of every one over and over.
        match self.raw(id) {
            Type::Variable(_) | Type::Ranged { .. } | Type::Measured { .. } => self.resolve_through(id),
            _ => id,
        }
    }

    fn resolve_through(&self, mut id: TypeId) -> TypeId {
        // A chain of bindings is never longer than the number of variables.
        for _ in 0..=self.bindings.len() + 1 {
            match self.raw(id) {
                Type::Variable(variable) => match self.bindings.get(*variable as usize) {
                    Some(Some(bound)) => id = *bound,
                    _ => return id,
                },
                // trace: D128. A ranged number is its plain type, as far as every type rule goes.
                Type::Ranged { base, .. } => id = *base,
                // trace: D246. A unit a call worked out that cancels, as `secs per secs`, leaves a plain number.
                Type::Measured { base, unit } if !self.unit_bindings.is_empty() && self.cancels(unit) => id = *base,
                _ => return id,
            }
        }
        id
    }

    /// The type itself, with its outermost variable followed.
    #[must_use]
    pub fn get(&self, id: TypeId) -> &Type {
        self.raw(self.resolve(id))
    }

    #[must_use]
    #[cold]
    pub fn is_error(&self, id: TypeId) -> bool {
        matches!(self.get(id), Type::Error)
    }

    /// Whether the type's outermost shape is still open.
    #[must_use]
    #[cold]
    pub fn is_open(&self, id: TypeId) -> bool {
        matches!(self.get(id), Type::Variable(_))
    }

    /// Whether the type is worked out all the way down.
    #[must_use]
    pub fn is_settled(&self, id: TypeId) -> bool {
        match self.get(id) {
            Type::Variable(_) => false,
            Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => self.is_settled(*item),
            Type::Dict { key, value } => self.is_settled(*key) && self.is_settled(*value),
            Type::Measured { base, unit } => {
                let unit = self.resolved_unit(*unit);
                self.is_settled(*base) && unit.parts().all(|part| part.group != UNIT_VARIABLE)
            }
            Type::Record(_) | Type::OneOf(_) => {
                self.generic_args(id).is_none_or(|args| args.iter().all(|&arg| self.is_settled(arg)))
            }
            _ => true,
        }
    }

    fn occurs(&self, variable: u32, inside: TypeId) -> bool {
        match self.get(inside) {
            Type::Variable(other) => *other == variable,
            Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => self.occurs(variable, *item),
            Type::Dict { key, value } => self.occurs(variable, *key) || self.occurs(variable, *value),
            Type::Record(_) | Type::OneOf(_) => {
                self.generic_args(inside).is_some_and(|args| args.iter().any(|&arg| self.occurs(variable, arg)))
            }
            _ => false,
        }
    }

    /// Makes two types the same, binding variables as needed. Gives `false` when they can't be the same.
    /// A refused expression's type fits anything (Unio D55).
    pub fn unify(&mut self, left: TypeId, right: TypeId) -> bool {
        let left = self.resolve(left);
        let right = self.resolve(right);
        if left == right {
            return true;
        }
        match (self.raw(left).clone(), self.raw(right).clone()) {
            (Type::Error, _) | (_, Type::Error) => true,
            (Type::Variable(variable), _) => self.bind(variable, right),
            (_, Type::Variable(variable)) => self.bind(variable, left),
            (Type::List { item: a, max: max_a }, Type::List { item: b, max: max_b }) => {
                max_a == max_b && self.unify(a, b)
            }
            (Type::Array { item: a, length: length_a }, Type::Array { item: b, length: length_b }) => {
                length_a == length_b && self.unify(a, b)
            }
            (Type::Dict { key: key_a, value: value_a }, Type::Dict { key: key_b, value: value_b }) => {
                self.unify(key_a, key_b) && self.unify(value_a, value_b)
            }
            (Type::Maybe(a), Type::Maybe(b)) => self.unify(a, b),
            // trace: D222. Two of a generic record or `one_of` are the same type when they're filled in alike.
            (Type::Record(_), Type::Record(_)) | (Type::OneOf(_), Type::OneOf(_)) => {
                let (Some((_, a)), Some((_, b))) = (self.generic_of(left), self.generic_of(right)) else {
                    return false;
                };
                if a.template != b.template || a.args.len() != b.args.len() {
                    return false;
                }
                let pairs: Vec<(TypeId, TypeId)> = a.args.iter().copied().zip(b.args.iter().copied()).collect();
                pairs.into_iter().all(|(a, b)| self.unify(a, b))
            }
            // trace: D218. Units a call works out are bound as the rest of the type matches.
            (Type::Measured { base: a, unit: unit_a }, Type::Measured { base: b, unit: unit_b }) => {
                self.unify(a, b) && self.unify_units(unit_a, unit_b)
            }
            _ => false,
        }
    }

    fn bind(&mut self, variable: u32, to: TypeId) -> bool {
        if self.occurs(variable, to) {
            return false;
        }
        if !self.waiting.is_empty() {
            self.note_settled(variable, to);
        }
        match self.bindings.get_mut(variable as usize) {
            Some(slot) => {
                *slot = Some(to);
                true
            }
            None => false,
        }
    }

    /// trace: D239. Remembers which line settles a type a name waits for. One made the same as another still open
    /// passes its waiting on.
    fn note_settled(&mut self, variable: u32, to: TypeId) {
        let Some(at) = self.waiting.iter().position(|(waiting, settled)| *waiting == variable && settled.is_none())
        else {
            return;
        };
        if let Type::Variable(next) = *self.raw(to) {
            self.waiting.push((next, None));
        } else if let Some((_, settled)) = self.waiting.get_mut(at) {
            *settled = Some(self.line);
        }
    }

    /// trace: D239. Watches for the line that settles each type still open in `id`, a new name's.
    pub fn wait_for(&mut self, id: TypeId) {
        let mut inside = vec![id];
        while let Some(id) = inside.pop() {
            match self.get(id) {
                Type::Variable(variable) => {
                    let variable = *variable;
                    self.waiting.push((variable, None));
                }
                Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => inside.push(*item),
                Type::Dict { key, value } => inside.extend([*key, *value]),
                Type::Record(_) | Type::OneOf(_) => inside.extend(self.generic_args(id).unwrap_or_default()),
                _ => {}
            }
        }
    }

    /// trace: D239. The line that settled a type a name was waiting for, when that's where `id`, or a part of it, comes
    /// from.
    #[must_use]
    #[cold]
    pub fn settled_by(&self, id: TypeId) -> Option<Place> {
        let mut inside = vec![id];
        let mut looked = 0usize;
        while let Some(mut id) = inside.pop() {
            looked += 1;
            if looked > 1000 {
                return None;
            }
            while let Type::Variable(variable) = self.raw(id) {
                let waited = self.waiting.iter().find(|(waiting, _)| waiting == variable);
                if let Some((_, Some(place))) = waited {
                    return Some(*place);
                }
                match self.bindings.get(*variable as usize) {
                    Some(Some(bound)) => id = *bound,
                    _ => break,
                }
            }
            match self.raw(id) {
                Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => inside.push(*item),
                Type::Dict { key, value } => inside.extend([*key, *value]),
                _ => {}
            }
        }
        None
    }

    /// trace: D239. Settles every type nothing in the script ever needed, as an empty list's item never added: nothing
    /// is ever held there, so it's nothing. Gives whether there was one.
    pub fn settle_rest(&mut self) -> bool {
        let mut any = false;
        for binding in self.bindings.iter_mut().filter(|binding| binding.is_none()) {
            *binding = Some(NOTHING);
            any = true;
        }
        any
    }

    /// A unit's name as it's written, with its group when another group has a unit of the same name (D112).
    #[must_use]
    #[cold]
    pub fn unit_name(&self, unit: UnitRef) -> String {
        let unit = self.resolved_unit_ref(unit);
        match unit.group {
            // trace: D218. A unit parameter is written as declared, `?` and all.
            UNIT_PARAMETER => {
                return self.parameters.get(usize::from(unit.member)).cloned().unwrap_or_else(|| "?".to_owned());
            }
            UNIT_VARIABLE => return "?".to_owned(),
            _ => {}
        }
        let name = self
            .unit_groups
            .get(usize::from(unit.group))
            .and_then(|group| group.members.get(usize::from(unit.member)))
            .map_or("?", |member| member.name.as_str());
        let clashes = self
            .unit_groups
            .iter()
            .enumerate()
            .filter(|(index, group)| {
                *index != usize::from(unit.group) && group.members.iter().any(|member| member.name == name)
            })
            .count();
        if clashes > 0 {
            let group = self.unit_groups.get(usize::from(unit.group)).map_or("?", |group| group.name.as_str());
            format!("{group}::{name}")
        } else {
            name.to_owned()
        }
    }

    /// A unit as it's written: `secs`, `px.point`, `px times px`, `px per secs per secs`, `per secs` (D112, D121, D267, D275).
    #[must_use]
    #[cold]
    pub fn unit_text(&self, unit: Unit) -> String {
        let over: Vec<String> = unit.over().iter().map(|&part| self.unit_name(part)).collect();
        let mut text = over.join(" times ");
        if unit.point {
            text.push_str(".point");
        }
        for &part in unit.under() {
            text.push_str(if text.is_empty() { "per " } else { " per " });
            text.push_str(&self.unit_name(part));
        }
        text
    }

    /// A number type's unit, when it has one, and its plain number type.
    #[must_use]
    #[cold]
    pub fn measured(&self, id: TypeId) -> Option<(TypeId, Unit)> {
        match self.get(id) {
            Type::Measured { base, unit } => Some((*base, self.resolved_unit(*unit))),
            _ => None,
        }
    }

    /// A ranged number's limits, when the type as written has them (D107, D128).
    #[must_use]
    pub fn limits(&self, id: TypeId) -> Option<Limits> {
        match self.raw(id) {
            Type::Ranged { limits, .. } => Some(*limits),
            _ => None,
        }
    }

    /// Gives every variable still open inside a type the refused type, so nothing more is said about it.
    #[cold]
    pub fn settle_as_error(&mut self, id: TypeId) {
        let id = self.resolve(id);
        match self.raw(id).clone() {
            Type::Variable(variable) => {
                if let Some(slot) = self.bindings.get_mut(variable as usize) {
                    *slot = Some(ERROR);
                }
            }
            Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => self.settle_as_error(item),
            Type::Dict { key, value } => {
                self.settle_as_error(key);
                self.settle_as_error(value);
            }
            _ => {}
        }
    }

    /// trace: D241, D242. A type in a message: how a value of it is written, with an example, and then its name and what
    /// it's based on in brackets. A script's own type goes by its name.
    #[must_use]
    #[cold]
    pub fn describe(&self, id: TypeId) -> String {
        self.described(id, true)
    }

    /// trace: D242. What a value shown beside it is: as [`TypeTable::describe`], with no example, since the value is
    /// there to see.
    #[must_use]
    pub fn describe_shown(&self, id: TypeId) -> String {
        self.described(id, false)
    }

    fn described(&self, id: TypeId, example: bool) -> String {
        let like = |id: TypeId| if example { format!(", like `{}`", self.example(id)) } else { String::new() };
        match self.get(id) {
            Type::Variable(_) => "a value whose type isn't worked out yet".to_owned(),
            Type::Error => "a value whose type isn't known".to_owned(),
            Type::Nothing => "nothing".to_owned(),
            Type::Int => format!("a whole number{} (`Int`, any size)", like(id)),
            Type::BinRat => format!("a number written with a point{} (`BinRat`, IEEE 754 binary64)", like(id)),
            Type::Decimal => format!("an exact number{} (`Decimal`, IEEE 754 decimal128)", like(id)),
            Type::Text => {
                let (major, _, _) = crate::text::UNICODE_VERSION;
                format!("text in quotes{} (`Text`, Unicode {major} in UTF-8)", like(id))
            }
            Type::Bool => "true or false (`Bool`)".to_owned(),
            Type::List { max, .. } => {
                let most = max.map_or_else(String::new, |max| format!(" of at most {max}"));
                format!("a list{most}, like `{}` (`List`)", self.example(id))
            }
            Type::Array { length, .. } => {
                format!("an array of exactly {length}, like `{}` (`Array`)", self.example(id))
            }
            Type::Dict { .. } => format!("pairs, like `{}` (`Dict`)", self.example(id)),
            Type::Maybe(_) => format!("a `Maybe`, like `{}`", self.example(id)),
            // trace: D218. What fills in a unit parameter is a unit alone.
            Type::Measured { base, unit } if *base == NOTHING => format!("`{}`", self.unit_text(*unit)),
            Type::Measured { base, unit } => {
                let (what, based_on) = match self.get(*base) {
                    Type::BinRat => ("a number written with a point", "`BinRat`, IEEE 754 binary64"),
                    Type::Decimal => ("an exact number", "`Decimal`, IEEE 754 decimal128"),
                    _ => ("a whole number", "`Int`, any size"),
                };
                if example {
                    format!("{what} with a unit, like `{}` ({based_on})", self.example(id))
                } else {
                    format!("{what} in `{}` ({based_on})", self.unit_text(*unit))
                }
            }
            Type::Record(_) | Type::OneOf(_) => {
                let written = self.type_name(id);
                let article = if written.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" };
                format!("{article} `{written}`")
            }
            Type::Parameter(_) | Type::Ranged { .. } => format!("`{}`", self.written(id)),
        }
    }

    /// A value of a type as a script writes it, for a message: an everyday one, not the plainest, which stands for the
    /// type itself (D241, D242).
    fn example(&self, id: TypeId) -> String {
        match self.get(id) {
            Type::Int => "5".to_owned(),
            Type::BinRat => "1.0".to_owned(),
            Type::Decimal => "exactly 4.99".to_owned(),
            Type::Text => "\"hi\"".to_owned(),
            Type::Bool => "true".to_owned(),
            Type::List { item, .. } | Type::Array { item, .. } => match self.get(*item) {
                Type::Int | Type::Variable(_) => "{1, 2, 3}".to_owned(),
                _ => format!("{{{}}}", self.example(*item)),
            },
            Type::Dict { key, value } => {
                let key = match self.get(*key) {
                    Type::Text | Type::Variable(_) => "\"sword\"".to_owned(),
                    _ => self.example(*key),
                };
                let value = match self.get(*value) {
                    Type::Int | Type::Variable(_) => "1".to_owned(),
                    _ => self.example(*value),
                };
                format!("{{{key}: {value}}}")
            }
            Type::Maybe(inner) => format!("Maybe.some{{value: {}}}", self.example(*inner)),
            Type::Measured { base, unit } => format!("{} {}", self.example(*base), self.unit_text(*unit)),
            Type::Record(_) => format!("{}{{…}}", self.type_name(id)),
            Type::OneOf(one_of) => {
                let case = self.one_ofs.get(*one_of as usize).and_then(|one_of| one_of.cases.first());
                let name = case.map_or("…", |case| case.name.as_str());
                let parts = if case.is_some_and(|case| !case.fields.is_empty()) { "{…}" } else { "" };
                format!("{}.{name}{parts}", self.type_name(id))
            }
            Type::Variable(_) | Type::Error | Type::Nothing | Type::Parameter(_) | Type::Ranged { .. } => {
                "…".to_owned()
            }
        }
    }

    /// A record's or a `one_of`'s own name, without what it's filled in with, or any other type as it's written.
    #[must_use]
    pub fn type_name(&self, id: TypeId) -> String {
        match self.get(id) {
            Type::Record(record) => {
                self.records.get(*record as usize).map_or_else(|| "?".to_owned(), |record| record.name.clone())
            }
            Type::OneOf(one_of) => {
                self.one_ofs.get(*one_of as usize).map_or_else(|| "?".to_owned(), |one_of| one_of.name.clone())
            }
            _ => self.written(id),
        }
    }

    /// trace: D239. Whether a type says what it holds, all the way down: one made empty, and never used, doesn't.
    #[must_use]
    #[cold]
    pub fn says_what_it_holds(&self, id: TypeId) -> bool {
        match self.get(id) {
            Type::Nothing | Type::Variable(_) => false,
            Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => self.says_what_it_holds(*item),
            Type::Dict { key, value } => self.says_what_it_holds(*key) && self.says_what_it_holds(*value),
            _ => true,
        }
    }

    /// trace: D262, D265. The type as a script writes it, by its name, with a list's or an array's limit.
    #[must_use]
    pub fn written(&self, id: TypeId) -> String {
        match self.get(id) {
            Type::Variable(_) | Type::Error => "?".to_owned(),
            Type::Nothing => "nothing".to_owned(),
            Type::Int => "Int".to_owned(),
            Type::BinRat => "BinRat".to_owned(),
            Type::Bool => "Bool".to_owned(),
            Type::Text => "Text".to_owned(),
            Type::Decimal => "Decimal".to_owned(),
            Type::List { item, max } => {
                let limit = max.map_or_else(String::new, |max| format!("[len.max: {max}]"));
                format!("List<{}>{limit}", self.written(*item))
            }
            Type::Array { item, length } => format!("Array<{}>[len: {length}]", self.written(*item)),
            Type::Dict { key, value } => format!("Dict<key: {}, value: {}>", self.written(*key), self.written(*value)),
            Type::Record(_) | Type::OneOf(_) => {
                let name = self.type_name(id);
                match self.generic_args(id) {
                    Some(args) if !args.is_empty() => {
                        let args: Vec<String> = args.iter().map(|&arg| self.written(arg)).collect();
                        format!("{name}<{}>", args.join(", "))
                    }
                    _ => name,
                }
            }
            Type::Maybe(inner) => format!("Maybe<{}>", self.written(*inner)),
            Type::Parameter(parameter) => self.parameters.get(*parameter as usize).cloned().unwrap_or_default(),
            Type::Ranged { base, .. } => self.written(*base),
            // trace: D218. What fills in a unit parameter is a unit alone.
            Type::Measured { base, unit } if *base == NOTHING => self.unit_text(*unit),
            Type::Measured { base, unit } => format!("{}[unit: {}]", self.written(*base), self.unit_text(*unit)),
        }
    }

    /// Whether a value of this type lives on the heap, held by counted holders (D15).
    #[must_use]
    pub fn is_reference(&self, id: TypeId) -> bool {
        match self.get(id) {
            Type::Text
            | Type::Decimal
            | Type::List { .. }
            | Type::Array { .. }
            | Type::Dict { .. }
            | Type::Record(_)
            | Type::Maybe(_) => true,
            Type::OneOf(one_of) => self
                .one_ofs
                .get(*one_of as usize)
                .is_some_and(|one_of| one_of.cases.iter().any(|case| !case.fields.is_empty())),
            // A number with a unit is held as its number is: an exact one on the heap (D116).
            Type::Measured { base, .. } => self.is_reference(*base),
            _ => false,
        }
    }
}

// ---- in a `.lohkc` file (D141) ----

/// How many types Lohk's own table starts with, each at its fixed number.
const FIXED_TYPES: usize = DECIMAL.0 as usize + 1;

/// The lists [`TypeTable::verify`] works in: each type's parts, how deep each is, which are being walked, and the
/// walk itself.
#[derive(Default)]
struct VerifyLists {
    inside: Vec<([TypeId; 2], u8)>,
    depth: Vec<Option<u32>>,
    walking: Vec<bool>,
    stack: Vec<(usize, usize)>,
}

use crate::compile::file::{FileError, Reader, Writer};

/// How deeply a file's types may nest, so walking one can't overrun the host's stack.
const DEEPEST_IN_FILE: u32 = 256;

impl TypeTable {
    /// How many types it has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.types.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }

    /// Writes the table into a `.lohkc` file.
    #[allow(clippy::too_many_lines)] // one case per kind of type, then each list in turn
    pub fn write_file(&self, out: &mut Writer) {
        // trace: D173. A table of Lohk's own types and nothing else, as a simple script's is, is one flag.
        out.flag(self.only_lohk_own());
        if self.only_lohk_own() {
            return;
        }
        let unit = |unit: UnitRef, out: &mut Writer| {
            out.u16(unit.group);
            out.u16(unit.member);
        };
        out.count(self.types.len());
        for kind in &self.types {
            match kind {
                Type::Variable(variable) => {
                    out.u8(0);
                    out.u32(*variable);
                }
                Type::Error => out.u8(1),
                Type::Nothing => out.u8(2),
                Type::Int => out.u8(3),
                Type::BinRat => out.u8(4),
                Type::Bool => out.u8(5),
                Type::Text => out.u8(6),
                Type::Decimal => out.u8(8),
                Type::List { item, max } => {
                    out.u8(10);
                    out.u32(item.0);
                    out.flag(max.is_some());
                    out.u64(max.unwrap_or(0).cast_unsigned());
                }
                Type::Array { item, length } => {
                    out.u8(11);
                    out.u32(item.0);
                    out.u64(length.cast_unsigned());
                }
                Type::Dict { key, value } => {
                    out.u8(12);
                    out.u32(key.0);
                    out.u32(value.0);
                }
                Type::Record(record) => {
                    out.u8(13);
                    out.u32(*record);
                }
                Type::OneOf(one_of) => {
                    out.u8(14);
                    out.u32(*one_of);
                }
                Type::Maybe(inner) => {
                    out.u8(15);
                    out.u32(inner.0);
                }
                Type::Measured { base, unit: measured } => {
                    out.u8(16);
                    out.u32(base.0);
                    out.u8(measured.over);
                    out.u8(measured.under);
                    for part in measured.parts() {
                        unit(part, out);
                    }
                    out.flag(measured.point);
                }
                Type::Parameter(parameter) => {
                    out.u8(17);
                    out.u32(*parameter);
                }
                Type::Ranged { base, limits } => {
                    out.u8(18);
                    out.u32(base.0);
                    crate::compile::file::write_limits(*limits, out);
                }
            }
        }
        out.count(self.bindings.len());
        for binding in &self.bindings {
            out.flag(binding.is_some());
            out.u32(binding.map_or(0, |binding| binding.0));
        }
        let fields = |fields: &[(String, TypeId)], out: &mut Writer| {
            out.count(fields.len());
            for (name, type_id) in fields {
                out.text(name);
                out.u32(type_id.0);
            }
        };
        out.count(self.records.len());
        for record in &self.records {
            out.text(&record.name);
            fields(&record.fields, out);
        }
        out.count(self.one_ofs.len());
        for one_of in &self.one_ofs {
            out.text(&one_of.name);
            out.count(one_of.cases.len());
            for case in &one_of.cases {
                out.text(&case.name);
                fields(&case.fields, out);
            }
        }
        // Lohk's own groups, which every table starts with, are one flag (D171); only the rest are written.
        let own = Self::lohk_groups();
        let starts_with_own = self.unit_groups.get(..own.len()) == Some(own.as_slice());
        out.flag(starts_with_own);
        let written =
            if starts_with_own { self.unit_groups.get(own.len()..).unwrap_or(&[]) } else { &self.unit_groups[..] };
        out.count(written.len());
        for group in written {
            out.text(&group.name);
            out.count(group.members.len());
            for member in &group.members {
                out.text(&member.name);
                out.flag(member.size.is_some());
                crate::compile::file::write_size(member.size.unwrap_or(Size::ONE), out);
            }
        }
        out.count(self.big_edges.len());
        for edge in &self.big_edges {
            edge.write_file(out);
        }
        out.count(self.exact_edges.len());
        for edge in &self.exact_edges {
            edge.coefficient.write_file(out);
            out.u64(edge.exponent.cast_unsigned());
        }
        out.count(self.parameters.len());
        for (parameter, &required) in self.parameters.iter().zip(&self.required) {
            out.text(parameter);
            out.flag(required.is_some());
            out.u32(required.unwrap_or(0));
        }
        out.count(self.requirement_names.len());
        for name in &self.requirement_names {
            out.text(name);
        }
        out.count(self.meets.len());
        for &(meets, requirement) in &self.meets {
            out.u32(meets.0);
            out.u32(requirement);
        }
    }

    /// Reads a table back from a `.lohkc` file, for [`TypeTable::verify`] to check.
    ///
    /// # Errors
    ///
    /// When the file ends, or a part of it isn't a type's.
    #[allow(clippy::too_many_lines)] // one case per kind of type, then each list in turn
    pub fn read_file(input: &mut Reader) -> Result<std::sync::Arc<TypeTable>, FileError> {
        // trace: D171. Lohk's own table alone is shared by every script read with it, never copied or checked again.
        if input.flag()? {
            return Ok(TypeTable::shared_own());
        }
        let unit = |input: &mut Reader| -> Result<UnitRef, FileError> {
            Ok(UnitRef { group: input.u16()?, member: input.u16()? })
        };
        let count = input.count(1)?;
        let mut types = Vec::with_capacity(count);
        for _ in 0..count {
            types.push(match input.u8()? {
                0 => Type::Variable(input.u32()?),
                1 => Type::Error,
                2 => Type::Nothing,
                3 => Type::Int,
                4 => Type::BinRat,
                5 => Type::Bool,
                6 => Type::Text,
                8 => Type::Decimal,
                10 => {
                    let item = TypeId(input.u32()?);
                    let has_max = input.flag()?;
                    let max = input.u64()?.cast_signed();
                    Type::List { item, max: has_max.then_some(max) }
                }
                11 => Type::Array { item: TypeId(input.u32()?), length: input.u64()?.cast_signed() },
                12 => Type::Dict { key: TypeId(input.u32()?), value: TypeId(input.u32()?) },
                13 => Type::Record(input.u32()?),
                14 => Type::OneOf(input.u32()?),
                15 => Type::Maybe(TypeId(input.u32()?)),
                16 => {
                    let base = TypeId(input.u32()?);
                    let (over, under) = (input.u8()?, input.u8()?);
                    let damaged = || FileError::Damaged("a unit made of too many");
                    let mut parts = Vec::with_capacity(MOST_UNITS);
                    for _ in 0..usize::from(over) + usize::from(under) {
                        if parts.len() == MOST_UNITS {
                            return Err(damaged());
                        }
                        parts.push(unit(input)?);
                    }
                    let (over, under) = parts.split_at(usize::from(over));
                    let read = Unit::of(over, under).ok_or_else(damaged)?;
                    Type::Measured { base, unit: read.with_point(input.flag()?) }
                }
                17 => Type::Parameter(input.u32()?),
                18 => Type::Ranged { base: TypeId(input.u32()?), limits: crate::compile::file::read_limits(input)? },
                _ => return Err(FileError::Damaged("a type that isn't one")),
            });
        }
        let count = input.count(5)?;
        let mut bindings = Vec::with_capacity(count);
        for _ in 0..count {
            let bound = input.flag()?;
            let to = TypeId(input.u32()?);
            bindings.push(bound.then_some(to));
        }
        let fields = |input: &mut Reader| -> Result<Vec<(String, TypeId)>, FileError> {
            let count = input.count(8)?;
            let mut fields = Vec::with_capacity(count);
            for _ in 0..count {
                fields.push((input.text()?, TypeId(input.u32()?)));
            }
            Ok(fields)
        };
        let count = input.count(8)?;
        let mut records = Vec::with_capacity(count);
        for _ in 0..count {
            records.push(RecordType { name: input.text()?, fields: fields(input)?, generic: None });
        }
        let count = input.count(8)?;
        let mut one_ofs = Vec::with_capacity(count);
        for _ in 0..count {
            let name = input.text()?;
            let cases = input.count(8)?;
            let mut list = Vec::with_capacity(cases);
            for _ in 0..cases {
                list.push(CaseType { name: input.text()?, fields: fields(input)? });
            }
            one_ofs.push(OneOfType { name, cases: list, generic: None });
        }
        let starts_with_own = input.flag()?;
        let count = input.count(8)?;
        let only_own = starts_with_own && count == 0;
        let own = Self::lohk_groups();
        let mut unit_groups =
            if starts_with_own && count > 0 { own.as_ref().clone() } else { Vec::with_capacity(count) };
        for _ in 0..count {
            let name = input.text()?;
            let members = input.count(5)?;
            let mut list = Vec::with_capacity(members);
            for _ in 0..members {
                let name = input.text()?;
                let has_size = input.flag()?;
                let size = crate::compile::file::read_size(input)?;
                list.push(UnitMemberType { name, size: has_size.then_some(size) });
            }
            unit_groups.push(UnitGroupType { name, members: list });
        }
        let count = input.count(5)?;
        let mut big_edges = Vec::with_capacity(count);
        for _ in 0..count {
            big_edges.push(crate::big::Big::read_file(input)?);
        }
        let count = input.count(9)?;
        let mut exact_edges = Vec::with_capacity(count);
        for _ in 0..count {
            exact_edges.push(crate::compile::file::read_exact(input)?);
        }
        let count = input.count(4)?;
        let mut parameters = Vec::with_capacity(count);
        let mut required = Vec::with_capacity(count);
        for _ in 0..count {
            parameters.push(input.text()?);
            let has = input.flag()?;
            let requirement = input.u32()?;
            required.push(has.then_some(requirement));
        }
        let count = input.count(4)?;
        let mut requirement_names = Vec::with_capacity(count);
        for _ in 0..count {
            requirement_names.push(input.text()?);
        }
        let count = input.count(8)?;
        let mut meets = Vec::with_capacity(count);
        for _ in 0..count {
            meets.push((TypeId(input.u32()?), input.u32()?));
        }
        // Only checking looks types up by their kind, and a script from a file is checked already, so its table
        // has nothing to look up with: anything made from it later is simply a new type.
        Ok(std::sync::Arc::new(TypeTable {
            types,
            interned: HashMap::new(),
            bindings,
            records,
            one_ofs,
            // Lohk's own, and no others, are shared as a table made from text shares them (D140).
            unit_groups: if only_own { own } else { std::sync::Arc::new(unit_groups) },
            big_edges,
            exact_edges,
            parameters,
            required,
            requirement_names,
            meets,
            unit_bindings: Vec::new(),
            filled_in: HashMap::new(),
            waiting: Vec::new(),
            line: Place::default(),
        }))
    }

    /// trace: D141. Checks a table read from a file: every type it names is in it, every record, `one_of`, unit,
    /// variable and parameter one it has, and nothing inside a type leads back to it or nests too deep, so walking
    /// any type ends.
    ///
    /// # Errors
    ///
    /// What doesn't fit.
    pub fn verify(&self) -> Result<(), String> {
        // Lohk's own table, as `TypeTable::new` makes it, needs no checking.
        if self.only_lohk_own() {
            return Ok(());
        }
        // The lists checking works in, kept on the thread between files, so checking one makes nothing (D171).
        thread_local! {
            static KEPT: std::cell::Cell<VerifyLists> = std::cell::Cell::new(VerifyLists::default());
        }
        let mut lists = KEPT.take();
        let checked = self.verify_in(&mut lists);
        KEPT.set(lists);
        checked
    }

    #[allow(clippy::too_many_lines)] // what each kind of type names is checked, then the walk through them
    fn verify_in(&self, lists: &mut VerifyLists) -> Result<(), String> {
        let VerifyLists { inside, depth, walking, stack } = lists;
        inside.clear();
        depth.clear();
        walking.clear();
        let count = self.types.len();
        let in_table = |id: TypeId| (id.0 as usize) < count;
        // A generic procedure's own types, kept in the table though only its instances are compiled, hold its unit
        // parameters and the units its calls worked out (D218); either shows as written, or as `?`, and never runs.
        let unit_known = |unit: UnitRef| match unit.group {
            UNIT_PARAMETER => usize::from(unit.member) < self.parameters.len(),
            UNIT_VARIABLE => true,
            group => self
                .unit_groups
                .get(usize::from(group))
                .is_some_and(|found| usize::from(unit.member) < found.members.len()),
        };
        // Lohk's own plain types have fixed numbers (D140), so a table always starts with them.
        let fixed = [Type::Error, Type::Nothing, Type::Int, Type::BinRat, Type::Bool, Type::Text, Type::Decimal];
        for (number, kind) in fixed.iter().enumerate() {
            if self.types.get(number) != Some(kind) {
                return Err("its types don't start with Lohk's own".to_owned());
            }
        }
        // What's inside each type, followed when walking it: its parts, and what a variable is bound to.
        // At most two parts each, kept side by side, so checking makes one list for all of them (D171).
        inside.reserve(count);
        for kind in &self.types {
            let parts = match kind {
                Type::Variable(variable) => match self.bindings.get(*variable as usize) {
                    Some(Some(binding)) => ([*binding, TypeId(0)], 1),
                    Some(None) => ([TypeId(0); 2], 0),
                    None => return Err("a type to be worked out with no binding".to_owned()),
                },
                Type::List { item, .. } | Type::Array { item, .. } | Type::Maybe(item) => ([*item, TypeId(0)], 1),
                Type::Dict { key, value } => ([*key, *value], 2),
                Type::Measured { base, unit } => {
                    if !unit.parts().all(&unit_known) {
                        return Err("a unit that isn't one of the script's".to_owned());
                    }
                    ([*base, TypeId(0)], 1)
                }
                Type::Ranged { base, limits } => {
                    for edge in [limits.min, limits.max].into_iter().flatten() {
                        let place = usize::try_from(edge.bits).unwrap_or(usize::MAX);
                        if (edge.big && place >= self.big_edges.len())
                            || (limits.kind == LimitKind::Exact && place >= self.exact_edges.len())
                        {
                            return Err("a limit that isn't one of the script's".to_owned());
                        }
                    }
                    ([*base, TypeId(0)], 1)
                }
                Type::Record(record) if *record as usize >= self.records.len() => {
                    return Err("a record that isn't one of the script's".to_owned());
                }
                Type::OneOf(one_of) if *one_of as usize >= self.one_ofs.len() => {
                    return Err("a `one_of` that isn't one of the script's".to_owned());
                }
                Type::Parameter(parameter) if *parameter as usize >= self.parameters.len() => {
                    return Err("a type parameter that isn't one of the script's".to_owned());
                }
                _ => ([TypeId(0); 2], 0),
            };
            if !parts.0.iter().take(usize::from(parts.1)).all(|&part| in_table(part)) {
                return Err("a type inside another that isn't in the table".to_owned());
            }
            inside.push(parts);
        }
        let fields_known = |fields: &[(String, TypeId)]| fields.iter().all(|&(_, type_id)| in_table(type_id));
        if !self.records.iter().all(|record| fields_known(&record.fields))
            || !self.one_ofs.iter().all(|one_of| one_of.cases.iter().all(|case| fields_known(&case.fields)))
        {
            return Err("a field whose type isn't in the table".to_owned());
        }
        // Depth first, without nesting in the host's stack: a type met again while it's being walked is a loop.
        depth.resize(count, None);
        walking.resize(count, false);
        for start in 0..count {
            if depth.get(start).copied().flatten().is_some() {
                continue;
            }
            // A type with nothing inside is as deep as it gets at once, with no walk.
            if inside.get(start).is_some_and(|(_, parts)| *parts == 0) {
                if let Some(slot) = depth.get_mut(start) {
                    *slot = Some(0);
                }
                continue;
            }
            stack.clear();
            stack.push((start, 0));
            while let Some(&mut (at, ref mut next)) = stack.last_mut() {
                let parts =
                    inside.get(at).map_or(&[][..], |(parts, count)| parts.get(..usize::from(*count)).unwrap_or(&[]));
                if let Some(walking_now) = walking.get_mut(at) {
                    *walking_now = true;
                }
                if let Some(&part) = parts.get(*next) {
                    *next += 1;
                    let part = part.0 as usize;
                    if walking.get(part) == Some(&true) {
                        return Err("a type that holds itself through what's inside it".to_owned());
                    }
                    if depth.get(part).copied().flatten().is_none() {
                        stack.push((part, 0));
                    }
                    continue;
                }
                let deepest = parts.iter().filter_map(|part| depth.get(part.0 as usize).copied().flatten()).max();
                let own = deepest.map_or(0, |deepest| deepest + 1);
                if own > DEEPEST_IN_FILE {
                    return Err("a type nested too deep".to_owned());
                }
                if let Some(slot) = depth.get_mut(at) {
                    *slot = Some(own);
                }
                if let Some(walking_now) = walking.get_mut(at) {
                    *walking_now = false;
                }
                stack.pop();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d05_a_variable_is_bound_by_how_it_is_used() {
        let mut table = TypeTable::new();
        let parameter = table.fresh();
        let list = table.list(parameter);
        let int_list = table.list(INT);
        assert!(table.unify(list, int_list));
        assert_eq!(table.resolve(parameter), INT);
        assert!(!table.unify(parameter, BIN_RAT));
        assert_eq!(table.written(list), "List<Int>");
    }
}
