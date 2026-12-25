//! The syntax tree: a script as the parser read it, before any checking.

use crate::message::Place;

/// A whole script: its top level, in order (D4).
#[derive(Clone, Debug, Default)]
pub struct Script<'a> {
    pub items: Vec<Item<'a>>,
    /// The files it uses, on its first line, each with what's taken out of it (D276).
    pub uses: Vec<UsedFile<'a>>,
    /// The items marked `priv`, by their places in `items` (D278).
    pub private: Vec<usize>,
    /// How many lines the files before this one have, when a script is in several: its places count on from them (D277).
    pub lines_before: u32,
    /// How many expressions the script has; each has an `id` below this.
    pub expression_count: u32,
    /// The script as written, for fixes that show a whole line put right.
    pub source: &'a str,
    /// Each `end`'s line, with the note naming the block it closes, as `if` or `proc heal`, for an editor that writes
    /// it (D102, D208).
    pub end_notes: Vec<(u32, String)>,
    /// trace: D194. Read for an editor's cursor: the words that can stand on the cursor's line, when it holds only the
    /// cursor where only a block's closers can stand.
    pub cursor_closers: Option<Vec<&'static str>>,
    /// Each block's first line and its `end`'s, counting from 1, for an editor's outline and folding.
    pub block_lines: Vec<(u32, u32)>,
}

/// One file on a `uses` line: the folders it's in and its own name, counted from the top folder (D276, D281), and what's
/// taken out of it.
#[derive(Clone, Debug)]
pub struct UsedFile<'a> {
    pub path: Vec<Word<'a>>,
    pub taken: Vec<Taken<'a>>,
}

/// One name taken out of a file, with the one it goes by here after `as` (D276).
#[derive(Clone, Debug)]
pub struct Taken<'a> {
    pub name: Word<'a>,
    pub alias: Option<Word<'a>>,
}

impl<'a> Taken<'a> {
    /// What it's called in the file that takes it.
    #[must_use]
    pub fn here(&self) -> &Word<'a> {
        self.alias.as_ref().unwrap_or(&self.name)
    }
}

#[derive(Clone, Debug)]
pub enum Item<'a> {
    Statement(Statement<'a>),
    Procedure(Procedure<'a>),
    Kinds(Kinds<'a>),
    Record(RecordDeclaration<'a>),
    OneOf(OneOfDeclaration<'a>),
    HandlerGroup(HandlerGroup<'a>),
    UnitGroup(UnitGroup<'a>),
    PrefixGroup(PrefixGroup<'a>),
    Requirement(RequirementDeclaration<'a>),
}

/// A host's description of its doors, read from a `.d.lohk` file (D189 to D192): the scripts it's for, its doors,
/// each a procedure's first line with no body, and its types and unit groups, written as a script writes them.
#[derive(Clone, Debug)]
pub struct DescriptionTree<'a> {
    /// The `scripts { … }` line's paths, each with where it's written (D192).
    pub scripts: Vec<(String, Place)>,
    pub doors: Vec<DescribedDoor<'a>>,
    /// The host's records, `one_of`s and unit groups.
    pub items: Vec<Item<'a>>,
}

/// One door in a description: its first line, with its `labels` line under it when it has labels (D190, D41), and
/// whether it can pause (D52). A word's narrowings are doors as well, each with its full name.
#[derive(Clone, Debug)]
pub struct DescribedDoor<'a> {
    pub procedure: Procedure<'a>,
    pub pauses: bool,
}

/// `requirement Name` and the first lines of the methods a type meeting it has (D168).
#[derive(Clone, Debug)]
pub struct RequirementDeclaration<'a> {
    pub name: Word<'a>,
    /// Each method's first line, with no body; `?Self` stands for the type meeting it.
    pub methods: Vec<Procedure<'a>>,
}

/// `group.unit name` and its members, each `_::name base`, `_::name = amount unit`, or `_::name` when the name says how
/// many (D123, D274).
#[derive(Clone, Debug)]
pub struct UnitGroup<'a> {
    pub name: Word<'a>,
    pub members: Vec<UnitMember<'a>>,
    pub place: Place,
}

/// `group.prefix name` and its members, each `_::name = number` (D273, D274).
#[derive(Clone, Debug)]
pub struct PrefixGroup<'a> {
    pub name: Word<'a>,
    pub members: Vec<(Word<'a>, Expression<'a>)>,
    pub place: Place,
}

/// One unit of a group a script declares: its name, and how many of an earlier unit it is (D123).
#[derive(Clone, Debug)]
pub struct UnitMember<'a> {
    pub name: Word<'a>,
    pub size: UnitSize<'a>,
}

/// How big a unit is, as its line says.
#[derive(Clone, Debug)]
pub enum UnitSize<'a> {
    /// `base`, the one the others are counted in.
    Base,
    /// So many of an earlier unit: the amount, as written, and the unit it counts.
    Amount(Expression<'a>, UnitName<'a>),
    /// trace: D274. Nothing: its name is a prefix and an earlier unit, as `kilograms`.
    Named,
}

/// A unit's name, with its group when it's written to settle a clash, as `time::secs` (D112).
#[derive(Clone, Debug)]
pub struct UnitName<'a> {
    pub group: Option<Word<'a>>,
    pub name: Word<'a>,
}

/// A unit as written after a number or in a type: `secs`, `px.point`, `px times px`, `px per secs per secs` or `per secs`
/// (D112, D121, D267, D275).
#[derive(Clone, Debug)]
pub struct UnitWritten<'a> {
    /// The units multiplied, the first and each after `times`.
    pub over: Vec<UnitName<'a>>,
    /// The units divided by, each after `per`.
    pub under: Vec<UnitName<'a>>,
    pub point: bool,
    pub place: Place,
}

/// `group.handler name`, with its `handles { … }` line and its members (D110).
#[derive(Clone, Debug)]
pub struct HandlerGroup<'a> {
    pub name: Word<'a>,
    /// What it's for, each listed the way it's used, without the values (D110, D259).
    pub handles: Vec<Handles<'a>>,
    pub members: Vec<Handler<'a>>,
    pub place: Place,
}

/// One thing a handler group is for (D259): a procedure or door by its full name, or a conversion as `as Int`.
#[derive(Clone, Debug)]
pub enum Handles<'a> {
    Call(Vec<Word<'a>>),
    Conversion { way: Option<Word<'a>>, target: TypeExpression<'a> },
}

impl Handles<'_> {
    /// How it's listed: `spawn.boss`, or `as Int`.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Handles::Call(path) => path.iter().map(|word| word.text).collect::<Vec<_>>().join("."),
            Handles::Conversion { way, target } => {
                let way = way.as_ref().map_or_else(String::new, |way| format!(".{}", way.text));
                format!("as{way} {}", target.name.text)
            }
        }
    }
}

/// `::name[parameters]` in a handler group, and its cases (D97, D110, Unio D42, D44).
#[derive(Clone, Debug)]
pub struct Handler<'a> {
    pub name: Word<'a>,
    pub parameters: Vec<Parameter<'a>>,
    pub labels: Vec<LabelDeclaration<'a>>,
    pub labels_any_order: bool,
    pub defaults: Vec<DefaultDeclaration<'a>>,
    pub cases: Vec<OtherwiseCase<'a>>,
    pub place: Place,
}

/// A handler where it's used: `::name`, `group::name`, with `*` when it can jump, and its arguments (D98, D110, Unio
/// D42, D44).
#[derive(Clone, Debug)]
pub struct HandlerUse<'a> {
    pub group: Option<Word<'a>>,
    pub name: Word<'a>,
    pub jumps: bool,
    pub arguments: Vec<Entry<'a>>,
    pub place: Place,
}

/// A name with the place it's written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word<'a> {
    pub text: &'a str,
    pub place: Place,
}

/// A generic procedure's type parameter, as `?Item: Number` (D161, D166).
#[derive(Clone, Debug)]
pub struct TypeParameter<'a> {
    /// As written, `?` and all.
    pub name: Word<'a>,
    /// What its type must be able to do, as `Number` (D166).
    pub requirement: Option<Word<'a>>,
}

/// `proc name(parameters) -> Type ! {failures}` and its body (D21, D45, D262).
#[derive(Clone, Debug)]
pub struct Procedure<'a> {
    /// The name with its narrowings, as `spawn` and `boss` for `spawn.boss` (D43).
    pub path: Vec<Word<'a>>,
    /// A generic procedure's type parameters, as `?Item`, in the order written (D161).
    pub type_parameters: Vec<TypeParameter<'a>>,
    pub parameters: Vec<Parameter<'a>>,
    pub result: Option<TypeExpression<'a>>,
    pub failures: Option<Vec<Word<'a>>>,
    pub labels: Vec<LabelDeclaration<'a>>,
    /// Written `labels.any_order`: the labelled arguments go in any order (D87).
    pub labels_any_order: bool,
    pub defaults: Vec<DefaultDeclaration<'a>>,
    pub body: Block<'a>,
    pub place: Place,
    pub end_place: Place,
}

impl Script<'_> {
    /// The script's line as written, by its number, counting from 1.
    #[must_use]
    pub fn line(&self, number: u32) -> &str {
        let line = self.source.split('\n').nth(number.saturating_sub(1 + self.lines_before) as usize).unwrap_or("");
        line.strip_suffix('\r').unwrap_or(line)
    }
}

impl<'a> Procedure<'a> {
    /// The full name, with its narrowings joined by `.`, borrowed from the script when it's one word.
    #[must_use]
    pub fn name(&self) -> std::borrow::Cow<'a, str> {
        match self.path.as_slice() {
            [word] => std::borrow::Cow::Borrowed(word.text),
            path => std::borrow::Cow::Owned(path.iter().map(|word| word.text).collect::<Vec<_>>().join(".")),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Parameter<'a> {
    pub name: Word<'a>,
    pub written_type: Option<TypeExpression<'a>>,
    /// Marked `unused`: never read, on purpose (D61).
    pub unused: bool,
    /// Marked `mut`: a method's first parameter, standing for the variable the method is called on (D165).
    pub mutable: bool,
}

/// `parameter as label` on a `labels` line (D41, D42).
#[derive(Clone, Debug)]
pub struct LabelDeclaration<'a> {
    pub parameter: Word<'a>,
    pub label: Word<'a>,
}

/// `label: value` on a procedure's `defaults` line (D42), or `field: value` on a record's (D282).
#[derive(Clone, Debug)]
pub struct DefaultDeclaration<'a> {
    pub label: Word<'a>,
    pub value: Expression<'a>,
}

/// `kinds.proc word` and its procedures (D43, D252).
#[derive(Clone, Debug)]
pub struct Kinds<'a> {
    pub word: Word<'a>,
    pub members: Vec<Procedure<'a>>,
    pub place: Place,
}

/// `record Name` and its fields (D27).
#[derive(Clone, Debug)]
pub struct RecordDeclaration<'a> {
    pub name: Word<'a>,
    /// trace: D222. Its type parameters, in `< >` after its name, when it's generic.
    pub type_parameters: Vec<TypeParameter<'a>>,
    /// The values its fields take where they're left out, on its `defaults` line (D282).
    pub defaults: Vec<DefaultDeclaration<'a>>,
    pub fields: Vec<FieldDeclaration<'a>>,
    /// Its methods, each a procedure whose first parameter is a value of the record (D164).
    pub methods: Vec<Procedure<'a>>,
    /// The requirements it says it meets, on its first line (D167).
    pub meets: Vec<Word<'a>>,
}

#[derive(Clone, Debug)]
pub struct FieldDeclaration<'a> {
    pub name: Word<'a>,
    pub written_type: TypeExpression<'a>,
}

/// `one_of Name` and its cases (D35, D36).
#[derive(Clone, Debug)]
pub struct OneOfDeclaration<'a> {
    pub name: Word<'a>,
    /// trace: D222. Its type parameters, in `< >` after its name, when it's generic.
    pub type_parameters: Vec<TypeParameter<'a>>,
    pub cases: Vec<CaseDeclaration<'a>>,
    /// Its methods, each a procedure whose first parameter is a value of the `one_of` (D164).
    pub methods: Vec<Procedure<'a>>,
    /// The requirements it says it meets, on its first line (D167).
    pub meets: Vec<Word<'a>>,
}

#[derive(Clone, Debug)]
pub struct CaseDeclaration<'a> {
    pub name: Word<'a>,
    pub fields: Vec<FieldDeclaration<'a>>,
}

/// A new name's or a type's limits, in `[ ]` right after it, as `len.max: 10` (D107, D239).
pub type Settings<'a> = Vec<(Vec<Word<'a>>, Expression<'a>)>;

/// A type as written, by its name, as `List<Text>[len.max: 10]` (D262).
#[derive(Clone, Debug)]
pub struct TypeExpression<'a> {
    pub name: Word<'a>,
    /// What it holds, inside its `< >`, each with its label when there's more than one (D31).
    pub blanks: Vec<(Option<Word<'a>>, TypeExpression<'a>)>,
    /// A number's unit, as `unit: secs`, and then its limits, as `len.max: 10` (D265).
    pub settings: Settings<'a>,
    pub place: Place,
}

/// The `=` or `<-` of a statement: `=` says what a name is for good, and `<-` puts a value into one that can change
/// (D237). Where it stands is found from the line when a message needs it, so a statement stays small (D140).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assign {
    Equals,
    Arrow,
}

pub type Block<'a> = Vec<Statement<'a>>;

#[derive(Clone, Debug)]
pub struct Statement<'a> {
    pub kind: StatementKind<'a>,
    pub place: Place,
}

/// The word in front of a new name (D2, D3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    None,
    Mut,
    Unused,
}

#[derive(Clone, Debug)]
pub enum StatementKind<'a> {
    /// `name = value`, `unused name = value` and `mut name <- value`, which make a name, with any limits right after
    /// it, as `mut hp[min: 0] <- 30`; and `name <- value`, which changes one (D2, D3, D237, D239).
    Name {
        marker: Marker,
        name: Word<'a>,
        limits: Option<Box<Settings<'a>>>,
        assign: Assign,
        value: Expression<'a>,
        /// The `\\` note after the line, giving the name's type, and where it is (D208).
        type_note: Option<Box<(String, Place)>>,
    },
    /// `goblin'hp <- value` or `bag[pos: 1] <- value`: changing part of a name's value (D27, D32, D237, Unio D80).
    Change {
        place: Expression<'a>,
        assign: Assign,
        value: Expression<'a>,
    },
    /// A call standing alone.
    Expression(Expression<'a>),
    If {
        branches: Vec<(Expression<'a>, Block<'a>)>,
        otherwise: Option<Block<'a>>,
    },
    While {
        condition: Expression<'a>,
        body: Block<'a>,
    },
    /// `for i from 1 to 3`, counting (D172).
    For {
        counter: Word<'a>,
        /// The counter is marked `unused`: never read, on purpose (D61).
        counter_unused: bool,
        from: Expression<'a>,
        end: Expression<'a>,
        /// `to` includes the end; `before` stops short of it.
        inclusive: bool,
        step: Option<Expression<'a>>,
        body: Block<'a>,
    },
    ForEach {
        item: Word<'a>,
        /// The item is marked `unused`: never read, on purpose (D61).
        item_unused: bool,
        position: Option<(PositionKind, Word<'a>)>,
        /// The `at` name is marked `unused` (D86).
        position_unused: bool,
        source: Expression<'a>,
        body: Block<'a>,
    },
    Match {
        subject: Expression<'a>,
        cases: Vec<MatchCase<'a>>,
    },
    /// `break`, or `break name`, leaving the loop that makes that name (D283).
    Break(Option<Word<'a>>),
    Return(Option<Expression<'a>>),
    Fail(Word<'a>),
    /// `instead value`, ending an `otherwise` case (Unio D40).
    Use(Expression<'a>),
}

/// What `at …` in a `for_each` gives (D33, Unio D174).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PositionKind {
    Pos,
    Offset,
    Key,
}

/// `case name[values]` in a `match`, and its body (D37).
#[derive(Clone, Debug)]
pub struct MatchCase<'a> {
    pub name: Word<'a>,
    pub values: Vec<Word<'a>>,
    pub body: Block<'a>,
}

/// `case failure` in an `otherwise`, and its body (Unio D40).
#[derive(Clone, Debug)]
pub struct OtherwiseCase<'a> {
    pub failure: Word<'a>,
    pub body: Block<'a>,
}

#[derive(Clone, Debug)]
pub struct Expression<'a> {
    /// A number of its own within the script, for what checking works out about it.
    pub id: u32,
    pub kind: ExpressionKind<'a>,
    pub place: Place,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOperator {
    Negate,
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    /// `**` (D108).
    Power,
    DivFloor,
    DivTrunc,
    RemFloor,
    RemTrunc,
    Join,
    Equal,
    NotEqual,
    Less,
    Greater,
    AtLeast,
    AtMost,
    And,
    Or,
}

impl<'a> ExpressionKind<'a> {
    /// A call's callee and arguments.
    #[must_use]
    pub fn as_call(&self) -> Option<(&Expression<'a>, &[Entry<'a>])> {
        match self {
            ExpressionKind::Call { parts } => {
                let (callee, arguments) = parts.split_first()?;
                Some((&callee.value, arguments))
            }
            _ => None,
        }
    }
}

impl BinaryOperator {
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            BinaryOperator::Add => "+",
            BinaryOperator::Subtract => "-",
            BinaryOperator::Multiply => "*",
            BinaryOperator::Divide => "/",
            BinaryOperator::Power => "**",
            BinaryOperator::DivFloor => "div.floor",
            BinaryOperator::DivTrunc => "div.trunc",
            BinaryOperator::RemFloor => "rem.floor",
            BinaryOperator::RemTrunc => "rem.trunc",
            BinaryOperator::Join => "&",
            BinaryOperator::Equal => "eq",
            BinaryOperator::NotEqual => "not_eq",
            BinaryOperator::Less => "<",
            BinaryOperator::Greater => ">",
            BinaryOperator::AtLeast => "at_least",
            BinaryOperator::AtMost => "at_most",
            BinaryOperator::And => "and",
            BinaryOperator::Or => "or",
        }
    }

    #[must_use]
    pub fn is_comparison(self) -> bool {
        matches!(
            self,
            BinaryOperator::Equal
                | BinaryOperator::NotEqual
                | BinaryOperator::Less
                | BinaryOperator::Greater
                | BinaryOperator::AtLeast
                | BinaryOperator::AtMost
        )
    }

    #[must_use]
    pub fn is_maths(self) -> bool {
        matches!(
            self,
            BinaryOperator::Add
                | BinaryOperator::Subtract
                | BinaryOperator::Multiply
                | BinaryOperator::Divide
                | BinaryOperator::Power
                | BinaryOperator::DivFloor
                | BinaryOperator::DivTrunc
                | BinaryOperator::RemFloor
                | BinaryOperator::RemTrunc
        )
    }
}

/// One thing between a call's `( )` or inside `[ ]`: a value, with its label when it has one.
#[derive(Clone, Debug)]
pub struct Entry<'a> {
    /// A plain label, as `by` in `by: 10`.
    pub label: Option<Word<'a>>,
    pub value: Expression<'a>,
}

/// A value turned into another type, with the way after `as.` when one's written, as `floor` (D247, D248, D250).
#[derive(Clone, Debug)]
pub struct Conversion<'a> {
    pub value: Expression<'a>,
    pub way: Option<Word<'a>>,
    pub target: TypeExpression<'a>,
}

/// What comes after `??` (Unio D23).
#[derive(Clone, Debug)]
pub enum Fallback<'a> {
    Value(Box<Expression<'a>>),
    Ignore,
    Crash,
    /// A handler, on one line (D98).
    Handler(Box<HandlerUse<'a>>),
}

/// One step of a slide: a procedure, with any arguments beyond the value slid in (Unio D5).
#[derive(Clone, Debug)]
pub struct SlideStep<'a> {
    pub target: Expression<'a>,
    pub arguments: Option<Vec<Entry<'a>>>,
    pub place: Place,
}

#[derive(Clone, Debug)]
pub enum ExpressionKind<'a> {
    /// A number with no point, as its digits (Unio D180).
    Int(&'a str),
    /// A number with a point: its text, and whether `~` was written (Unio D155).
    BinRat {
        text: &'a str,
        approximate: bool,
    },
    /// `exactly 4.99`: a number that must be exact, as its digits (D240).
    Exact(&'a str),
    Bool(bool),
    Text(&'a str),
    Name(&'a str),
    /// `_`, the current value of what a `<-` changes (D147, D237).
    Current,
    /// A capitalised word standing as a value's start, as `Event` in `Event.idle`.
    TypeName(Word<'a>),
    /// `receiver'name`, a `part`: a field or a fact; or `receiver.name`, a narrowing or a case (D263).
    Member {
        receiver: Box<Expression<'a>>,
        part: bool,
        name: Word<'a>,
    },
    /// `callee(arguments)`: the callee first, with no label, then the arguments, in one list so a call is one
    /// allocation (D140). Read with [`ExpressionKind::as_call`].
    Call {
        parts: Vec<Entry<'a>>,
    },
    /// `receiver[entries]`, reaching an item, or `Type{entries}`, building a record or a case (D228, D231).
    Bracketed {
        receiver: Box<Expression<'a>>,
        entries: Vec<Entry<'a>>,
    },
    /// A number written with its unit, as `2 secs` (D112).
    Measured {
        number: Box<Expression<'a>>,
        unit: Box<UnitWritten<'a>>,
    },
    /// A unit standing alone, as a type's own (D112).
    Unit(Box<UnitWritten<'a>>),
    /// `value as Int`, or `value as.floor Int` with the way after the dot: a value turned into another type (D248,
    /// D250, D262).
    As(Box<Conversion<'a>>),
    /// `value to unit`: the plain number a value is when measured in a unit of its group (D122).
    MeasureTo {
        value: Box<Expression<'a>>,
        unit: Box<UnitWritten<'a>>,
    },
    /// `{a, b, c}` (Unio D75); empty for `{}`.
    List(Vec<Expression<'a>>),
    /// `{key: value, …}` (D32), and `{all: value}` (Unio D169), which checking tells apart.
    Pairs(Vec<(Expression<'a>, Expression<'a>)>),
    /// `{:}` (D32).
    EmptyDict,
    Unary {
        operator: UnaryOperator,
        operand: Box<Expression<'a>>,
    },
    Binary {
        operator: BinaryOperator,
        left: Box<Expression<'a>>,
        right: Box<Expression<'a>>,
        operator_place: Place,
    },
    /// `( … )`: grouping in maths (Unio D165).
    Group(Box<Expression<'a>>),
    /// `call?` (Unio D23).
    Try(Box<Expression<'a>>),
    /// `call ?? fallback` (Unio D23).
    Handled {
        call: Box<Expression<'a>>,
        fallback: Fallback<'a>,
    },
    /// `call otherwise` and its cases (Unio D40).
    Otherwise {
        call: Box<Expression<'a>>,
        cases: Vec<OtherwiseCase<'a>>,
        /// The handlers brought in with `include` (Unio D43).
        includes: Vec<HandlerUse<'a>>,
    },
    /// `start |> step |> step |> step` (Unio D5, D128).
    Slide {
        start: Box<Expression<'a>>,
        steps: Vec<SlideStep<'a>>,
    },
}
