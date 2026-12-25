//! Checking a script at load time: names, `mut` and `unused`, types worked out, failures and pauses worked out, and
//! every refusal (D17). The result is the checked tree the compiler reads.

mod calls;
pub mod cursor;
mod expressions;
mod files;
pub use files::ScriptFile;
mod finish;
mod generics;
pub use generics::lent_places;
mod handlers;
mod names;
mod numbers;
pub mod tree;
pub mod types;
pub(crate) mod units;
pub(crate) use expressions::unit_from_text;

use names::Names;
use std::collections::{HashMap, HashSet};

use crate::decimal::{Exact, Number};
use crate::message::{Message, MessageKind, Place};
use crate::signature::{DoorSignature, HostType, HostUnitGroup};
use crate::syntax::tree as syntax;
use tree::{
    Block, Expression, ExpressionKind, FailureId, Inside, MatchArm, PathStep, Procedure, ProcedureId, Program,
    Statement, StatementKind, Variable, VariableId, VariableKind,
};
use types::{BIN_RAT, BOOL, CaseType, ERROR, INT, LimitKind, NOTHING, OneOfType, RecordType, TEXT, Type, TypeId};

/// The words Lohk provides itself (D11, D22, D107, D109, D114, D118). A script's own names can't take them.
const BUILT_IN_WORDS: [&str; 16] = [
    "sqrt", "be", "newln", "tab", "abs", "min", "max", "clamp", "sin", "cos", "tan", "asin", "acos", "atan2", "pi",
    "lerp",
];

/// The types Lohk provides itself (D16, D32, D38).
const BUILT_IN_TYPES: [&str; 9] = ["Int", "BinRat", "Decimal", "Bool", "Text", "List", "Array", "Dict", "Maybe"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProcedureState {
    Unchecked,
    InProgress,
    Checked,
}

/// How a statement can leave the block it's in (D68).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leaving {
    /// It always leaves: a `return`, a `break`, a `fail`, or an `if` or `match` whose every way does.
    Always,
    /// Some way through an `if` leaves (Unio D9).
    SomeWayOfIf,
    /// Some case of a `match` leaves (D86).
    SomeWayOfMatch,
    /// An `instead`, which ends its case (D80).
    Use,
}

/// Why a spelling can't be taken twice (D71).
const NO_SHADOWING: &str = "one spelling means one thing wherever it's seen.";

/// Why the top level can't hand anything to a caller (D67).
pub(super) const TOP_LEVEL: &str = "the top level runs once, when the script loads, with nobody calling it.";

/// Something a type must allow, checked once the type is worked out (D5).
#[derive(Clone, Debug)]
enum Requirement {
    /// `Int` or `BinRat`: maths and ordering.
    Number,
    /// `Int` or `BinRat`: `<`, `>`, `<=` and `>=`. Ordering two texts isn't decided (D64).
    Ordered,
    /// `Int`, `BinRat`, `Bool` or `Text`: `eq` and `not_eq` (D64).
    Comparable,
    /// What `as` turns into text: anything that isn't text already (D100, D247).
    Textable,
    /// Has the field or fact `name`, of type `result` (D27, Unio D79).
    Member { name: String, result: TypeId },
    /// Reached with `pos:` or `offset:`, giving `item` (Unio D75).
    Indexable { item: TypeId },
    /// Gone through by `for_each`, giving `item` (D33, Unio D171).
    Iterable { item: TypeId },
    /// Changed at `pos:` or `offset:`, giving `item`: a list or an array (D62). The purpose names what's changed, as
    /// "`grid`", for the refusal.
    ChangedItem { item: TypeId },
}

#[derive(Clone, Debug)]
struct Pending {
    subject: TypeId,
    requirement: Requirement,
    place: Place,
    /// What the value is for, as "`+` adds numbers", for the refusal.
    purpose: String,
}

/// trace: D237. A name made with the wrong one of `=` and `<-`: where its message is, and what decides its fix once the
/// whole script is checked, whether the name is ever changed.
#[derive(Clone, Debug)]
struct WrongMaking {
    name: Place,
    variable: VariableId,
}

/// The names a loop's line makes: its counter or item, and the one after `at` (D283).
type LoopNames<'a> = [Option<&'a str>; 2];

#[derive(Default)]
struct Context<'a> {
    procedure: Option<ProcedureId>,
    scopes: Vec<Names<'a, VariableId>>,
    /// Emptied scope tables, for the next scope to use (D140).
    spare_scopes: Vec<Names<'a, VariableId>>,
    /// The loops around what's being checked, innermost last, each with the names its line makes (D283).
    loops: Vec<LoopNames<'a>>,
    /// How many of `loops` are around the call a handler's cases are used at, whose names those cases don't see.
    loops_outside: usize,
    /// The names being gone through by a `for_each`, which can't change inside it (Unio D173).
    iterating: Vec<VariableId>,
    /// Whether a `return` with a value, or one without, has been seen.
    returned_value: Option<bool>,
    /// The type an `instead` must give, innermost `otherwise` last.
    use_types: Vec<TypeId>,
}

impl<'a> Context<'a> {
    /// The context with nothing in it, keeping its lists' room for the next procedure (D140).
    fn emptied(mut self) -> Self {
        self.procedure = None;
        self.scopes.clear();
        self.loops.clear();
        self.loops_outside = 0;
        self.iterating.clear();
        self.returned_value = None;
        self.use_types.clear();
        self
    }

    /// An empty table for a new scope, one kept from an earlier scope when there is one.
    fn spare_scope(&mut self) -> Names<'a, VariableId> {
        self.spare_scopes.pop().unwrap_or_default()
    }

    /// Opens a scope, with a table kept from an earlier one when there is one.
    #[cold]
    fn open_scope(&mut self) {
        let scope = self.spare_scope();
        self.scopes.push(scope);
    }

    /// A scope's table, emptied and kept for the next scope.
    fn keep_scope(&mut self, scope: Names<'a, VariableId>) {
        if self.spare_scopes.len() < SPARE_LIMIT {
            self.spare_scopes.push(keep_names(scope));
        }
    }
}

pub(crate) struct Checker<'a> {
    doors: &'a [DoorSignature],
    /// The records and `one_of`s the host opens, used with nothing declared (D85).
    host_types: &'a [HostType],
    /// The unit groups the host declares (D111, D123).
    host_units: &'a [HostUnitGroup],
    /// Top-level names made with no `mut` from a value written out plainly, which are known while loading (D103,
    /// D104), and the top-level names made with `mut`, which aren't.
    // Names are the script's own, borrowed, as keys too (D140).
    plain_names: Names<'a, files::Plain<'a>>,
    changing_names: Names<'a, ()>,
    /// The handler groups, by name (D110).
    handler_groups: Names<'a, files::GroupIn<'a>>,
    /// The handlers whose cases are being checked where they're used, so that one can't use itself.
    handlers_in_use: Vec<String>,
    /// Each procedure a handler group lists in its `handles`, whatever the files that use them call it (D259, D276).
    handled: Vec<(&'a syntax::HandlerGroup<'a>, ProcedureId)>,
    /// Their names.
    host_type_names: Names<'a, ()>,
    /// The `\\` type notes written so far, each with its name and where it is, checked at the end (D208).
    type_notes: Vec<(VariableId, String, Place)>,
    /// The script's files, the ones a file uses before it, and the one the host loads last (D277, D280).
    files: &'a [ScriptFile<'a>],
    /// The file being checked, whose names the tables here hold, and the other files' tables, and what each file makes. A
    /// script in one file leaves these empty.
    file: usize,
    file_names: Vec<files::FileNames<'a>>,
    made_names: Vec<files::MadeNames<'a>>,
    /// Which file each procedure is in.
    procedure_files: Vec<usize>,
    /// What this file takes out of others, by its name here (D276).
    taken: Names<'a, files::TakenFrom<'a>>,
    /// The unit groups and requirements this file sees, by their names here, in a script in several files; a script in one
    /// sees every one. And the prefixes it has, by their groups (D273).
    unit_groups: Vec<(std::borrow::Cow<'a, str>, u16)>,
    requirements: Vec<(&'a str, u32)>,
    prefixes: Vec<(&'a str, Vec<(String, types::Size)>)>,
    /// How deep the plain value being worked out is in top-level names, each standing for its own value (D104).
    plain_depth: u32,
    messages: Vec<Message>,
    /// Each record's `defaults` line, by the record's number, and the file it's in (D282).
    record_defaults: HashMap<u32, (&'a syntax::RecordDeclaration<'a>, usize)>,
    /// The defaults being worked out, each a record's number and a field, so one that needs itself is found.
    defaults_open: Vec<(u32, &'a str)>,
    /// The `.` and `'` already refused for being the other one, each refused once (D263).
    marks_refused: Vec<Place>,
    program: Program,
    procedure_syntax: Vec<&'a syntax::Procedure<'a>>,
    procedure_state: Vec<ProcedureState>,
    procedure_names: names::NameTable<std::borrow::Cow<'a, str>, ProcedureId>,
    /// The first word of every procedure and door, for telling an unknown narrowing from an unknown word.
    words: Names<'a, ()>,
    record_names: Names<'a, u32>,
    one_of_names: Names<'a, u32>,
    failure_ids: HashMap<std::borrow::Cow<'static, str>, FailureId>,
    /// The top level's own names, known before they're made so that procedures can use them (D4).
    globals: Names<'a, VariableId>,
    made: HashSet<VariableId>,
    context: Context<'a>,
    pending: Vec<Pending>,
    demand_depth: u32,
    /// The names made with `mut` and `=`, whose fix waits until every change is known (D237).
    wrong_makings: Vec<WrongMaking>,
    /// Procedures' contexts, emptied, for the next procedure checked to reuse (D140).
    spare_contexts: Vec<Context<'a>>,
    /// What `_` reads while the value of an `=` that changes something is checked: the changed name, or its part
    /// read through what the change has already worked out (D147). Nothing while no change is being checked.
    current: Option<Expression>,
    top_level_position: usize,
    /// Each procedure's written failures, to compare with what its body does (D44).
    written_failures: Vec<Option<Vec<syntax::Word<'a>>>>,
    /// The first place of each top-level name that isn't decided for use before it's made.
    reported_early_use: HashSet<VariableId>,
    /// The top-level line being checked, for saying which line reached a procedure (D67).
    top_level_line: Option<Place>,
    /// Set once the top level and every procedure have been checked.
    every_procedure_checked: bool,
    /// How many slides are being checked as nested calls, which Unio D128's refusal of nested calls leaves alone.
    slide_depth: u32,
    /// The calls already judged as part of a chain (Unio D128), by their expressions' numbers.
    judged_chains: HashSet<u32>,
    /// The type parameters of the generic procedure whose first line is being read (D161).
    header_parameters: Vec<TypeId>,
    /// Each type's methods, by the type and the method's own name (D164).
    methods: Vec<((TypeId, String), ProcedureId)>,
    /// The type whose method is being declared, and its name (D164).
    method_owner: Option<(TypeId, &'a str)>,
    /// The requirement whose method's first line is being read, and its name (D168).
    requirement_owner: Option<(u32, &'a str)>,
    /// Each requirement's methods, by the requirement's number and the method's name (D168).
    requirement_methods: Vec<((u32, String), ProcedureId)>,
    /// trace: D194. Where an editor's cursor is, once the checker has met it.
    cursor: Option<cursor::CursorPlace>,
    /// The labels a call still has to give, when the cursor starts one of its arguments (D41, D194).
    cursor_labels: Option<Vec<String>>,
    /// The call whose argument the cursor is, and which parameter it is (D194).
    cursor_call: Option<(String, usize)>,
}

/// Checks a script against the doors its host opened.
///
/// # Errors
///
/// Returns every message, when the script is refused or uses something not designed or not built yet.
pub fn check(
    script: &syntax::Script,
    doors: &[DoorSignature],
    host_types: &[HostType],
    host_units: &[HostUnitGroup],
) -> Result<Program, Vec<Message>> {
    passed(inspect(script, doors, host_types, host_units))
}

/// The checked program, or every message when it was refused.
fn passed(mut inspected: Inspection) -> Result<Program, Vec<Message>> {
    // trace: D236. A name never used, or never changed, is only sure once nothing else is refused, so those wait.
    if inspected.messages.iter().any(|message| message.concern != crate::message::Concern::NotUsedYet) {
        inspected.messages.retain(|message| message.concern != crate::message::Concern::NotUsedYet);
    }
    if inspected.messages.is_empty() { Ok(inspected.program) } else { Err(inspected.messages) }
}

/// Checks a script in several files, as [`check`] does a script in one.
///
/// # Errors
///
/// As [`check`].
pub fn check_files(
    files: &[ScriptFile],
    doors: &[DoorSignature],
    host_types: &[HostType],
    host_units: &[HostUnitGroup],
) -> Result<Program, Vec<Message>> {
    passed(inspect_files(files, doors, host_types, host_units))
}

/// What checking a script found, for an editor (D194, D195, D199): every message, and the checked program as far as
/// it got, with every name, its type and its place, even when the script is refused.
#[derive(Debug, Default)]
pub struct Inspection {
    /// Every message, refusals first, in the script's order.
    pub messages: Vec<Message>,
    pub program: Program,
    /// For a script read with an editor's cursor in it ([`crate::syntax::parser::parse_for_cursor`]): what can
    /// stand where the cursor is (D194).
    pub cursor: Option<cursor::CursorPlace>,
}

/// Checks a script as [`check`] does, keeping the checked program whether or not it's refused, for an editor: the
/// language server works from the same checking as a run, so the two never disagree (D196, D199).
#[must_use]
pub fn inspect(
    script: &syntax::Script,
    doors: &[DoorSignature],
    host_types: &[HostType],
    host_units: &[HostUnitGroup],
) -> Inspection {
    let file = ScriptFile { tree: script, name: String::new(), used: Vec::new(), taken_from: false };
    inspect_files(std::slice::from_ref(&file), doors, host_types, host_units)
}

/// trace: D277, D280. Checks a script in several files as [`inspect`] does a script in one: the files each one uses come
/// before it, and the one the host loads is last.
#[must_use]
pub fn inspect_files(
    files: &[ScriptFile],
    doors: &[DoorSignature],
    host_types: &[HostType],
    host_units: &[HostUnitGroup],
) -> Inspection {
    let mut spare = SPARE_TABLES.with(|spare| std::mem::take(&mut *spare.borrow_mut()));
    let mut checker = Checker {
        doors,
        host_types,
        host_units,
        host_type_names: Names::default(),
        type_notes: Vec::new(),
        plain_names: Names::default(),
        changing_names: Names::default(),
        handler_groups: Names::default(),
        handlers_in_use: Vec::new(),
        handled: Vec::new(),
        files,
        file: 0,
        file_names: Vec::new(),
        made_names: Vec::new(),
        procedure_files: Vec::new(),
        taken: Names::default(),
        unit_groups: Vec::new(),
        requirements: Vec::new(),
        prefixes: Vec::new(),
        plain_depth: 0,
        messages: Vec::new(),
        record_defaults: HashMap::new(),
        defaults_open: Vec::new(),
        marks_refused: Vec::new(),
        program: Program {
            types: types::TypeTable::new(),
            failure_names: Vec::with_capacity(12),
            ..Program::default()
        },
        procedure_syntax: Vec::new(),
        procedure_state: Vec::new(),
        procedure_names: names::NameTable::default(),
        words: Names::default(),
        record_names: Names::default(),
        one_of_names: Names::default(),
        // Room for Lohk's own failures and a few of the script's, so they don't grow one at a time.
        failure_ids: HashMap::new(),
        globals: Names::default(),
        made: std::mem::take(&mut spare.made),
        context: Context::default(),
        pending: Vec::new(),
        demand_depth: 0,
        wrong_makings: Vec::new(),
        spare_contexts: Vec::new(),
        current: None,
        top_level_position: 0,
        written_failures: Vec::new(),
        reported_early_use: HashSet::new(),
        top_level_line: None,
        every_procedure_checked: false,
        slide_depth: 0,
        judged_chains: HashSet::new(),
        header_parameters: Vec::new(),
        methods: Vec::new(),
        method_owner: None,
        requirement_owner: None,
        requirement_methods: Vec::new(),
        cursor: None,
        cursor_labels: None,
        cursor_call: None,
    };
    checker.run();
    // The tables are emptied and kept for the next script this thread checks, when they're not too big to keep.
    spare.made = keep_set(std::mem::take(&mut checker.made));
    SPARE_TABLES.with(|kept| *kept.borrow_mut() = spare);
    // Refusals first, in the script's order; one mistake's knock-on stops are still shown (Unio D54).
    let mut messages = std::mem::take(&mut checker.messages);
    messages
        .sort_by_key(|message| (checker.file_of_line(message.place.line), message.place.line, message.place.column));
    messages.dedup();
    // trace: D194. A line holding only the cursor where only a block's closers can stand.
    let cursor = checker.cursor.take().or_else(|| {
        files.last()?.tree.cursor_closers.clone().map(|words| cursor::CursorPlace {
            kind: cursor::CursorKind::Words(words),
            wanted: None,
            names: Vec::new(),
            call: None,
        })
    });
    Inspection { messages, program: checker.program, cursor }
}

/// The failures Lohk's own operations give (D32, D73, D101, D126, Unio D95).
pub(crate) const BUILT_IN_FAILURES: [&str; 6] =
    ["missing", "not_an_int", "full", "not_a_bool", "too_big", "not_a_number"];

/// How many failures' names are found by looking down their list, before a table is made for finding them.
const FEW_FAILURES: usize = 32;

/// A failure's number by its name: while there are few, by looking down their list, which is quicker than a table;
/// past that, through the table, so a script with many can't make finding one slow (D140).
fn find_failure(
    names: &[std::borrow::Cow<'static, str>],
    table: &HashMap<std::borrow::Cow<'static, str>, FailureId>,
    name: &str,
) -> Option<FailureId> {
    if names.len() <= FEW_FAILURES {
        let position = names.iter().position(|known| known == name)?;
        u16::try_from(position + 1).ok().map(FailureId)
    } else {
        table.get(name).copied()
    }
}

/// How many top-level variables a plain value may be made of, one inside another: past it, working one out could take more
/// of the host's stack than it has (Building rule 1).
const DEEPEST_PLAIN: u32 = 64;

/// The most entries a table may have room for and still be kept for the next script, and the most scope tables kept.
const SPARE_LIMIT: usize = 64;

/// The checker's tables, emptied and kept between scripts checked on one thread, so checking one doesn't make and
/// free them all again (D140).
#[derive(Default)]
struct SpareTables {
    made: HashSet<VariableId>,
}

thread_local! {
    static SPARE_TABLES: std::cell::RefCell<SpareTables> = std::cell::RefCell::default();
}

/// A table of names emptied for keeping, or a new one in its place when it grew too big to keep.
/// A dotted name's first word, as `walk` of `walk.to`, found with a plain look at its bytes (D140).
fn first_word(name: &str) -> &str {
    let end = name.bytes().position(|byte| byte == b'.').unwrap_or(name.len());
    name.get(..end).unwrap_or(name)
}

fn keep_names<V>(mut names: Names<'_, V>) -> Names<'_, V> {
    if names.capacity() > SPARE_LIMIT {
        return Names::default();
    }
    names.clear();
    names
}

fn keep_set<K>(mut set: HashSet<K>) -> HashSet<K> {
    if set.capacity() > SPARE_LIMIT {
        return HashSet::new();
    }
    set.clear();
    set
}

impl<'a> Checker<'a> {
    // ---- messages ----

    #[cold]
    fn refuse(&mut self, place: Place, what: impl Into<String>) {
        self.messages.push(Message::refused(place, what));
    }

    #[cold]
    fn refuse_why(&mut self, place: Place, what: impl Into<String>, why: &str) {
        self.messages.push(Message::refused(place, what).with_why(why));
    }

    #[cold]
    fn not_designed(&mut self, place: Place, what: impl AsRef<str>) {
        self.messages.push(Message::not_designed_yet(place, what));
    }

    #[cold]
    fn not_built(&mut self, place: Place, what: impl AsRef<str>) {
        self.messages.push(Message::not_built_yet(place, what));
    }

    fn has_refusals(&self) -> bool {
        self.messages.iter().any(|message| message.kind == MessageKind::Refused)
    }

    fn error(place: Place) -> Expression {
        Expression { kind: ExpressionKind::Error, type_id: ERROR, place }
    }

    fn describe(&self, type_id: TypeId) -> String {
        self.program.types.describe(type_id)
    }

    // ---- the whole script ----

    fn run(&mut self) {
        self.declare_host_types();
        self.declare_host_units();
        let files = self.files;
        let several = self.in_several_files();
        if several || files.iter().any(|file| file.taken_from) {
            self.open_files();
        }
        for (index, file) in files.iter().enumerate() {
            self.enter(index);
            if several {
                self.take_out();
            }
            self.declare_file(file.tree);
        }
        let mut top_level = Vec::new();
        let mut scopes = Vec::with_capacity(files.len());
        for (index, file) in files.iter().enumerate() {
            self.enter(index);
            if several {
                let taken = self.taken_variables();
                self.context.scopes.push(taken);
            }
            self.context.open_scope();
            self.top_level(file.tree, &mut top_level);
            if several {
                scopes.push(self.context.scopes.pop().unwrap_or_default());
                self.context.scopes.clear();
            }
        }
        // Procedures the top level never calls are still checked: the host may call them (D4).
        for index in 0..self.procedure_state.len() {
            self.ensure_checked(ProcedureId(u32::try_from(index).unwrap_or(u32::MAX)));
        }
        self.every_procedure_checked = true;
        self.solve();
        self.check_type_notes();
        self.fix_wrong_makings();
        if several {
            for (index, scope) in scopes.iter().enumerate() {
                self.enter(index);
                self.check_unused_at_top(scope);
            }
        } else {
            let scope = self.context.scopes.pop().unwrap_or_default();
            self.check_unused_at_top(&scope);
            self.context.keep_scope(scope);
        }
        self.program.top_level = top_level;
        self.program.callable = self.callable();
        if several {
            self.program.lines_before = files.iter().map(|file| file.tree.lines_before).collect();
        }
        if self.messages.is_empty() {
            self.finish();
        }
        // trace: D161
        if self.messages.is_empty()
            && let Err(found) = generics::make_instances(&mut self.program)
        {
            self.messages.extend(found);
        }
    }

    /// Everything one file's top level declares, before any of it is checked, so a line can use what's made further down.
    fn declare_file(&mut self, script: &'a syntax::Script<'a>) {
        self.collect_plain_names(script);
        self.declare_globals(script);
        self.declare_unit_groups(script);
        self.declare_types(script);
        self.declare_record_defaults(script);
        self.declare_requirements(script);
        self.declare_procedures(script);
        self.declare_handler_groups(script);
    }

    /// One file's top level, statement by statement, onto the ones of the files that run before it (D280).
    fn top_level(&mut self, script: &'a syntax::Script<'a>, top_level: &mut Block) {
        let mut left: Option<(Place, Leaving)> = None;
        for item in &script.items {
            if let syntax::Item::Statement(statement) = item {
                if let Some((place, leaving)) = left.take() {
                    self.refuse_after_leaving(statement.place, place, leaving);
                }
                self.top_level_line = Some(statement.place);
                if let Some(checked) = self.statement(statement) {
                    left = Self::leaving(&checked).map(|leaving| (checked.place, leaving));
                    top_level.push(checked);
                }
                self.top_level_line = None;
                self.top_level_position += 1;
            }
        }
    }

    /// trace: D2, D135, D278. A file's own top-level names never used or never changed. One that another file can take out
    /// isn't refused for never being read here.
    fn check_unused_at_top(&mut self, scope: &Names<'a, VariableId>) {
        if self.this_file().is_some_and(|file| file.taken_from) {
            let own = self.made_names.get(self.file).map_or_else(Vec::new, |made| {
                made.iter().filter(|(_, (_, private))| !private).map(|(name, _)| *name).collect::<Vec<_>>()
            });
            for name in own {
                if let Some(&variable) = scope.get(name) {
                    self.mark_read(variable);
                }
            }
        }
        self.check_unused(scope);
    }

    // ---- declarations ----

    /// trace: D85. The host's records and `one_of`s are there before the script's own, named as the host names them.
    fn declare_host_types(&mut self) {
        for host in self.host_types {
            match host {
                HostType::Record { name, .. } => {
                    let index = u32::try_from(self.program.types.records.len()).unwrap_or(u32::MAX);
                    self.program.types.records.push(RecordType {
                        name: name.clone(),
                        fields: Vec::new(),
                        generic: None,
                    });
                    self.record_names.insert(name.as_str(), index);
                }
                HostType::OneOf { name, .. } => {
                    let index = u32::try_from(self.program.types.one_ofs.len()).unwrap_or(u32::MAX);
                    self.program.types.one_ofs.push(OneOfType { name: name.clone(), cases: Vec::new(), generic: None });
                    self.one_of_names.insert(name.as_str(), index);
                }
                _ => continue,
            }
            if let HostType::Record { name, .. } | HostType::OneOf { name, .. } = host {
                self.host_type_names.add(name.as_str());
            }
        }
        for host in self.host_types {
            match host {
                HostType::Record { name, fields } => {
                    let fields: Vec<(String, TypeId)> =
                        fields.iter().map(|(field, inner)| (field.clone(), self.host_type(inner))).collect();
                    if let Some(&index) = self.record_names.get(name.as_str())
                        && let Some(record) = self.program.types.records.get_mut(index as usize)
                    {
                        record.fields = fields;
                    }
                }
                HostType::OneOf { name, cases } => {
                    let cases: Vec<CaseType> = cases
                        .iter()
                        .map(|(case, fields)| CaseType {
                            name: case.clone(),
                            fields: fields
                                .iter()
                                .map(|(field, inner)| (field.clone(), self.host_type(inner)))
                                .collect(),
                        })
                        .collect();
                    if let Some(&index) = self.one_of_names.get(name.as_str())
                        && let Some(one_of) = self.program.types.one_ofs.get_mut(index as usize)
                    {
                        one_of.cases = cases;
                    }
                }
                _ => {}
            }
        }
    }

    fn declare_types(&mut self, script: &'a syntax::Script<'a>) {
        let mut records = Vec::new();
        let mut one_ofs = Vec::new();
        for item in &script.items {
            let name = match item {
                syntax::Item::Record(record) => &record.name,
                syntax::Item::OneOf(one_of) => &one_of.name,
                _ => continue,
            };
            if self.host_type_names.contains(name.text) {
                // trace: D71, D85
                self.refuse_why(
                    name.place,
                    format!("`{}` is one of the host's types, so the script can't declare it", name.text),
                    "the host opens its own types for a script, which uses them by name, as it uses a door.",
                );
                continue;
            }
            if BUILT_IN_TYPES.contains(&name.text) {
                self.refuse_why(
                    name.place,
                    format!("`{}` is one of Lohk's own types, so a script can't declare it", name.text),
                    "each type has one meaning.",
                );
                continue;
            }
            if self.record_names.contains_key(name.text) || self.one_of_names.contains_key(name.text) {
                self.refuse_why(
                    name.place,
                    format!("the type `{}` is declared twice", name.text),
                    "each type is declared once.",
                );
                continue;
            }
            match item {
                syntax::Item::Record(record) => {
                    let index = u32::try_from(self.program.types.records.len()).unwrap_or(u32::MAX);
                    self.program.types.records.push(RecordType {
                        name: name.text.to_owned(),
                        fields: Vec::new(),
                        generic: None,
                    });
                    self.program.type_lines.push((true, index, name.place.line));
                    self.record_names.insert(name.text, index);
                    records.push((index, record));
                }
                syntax::Item::OneOf(one_of) => {
                    let index = u32::try_from(self.program.types.one_ofs.len()).unwrap_or(u32::MAX);
                    self.program.types.one_ofs.push(OneOfType {
                        name: name.text.to_owned(),
                        cases: Vec::new(),
                        generic: None,
                    });
                    self.program.type_lines.push((false, index, name.place.line));
                    self.one_of_names.insert(name.text, index);
                    one_ofs.push((index, one_of));
                }
                _ => {}
            }
        }
        let parameters_of = self.declare_generic_types(&records, &one_ofs);
        for (index, record) in records {
            // trace: D72. A record can hold a record: it's one bigger value.
            self.header_parameters = parameters_of.get(&(false, index)).cloned().unwrap_or_default();
            let fields = self.declare_fields(&record.fields);
            self.header_parameters.clear();
            if let Some(slot) = self.program.types.records.get_mut(index as usize) {
                slot.fields = fields;
            }
        }
        for (index, one_of) in one_ofs {
            self.header_parameters = parameters_of.get(&(true, index)).cloned().unwrap_or_default();
            let mut cases: Vec<CaseType> = Vec::new();
            for case in &one_of.cases {
                if cases.iter().any(|earlier| earlier.name == case.name.text) {
                    self.refuse_why(
                        case.name.place,
                        format!("the case `{}` is listed twice", case.name.text),
                        "each case is listed once.",
                    );
                    continue;
                }
                let fields = self.declare_fields(&case.fields);
                cases.push(CaseType { name: case.name.text.to_owned(), fields });
            }
            if cases.is_empty() {
                // trace: D93
                self.refuse_why(
                    one_of.name.place,
                    format!("`{}` has no cases, so no value of it could exist", one_of.name.text),
                    "a `one_of`'s value is exactly one of its cases, listed one per line.",
                );
            }
            self.header_parameters.clear();
            if let Some(slot) = self.program.types.one_ofs.get_mut(index as usize) {
                slot.cases = cases;
            }
        }
        self.refuse_types_holding_themselves(script);
    }

    /// trace: D222. Each generic type's type parameters, declared before any type's fields, which may fill it in.
    #[allow(clippy::type_complexity)] // each record's and `one_of`s number with its declaration, as `declare_types` lists them
    fn declare_generic_types(
        &mut self,
        records: &[(u32, &'a syntax::RecordDeclaration<'a>)],
        one_ofs: &[(u32, &'a syntax::OneOfDeclaration<'a>)],
    ) -> HashMap<(bool, u32), Vec<TypeId>> {
        let mut parameters_of: HashMap<(bool, u32), Vec<TypeId>> = HashMap::new();
        for (one_of, index, declared) in records
            .iter()
            .map(|(index, record)| (false, *index, &record.type_parameters))
            .chain(one_ofs.iter().map(|(index, one_of)| (true, *index, &one_of.type_parameters)))
        {
            if declared.is_empty() {
                continue;
            }
            let mut parameters = Vec::new();
            self.declare_type_parameters(declared, &mut parameters);
            let generic = Some(types::Generic { template: index, args: parameters.clone() });
            if one_of {
                if let Some(slot) = self.program.types.one_ofs.get_mut(index as usize) {
                    slot.generic = generic;
                }
            } else if let Some(slot) = self.program.types.records.get_mut(index as usize) {
                slot.generic = generic;
            }
            parameters_of.insert((one_of, index), parameters);
        }
        parameters_of
    }

    /// trace: D282. Each record's `defaults` line: plain values, by a procedure's rules (D42, D104), each for a field of the
    /// record. They're checked here once, and worked out again where a record is made without them, so each made has its own.
    fn declare_record_defaults(&mut self, script: &'a syntax::Script<'a>) {
        for item in &script.items {
            let syntax::Item::Record(record) = item else { continue };
            if record.defaults.is_empty() {
                continue;
            }
            let name = record.name.text;
            let Some(&index) = self.record_names.get(name) else { continue };
            self.record_defaults.insert(index, (record, self.file));
            let known = self.program.types.records.get(index as usize).cloned();
            let Some(known) = known else { continue };
            for (position, default) in record.defaults.iter().enumerate() {
                let field = default.label.text;
                if record.defaults.iter().take(position).any(|earlier| earlier.label.text == field) {
                    self.refuse(default.label.place, format!("`{field}` has two defaults"));
                    continue;
                }
                let Some((_, field_type)) = known.fields.iter().find(|(known, _)| known == field) else {
                    self.refuse(default.label.place, format!("`{field}` isn't one of `{name}`'s fields"));
                    continue;
                };
                self.field_default(index, field, *field_type, None);
            }
        }
    }

    /// trace: D282. What a record's field takes where it's left out, at `place` when the record is made there; nothing where
    /// it has no default.
    #[cold]
    fn field_default(&mut self, record: u32, field: &str, wanted: TypeId, place: Option<Place>) -> Option<Expression> {
        let &(declared, file) = self.record_defaults.get(&record)?;
        let default = declared.defaults.iter().find(|default| default.label.text == field)?;
        let field = default.label.text;
        if self.defaults_open.contains(&(record, field)) {
            self.refuse_why(
                default.value.place,
                format!("the default of `{}`'s `{field}` needs itself, so it would never end", declared.name.text),
                "a default that makes the same record gives that field in it.",
            );
            return Some(Self::error(default.value.place));
        }
        self.defaults_open.push((record, field));
        let from = self.enter(file);
        let value = self.plain_value(&default.value, wanted);
        self.enter(from);
        self.defaults_open.pop();
        let Some(mut value) = value else { return Some(Self::error(default.value.place)) };
        if place.is_none() {
            self.expect(&value, wanted, &format!("`{field}`"));
        }
        value = self.land(value, wanted);
        value.place = place.unwrap_or(value.place);
        Some(value)
    }

    fn declare_fields(&mut self, declarations: &[syntax::FieldDeclaration<'a>]) -> Vec<(String, TypeId)> {
        let mut fields: Vec<(String, TypeId)> = Vec::new();
        for declaration in declarations {
            if fields.iter().any(|(name, _)| *name == declaration.name.text) {
                self.refuse_why(
                    declaration.name.place,
                    format!("the field `{}` is listed twice", declaration.name.text),
                    "each field is listed once.",
                );
                continue;
            }
            let type_id = self.written_type(&declaration.written_type);
            fields.push((declaration.name.text.to_owned(), type_id));
        }
        fields
    }

    /// Whether a value of a type can end, given which records and `one_of`s are known to: a `List`, a `Dict` and a
    /// `Maybe` can be empty, and a plain value holds nothing more (D72).
    fn type_can_end(&self, type_id: TypeId, records: &[bool], one_ofs: &[bool]) -> bool {
        match self.program.types.get(self.program.types.resolve(type_id)) {
            Type::Record(record) => records.get(*record as usize).copied().unwrap_or(true),
            Type::OneOf(one_of) => one_ofs.get(*one_of as usize).copied().unwrap_or(true),
            Type::Array { item, length } => *length == 0 || self.type_can_end(*item, records, one_ofs),
            _ => true,
        }
    }

    /// trace: D72. A type can hold itself where a value can end: through a `one_of` case beside one that ends, or
    /// through a `List`, a `Dict` or a `Maybe`. A type whose every value would go on for ever is refused.
    fn refuse_types_holding_themselves(&mut self, script: &syntax::Script<'a>) {
        let mut records = vec![false; self.program.types.records.len()];
        let mut one_ofs = vec![false; self.program.types.one_ofs.len()];
        // What can end is found from the ground up: a type can end once everything it must hold can.
        loop {
            let mut changed = false;
            for (index, record) in self.program.types.records.iter().enumerate() {
                let ends = record.fields.iter().all(|(_, field)| self.type_can_end(*field, &records, &one_ofs));
                if ends && records.get(index) == Some(&false) {
                    if let Some(slot) = records.get_mut(index) {
                        *slot = true;
                    }
                    changed = true;
                }
            }
            for (index, one_of) in self.program.types.one_ofs.iter().enumerate() {
                let ends = one_of
                    .cases
                    .iter()
                    .any(|case| case.fields.iter().all(|(_, field)| self.type_can_end(*field, &records, &one_ofs)));
                if ends && one_ofs.get(index) == Some(&false) {
                    if let Some(slot) = one_ofs.get_mut(index) {
                        *slot = true;
                    }
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let why = "a type can hold itself only where a value can end: in a `one_of` beside a case that ends, or in a list, pairs or a `Maybe`, as `next Maybe<Node>`.";
        for item in &script.items {
            match item {
                syntax::Item::Record(record) => {
                    let Some(&index) = self.record_names.get(record.name.text) else { continue };
                    if records.get(index as usize) != Some(&false) {
                        continue;
                    }
                    let fields = self
                        .program
                        .types
                        .records
                        .get(index as usize)
                        .map(|record| record.fields.clone())
                        .unwrap_or_default();
                    let endless = fields
                        .iter()
                        .zip(&record.fields)
                        .find(|((_, field), _)| !self.type_can_end(*field, &records, &one_ofs));
                    if let Some(((field, field_type), declaration)) = endless {
                        let found = self.describe(*field_type);
                        self.refuse_why(
                            declaration.written_type.place,
                            format!(
                                "`{}`'s field `{field}` holds {found}, with no way for a value to end",
                                record.name.text
                            ),
                            why,
                        );
                    }
                }
                syntax::Item::OneOf(one_of) => {
                    let Some(&index) = self.one_of_names.get(one_of.name.text) else { continue };
                    if one_ofs.get(index as usize) == Some(&false) {
                        self.refuse_why(
                            one_of.name.place,
                            format!(
                                "every case of `{}` holds more that can't end, so no value of it could end",
                                one_of.name.text
                            ),
                            why,
                        );
                    }
                }
                _ => {}
            }
        }
        // The host's own types are held to the same rule, refused as a script is loaded with them.
        for host in self.host_types {
            let (name, ends) = match host {
                HostType::Record { name, .. } => {
                    (name, self.record_names.get(name.as_str()).and_then(|&index| records.get(index as usize)))
                }
                HostType::OneOf { name, .. } => {
                    (name, self.one_of_names.get(name.as_str()).and_then(|&index| one_ofs.get(index as usize)))
                }
                _ => continue,
            };
            if ends == Some(&false) {
                let mut message = Message::refused(
                    Place::default(),
                    format!("the host's `{name}` holds itself with no way for a value to end"),
                )
                .with_why(why);
                message.file = format!("the host's type `{name}`");
                self.messages.push(message);
            }
        }
    }

    /// A whole number or one with a point with its limits, `min:` and `max:` stopping the script past them and
    /// `min.clamp:` and `max.clamp:` pulling a value back, one of each kind per edge (D107). `place` is what has them.
    #[cold]
    fn ranged_type(&mut self, base: TypeId, settings: &[&Setting<'a>], place: Place) -> TypeId {
        let whole = place;
        let plain =
            self.program.types.measured(base).map_or_else(|| self.program.types.resolve(base), |(plain, _)| plain);
        let kind = match plain {
            INT => LimitKind::Whole,
            BIN_RAT => LimitKind::BinRat,
            // trace: D256
            types::DECIMAL => LimitKind::Exact,
            ERROR => return ERROR,
            _ => {
                let (limit, found) = (limit_name(settings), self.describe(base));
                self.refuse_why(
                    place,
                    format!("this has the limit `{limit}`, but it holds {found}"),
                    "`min:`, `max:`, `min.clamp:` and `max.clamp:` are a number's limits, `len.max:` a list's, and `len:` says how many an array holds.",
                );
                return ERROR;
            }
        };
        let mut limits = types::Limits { min: None, max: None, kind };
        for (path, value) in settings {
            let setting = path.iter().map(|word| word.text).collect::<Vec<_>>().join(".");
            let place = path.first().map_or(whole, |word| word.place);
            let (is_min, clamp) = match setting.as_str() {
                "min" => (true, false),
                "max" => (false, false),
                "min.clamp" => (true, true),
                "max.clamp" => (false, true),
                _ => {
                    self.refuse_why(
                        place,
                        format!("a number has no limit `{setting}`"),
                        "a number's limits are `min:`, `max:`, `min.clamp:` and `max.clamp:`.",
                    );
                    return ERROR;
                }
            };
            let Some(edge) = self.plain_edge(value, kind, clamp) else { return ERROR };
            let slot = if is_min { &mut limits.min } else { &mut limits.max };
            if slot.is_some() {
                let edge = if is_min { "lowest" } else { "highest" };
                self.refuse_why(
                    place,
                    format!("the {edge} edge is written twice"),
                    "each edge is written once, with `min:` or `min.clamp:`, and `max:` or `max.clamp:`.",
                );
                return ERROR;
            }
            *slot = Some(edge);
        }
        if let (Some(min), Some(max)) = (limits.min, limits.max) {
            let types = &self.program.types;
            let crossed = match kind {
                LimitKind::BinRat => f64::from_bits(min.bits) > f64::from_bits(max.bits),
                LimitKind::Whole => {
                    types.edge_value(min).compare(&types.edge_value(max)) == std::cmp::Ordering::Greater
                }
                LimitKind::Exact => {
                    types.exact_edge_value(min).compare(&types.exact_edge_value(max)) == std::cmp::Ordering::Greater
                }
            };
            if crossed {
                self.refuse_why(
                    whole,
                    "this number's lowest edge is above its highest",
                    "a ranged number's `min` is at most its `max`, so some value fits.",
                );
                return ERROR;
            }
        }
        self.program.types.intern(Type::Ranged { base, limits })
    }

    /// A ranged number's edge: a number written there, `-` allowed, or a top-level name made from one with no `mut`,
    /// an `Int` of any size, a `BinRat` or an exact number as the type is (D103, D107, D115, D256).
    fn plain_edge(&mut self, expression: &syntax::Expression<'a>, kind: LimitKind, clamp: bool) -> Option<types::Edge> {
        if let syntax::ExpressionKind::Name(name) = &expression.kind
            && !self.plain_names.contains_key(name)
        {
            if let Some(&global) = self.globals.get(name) {
                self.mark_read(global);
            }
            self.refuse_why(
                expression.place,
                format!("`{name}` isn't an immutable top-level variable made from a number written out"),
                "a number's limits are known while loading: a number written there, or an immutable top-level variable made from one.",
            );
            return None;
        }
        let wanted = match kind {
            LimitKind::Whole => INT,
            LimitKind::BinRat => BIN_RAT,
            LimitKind::Exact => types::DECIMAL,
        };
        // A name stands for the number it was made from.
        let outside = std::mem::replace(&mut self.plain_depth, 1);
        let checked = self.expression(expression, Some(wanted));
        self.plain_depth = outside;
        match (&checked.kind, kind) {
            (ExpressionKind::Int(value), LimitKind::Whole) => {
                Some(types::Edge { bits: value.cast_unsigned(), clamp, big: false })
            }
            (ExpressionKind::Number(Number::Huge(value)), LimitKind::Whole) => {
                Some(self.program.types.whole_edge(value, clamp))
            }
            (ExpressionKind::BinRat(value), LimitKind::BinRat) => {
                Some(types::Edge { bits: value.to_bits(), clamp, big: false })
            }
            // trace: D256. A whole number is exact as it stands.
            (ExpressionKind::Int(value), LimitKind::Exact) => {
                Some(self.program.types.exact_edge(Exact::from_int(*value), clamp))
            }
            (ExpressionKind::Number(value), LimitKind::Exact) => {
                Some(self.program.types.exact_edge(value.exact(), clamp))
            }
            (ExpressionKind::Error, _) => None,
            _ => {
                let wanted = match kind {
                    LimitKind::Whole => "a whole number",
                    LimitKind::BinRat => "a number with a point",
                    LimitKind::Exact => "an exact number",
                };
                self.refuse_why(
                    expression.place,
                    format!("this number's limit has to be {wanted}, written out"),
                    "a number's limits are known while loading, and are of its own type.",
                );
                None
            }
        }
    }

    /// trace: D107, D128. A value landing where a ranged number's type is written: in a name, a field, an item, a
    /// parameter or a `return`. One Lohk can see past a hard edge is refused; any other is checked, or pulled back
    /// with `.clamp`, as it lands.
    pub(super) fn land(&mut self, value: Expression, target: TypeId) -> Expression {
        let Some(limits) = self.program.types.limits(target) else { return value };
        for (edge, below) in [(limits.min, true), (limits.max, false)] {
            let Some(edge) = edge.filter(|edge| !edge.clamp) else { continue };
            if !edge_passed(&self.program.types, &value.kind, (edge, limits.kind), below) {
                continue;
            }
            let shown = match limits.kind {
                LimitKind::BinRat => crate::number::bin_rat_to_text(f64::from_bits(edge.bits)),
                LimitKind::Whole => self.program.types.edge_value(edge).to_decimal(),
                LimitKind::Exact => self.program.types.exact_edge_value(edge).to_text(),
            };
            let (word, side) = if below { ("min", "below") } else { ("max", "above") };
            self.refuse_why(
                value.place,
                format!("this is {side} its type's `{word}: {shown}`"),
                "a ranged number's `min:` and `max:` are hard limits, and one written past them never fits; `min.clamp:` and `max.clamp:` pull a value back instead.",
            );
            return Self::error(value.place);
        }
        let (type_id, place) = (value.type_id, value.place);
        Expression { kind: ExpressionKind::Land { value: Box::new(value), target }, type_id, place }
    }

    /// A type's setting: an integer written there, or a top-level name made from one with no `mut` (D103).
    fn plain_int(&mut self, expression: &syntax::Expression<'a>) -> Option<i64> {
        let written = match &expression.kind {
            syntax::ExpressionKind::Name(name) => {
                let value = self.plain_names.get(name).map(|plain| plain.value);
                if let Some(value) = value.filter(|value| matches!(value.kind, syntax::ExpressionKind::Int(_))) {
                    if let Some(&global) = self.globals.get(name) {
                        self.mark_read(global);
                    }
                    value
                } else {
                    if let Some(&global) = self.globals.get(name) {
                        self.mark_read(global);
                    }
                    // trace: D103
                    let what = if self.changing_names.contains(name) {
                        format!("`{name}` is a mutable variable, so its value isn't known while loading")
                    } else {
                        format!("`{name}` isn't an immutable top-level variable made from an integer written out")
                    };
                    self.refuse_why(
                        expression.place,
                        what,
                        "a type's setting is an integer written there, or an immutable top-level variable made from one, as `max_items = 10`.",
                    );
                    return None;
                }
            }
            _ => expression,
        };
        if let syntax::ExpressionKind::Int(digits) = &written.kind {
            if let Ok(value) = crate::syntax::lexer::plain_digits(digits).parse::<i64>() {
                Some(value)
            } else {
                self.refuse(expression.place, format!("`{digits}` is too big for a limit"));
                None
            }
        } else {
            // trace: D103
            self.refuse_why(
                expression.place,
                "a type's setting is an integer known while loading, never a calculation or a call",
                "a type's setting is an integer written there, or an immutable top-level variable made from one, as `max_items = 10`.",
            );
            None
        }
    }

    /// trace: D161. A type parameter where it's used: one the procedure being read declared, taking nothing in `< >`
    /// or `[ ]`.
    fn type_parameter(&mut self, written: &syntax::TypeExpression<'a>) -> TypeId {
        let name = written.name.text;
        let declared = match self.context.procedure {
            Some(id) if self.header_parameters.is_empty() => {
                self.program.procedure(id).map(|procedure| procedure.type_parameters.clone()).unwrap_or_default()
            }
            _ => self.header_parameters.clone(),
        };
        let Some(found) = declared.into_iter().find(|&parameter| self.program.types.written(parameter) == name) else {
            self.refuse_why(
                written.name.place,
                format!("`{name}` isn't one of this procedure's type parameters"),
                "a type parameter is declared in `< >` right after its procedure's name, as `proc first<?Item: any.type>(items : List<?Item>)`, and used inside that procedure.",
            );
            return ERROR;
        };
        // trace: D218. A unit to be filled in stands after a type's number, never for a type.
        if self.program.types.requirement_of(found).and_then(types::unit_limit).is_some() {
            self.refuse_why(
                written.name.place,
                format!("`{name}` stands for a unit, so it goes in a number type's `[ ]`, as `BinRat[unit: {name}]`"),
                "a unit to be filled in, declared `any.unit` or with a unit group, stands for a unit, never a type.",
            );
            return ERROR;
        }
        if !written.blanks.is_empty() || !written.settings.is_empty() {
            self.refuse_why(
                written.place,
                format!("`{name}` is a type parameter, so it takes nothing in `< >` or `[ ]`"),
                "a type parameter stands for a whole type, which each call fills in.",
            );
        }
        found
    }

    /// trace: D161, D166, D168, D219, D222. Type parameters as written, each a type of its own taking what its
    /// requirement says: `any.type`, `Number`, a script's requirement, `any.unit` or a unit group.
    fn declare_type_parameters(&mut self, declared: &[syntax::TypeParameter<'a>], type_parameters: &mut Vec<TypeId>) {
        for written in declared {
            let name = &written.name;
            if type_parameters.iter().any(|&earlier| self.program.types.written(earlier) == name.text) {
                self.refuse_why(
                    name.place,
                    format!("two type parameters are named `{}`", name.text),
                    "each type parameter has a name of its own.",
                );
                continue;
            }
            // trace: D166, D168, D219. `any.type`, `Number`, Lohk's own, or one of the script's requirements.
            let required = match &written.requirement {
                None => None,
                Some(requirement) if requirement.text == "any.type" => None,
                Some(requirement) if requirement.text == "Number" => Some(types::NUMBER),
                // trace: D218, D219. A unit to be filled in: any, or one of a group's.
                Some(requirement) if requirement.text == "any.unit" => Some(types::ANY_UNIT),
                Some(requirement) if !requirement.text.starts_with(char::is_uppercase) => {
                    let group = self.unit_group_numbered(requirement.text);
                    if let Some(group) = group.and_then(|group| u16::try_from(group).ok()) {
                        Some(types::unit_group_requirement(group))
                    } else {
                        self.refuse_why(
                            requirement.place,
                            format!("there's no unit group named `{}`", requirement.text),
                            "a unit to be filled in takes `any.unit`, or a unit group's name, as `time`, for only its units.",
                        );
                        None
                    }
                }
                Some(requirement) => {
                    let found = self.requirement_numbered(requirement.text);
                    if found.is_none() {
                        self.refuse_why(
                            requirement.place,
                            format!("there's no requirement named `{}`", requirement.text),
                            "a type parameter takes `any.type`, `any.unit`, `Number`, a requirement the script declares with `requirement`, or a unit group.",
                        );
                    }
                    found.and_then(|found| u32::try_from(found).ok())
                }
            };
            type_parameters.push(self.program.types.new_parameter(name.text, required));
        }
    }

    /// A type as written, in the script's terms (D30, D31).
    #[allow(clippy::too_many_lines)] // one case per type
    fn written_type(&mut self, written: &syntax::TypeExpression<'a>) -> TypeId {
        let name = written.name.text;
        // trace: D194. The editor's cursor where a type goes.
        if name == crate::syntax::lexer::CURSOR {
            self.cursor_type();
            return ERROR;
        }
        // trace: D161. `?Item` is one of the procedure's own type parameters.
        if name.starts_with('?') {
            return self.type_parameter(written);
        }
        if let Some((one_of, index, parameters)) = self.generic_type_named(name) {
            return self.generic_written(written, (one_of, index), &parameters);
        }
        // trace: D31. A type with more than one blank to fill in labels each one, and one with a single blank doesn't.
        let labels: &[Option<&str>] = if name == "Dict" { &[Some("key"), Some("value")] } else { &[None] };
        let labelled = written.blanks.iter().map(|(label, _)| label.as_ref().map(|label| label.text));
        if !written.blanks.is_empty()
            && !labelled.eq(labels.iter().copied())
            && matches!(name, "Dict" | "List" | "Array" | "Maybe")
        {
            let example =
                if name == "Dict" { "Dict<key: Text, value: Int>".to_owned() } else { format!("{name}<Text>") };
            self.refuse_why(
                written.place,
                format!("`{name}` is written with what it holds in `< >`, as `{example}`"),
                "a type with more than one thing to fill in labels each one, and a type with only one doesn't.",
            );
            return ERROR;
        }
        let blank_count = match name {
            "List" | "Array" | "Maybe" => 1,
            "Dict" => 2,
            _ => 0,
        };
        if written.blanks.len() != blank_count {
            let what = match blank_count {
                0 => format!("`{name}` has no `< >`"),
                _ => format!("`{name}` takes one type in `< >`, as `{name}<Enemy>`"),
            };
            self.refuse(written.place, what);
            return ERROR;
        }
        // trace: D111, D244, D265. A number type's `[ ]` has its unit, when it has one, and then its limits (D107).
        if let Some(plain) = plain_number_type(name) {
            let mut base = plain;
            let mut limits = Vec::new();
            for setting in &written.settings {
                if let syntax::ExpressionKind::Unit(unit) = &setting.1.kind {
                    let Some(unit) = self.resolve_unit(unit) else { return ERROR };
                    base = self.measured_type(plain, unit);
                } else {
                    limits.push(setting);
                }
            }
            return if limits.is_empty() { base } else { self.ranged_type(base, &limits, written.place) };
        }
        let limits: Vec<&Setting<'a>> = written.settings.iter().collect();
        let Some(limit) = self.list_limit(&limits, written.place) else { return ERROR };
        if limit.is_some() && !matches!(name, "List" | "Array") {
            self.refuse(written.place, format!("`{}` has no limits, so it has no `[ ]`", written.name.text));
            return ERROR;
        }
        match name {
            "Bool" => BOOL,
            "Text" => TEXT,
            "List" | "Array" | "Maybe" => {
                let Some((_, inner)) = written.blanks.first() else { return ERROR };
                let item = self.written_type(inner);
                if name == "Maybe" { self.program.types.maybe(item) } else { self.list_type(item, limit) }
            }
            "Dict" => {
                let [(_, key), (_, value)] = written.blanks.as_slice() else { return ERROR };
                let (key_type, value_type) = (self.written_type(key), self.written_type(value));
                if !self.check_key_type(key_type, key.place) {
                    return ERROR;
                }
                self.program.types.dict(key_type, value_type)
            }
            _ => {
                if let Some(&record) = self.record_names.get(name) {
                    self.program.types.intern(Type::Record(record))
                } else if let Some(&one_of) = self.one_of_names.get(name) {
                    self.program.types.intern(Type::OneOf(one_of))
                } else {
                    self.refuse_unknown_type(&written.name);
                    ERROR
                }
            }
        }
    }

    /// A type nothing declares, which may be one Lohk used to have by another name (D243, D266).
    #[cold]
    fn refuse_unknown_type(&mut self, name: &syntax::Word<'a>) {
        let (now, what, why) = match name.text {
            "Float" => (
                "BinRat",
                "the type of a number written with a point is called `BinRat`",
                "`BinRat` is short for binary rational: a fraction whose bottom number is a power of two, as 1/2 and 3/4.",
            ),
            "HugeInt" => (
                "Int",
                "a whole number is any size, so there's no `HugeInt`",
                "every whole number (`Int`) can be any size, so they share one type.",
            ),
            // trace: D254
            "HugeDecimal" => (
                "Decimal",
                "an exact number is any size in front of its point, so there's no `HugeDecimal`",
                "an exact number (`Decimal`) keeps 34 digits, and past that grows in front of its point, so they share one type.",
            ),
            unknown => {
                self.refuse(name.place, format!("there's no type named `{unknown}`"));
                return;
            }
        };
        let mut message = Message::refused(name.place, what).with_why(why);
        if let Some(fixed) = self.with_symbol(name.place, now) {
            message = message.with_fix(fixed);
        }
        self.messages.push(message);
    }

    /// trace: D73, Unio D167, D239. The one limit of a list as written, `len.max: n`, or `len: n`, which makes it an
    /// array: `Some(None)` with no limits, and `None` when what's written was refused.
    #[allow(clippy::option_option)] // refused, none written, or one
    fn list_limit(&mut self, settings: &[&Setting<'a>], place: Place) -> Option<Option<ListLimit>> {
        let mut limit = None;
        for (path, value) in settings {
            let setting = path.iter().map(|word| word.text).collect::<Vec<_>>().join(".");
            let place = path.first().map_or(place, |word| word.place);
            if !matches!(setting.as_str(), "len.max" | "len") {
                self.refuse_why(
                    place,
                    format!("a list has no limit `{setting}`"),
                    "`len.max:` says the most a list may hold, and `len:` makes it an array, which holds exactly so many.",
                );
                return None;
            }
            let number = self.plain_int(value)?;
            if number < 0 {
                self.refuse(value.place, format!("`{setting}` can't be less than 0"));
                return None;
            }
            if limit.is_some() {
                self.refuse_why(
                    place,
                    "a list has one limit, and this is a second",
                    "`len.max:` says the most a list may hold, and `len:` makes it an array, which holds exactly so many.",
                );
                return None;
            }
            limit = Some(if setting == "len" { ListLimit::Exactly(number) } else { ListLimit::Most(number) });
        }
        Some(limit)
    }

    /// A list of `item`, with its limit when it has one: an array when the limit is `len:`.
    fn list_type(&mut self, item: TypeId, limit: Option<ListLimit>) -> TypeId {
        self.program.types.intern(match limit {
            Some(ListLimit::Exactly(length)) => Type::Array { item, length },
            Some(ListLimit::Most(max)) => Type::List { item, max: Some(max) },
            None => Type::List { item, max: None },
        })
    }

    /// trace: D222. A generic record or `one_of` by its name: whether it's a `one_of`, its number and its own type
    /// parameters.
    pub(super) fn generic_type_named(&self, name: &str) -> Option<(bool, u32, Vec<TypeId>)> {
        if let Some(&record) = self.record_names.get(name) {
            let generic = self.program.types.records.get(record as usize)?.generic.as_ref()?;
            return Some((false, record, generic.args.clone()));
        }
        let &one_of = self.one_of_names.get(name)?;
        let generic = self.program.types.one_ofs.get(one_of as usize)?.generic.as_ref()?;
        Some((true, one_of, generic.args.clone()))
    }

    /// trace: D222. A generic record or `one_of` written with its types in `< >`, as `Pair<Int, Text>`, each type
    /// unlabelled, in the order it declares them.
    fn generic_written(
        &mut self,
        written: &syntax::TypeExpression<'a>,
        (one_of, index): (bool, u32),
        parameters: &[TypeId],
    ) -> TypeId {
        let name = written.name.text;
        if !written.settings.is_empty() {
            self.refuse(written.place, format!("`{name}` has no `[ ]`"));
            return ERROR;
        }
        let example: Vec<&str> = parameters.iter().map(|_| "Enemy").collect();
        let args = if written.blanks.len() == parameters.len()
            && written.blanks.iter().all(|(label, _)| label.is_none())
        {
            let blanks: Vec<_> = written.blanks.iter().map(|(_, blank)| blank).collect();
            let mut args = Vec::with_capacity(blanks.len());
            for (blank, &parameter) in blanks.into_iter().zip(parameters) {
                let is_unit = self.program.types.requirement_of(parameter).and_then(types::unit_limit).is_some();
                args.push(if is_unit { self.unit_blank(blank) } else { self.written_type(blank) });
            }
            args
        } else {
            let count = parameters.len();
            self.refuse_why(
                written.place,
                format!(
                    "`{name}` takes {count} type{} in `< >`, as `{name}<{}>`",
                    if count == 1 { "" } else { "s" },
                    example.join(", ")
                ),
                "a generic record or `one_of` is written with the types it's filled in with, in the order it declares them.",
            );
            return ERROR;
        };
        self.program.types.filled_in(one_of, index, args)
    }

    /// trace: D218, D222. A unit parameter's place in a generic type's `< >`, as `Timer<?U>` in `Timer`'s own
    /// methods: a unit to be filled in, carried as a number type with nothing but that unit.
    fn unit_blank(&mut self, blank: &syntax::TypeExpression<'a>) -> TypeId {
        if !blank.name.text.starts_with('?') {
            self.not_designed(blank.place, "a named unit filling in a generic type's unit in `< >`");
            return ERROR;
        }
        // The unit parameter itself, as the generic type's own type parameters are, so `Timer<?U>` in `Timer`'s
        // methods is the `Timer` declared.
        let declared = match self.context.procedure {
            Some(id) if self.header_parameters.is_empty() => {
                self.program.procedure(id).map(|procedure| procedure.type_parameters.clone()).unwrap_or_default()
            }
            _ => self.header_parameters.clone(),
        };
        let found = declared.into_iter().find(|&parameter| {
            self.program.types.written(parameter) == blank.name.text
                && self.program.types.requirement_of(parameter).and_then(types::unit_limit).is_some()
        });
        found.unwrap_or_else(|| {
            self.refuse_why(
                blank.name.place,
                format!("`{}` isn't one of this procedure's units to be filled in", blank.name.text),
                "a unit to be filled in is declared in `< >`, as `<?U: time>`, and fills in a generic type's unit, as `Timer<?U>`.",
            );
            ERROR
        })
    }

    /// trace: D34
    #[cold]
    fn check_key_type(&mut self, key: TypeId, place: Place) -> bool {
        match self.program.types.get(key) {
            Type::Int | Type::Text | Type::Bool | Type::Error | Type::Variable(_) => true,
            Type::BinRat => {
                self.refuse_why(
                    place,
                    "a number written with a point can't be a key",
                    "two such numbers next to each other (`BinRat`, IEEE 754 binary64) can show alike and still be different keys.",
                );
                false
            }
            _ => {
                let written = self.describe(key);
                self.not_designed(place, format!("{written} as a key"));
                false
            }
        }
    }

    fn failure(&mut self, name: &str) -> FailureId {
        if let Some(id) = find_failure(&self.program.failure_names, &self.failure_ids, name) {
            return id;
        }
        // Lohk's own failures' names are kept without copying them; a script's own are copied once.
        let kept: std::borrow::Cow<'static, str> = match BUILT_IN_FAILURES.iter().find(|known| **known == name) {
            Some(known) => std::borrow::Cow::Borrowed(known),
            None => std::borrow::Cow::Owned(name.to_owned()),
        };
        self.program.failure_names.push(kept);
        let count = self.program.failure_names.len();
        let id = FailureId(u16::try_from(count).unwrap_or(u16::MAX));
        // Past a few names, they're found through a table, which then holds them all.
        if count > FEW_FAILURES {
            let from = if self.failure_ids.is_empty() { 0 } else { count - 1 };
            for (number, known) in (1u16..).zip(&self.program.failure_names).skip(from) {
                self.failure_ids.insert(known.clone(), FailureId(number));
            }
        }
        id
    }

    fn new_variable(&mut self, variable: Variable) -> VariableId {
        let id = VariableId(u32::try_from(self.program.variables.len()).unwrap_or(u32::MAX));
        self.program.variables.push(variable);
        id
    }

    fn variable(&self, id: VariableId) -> Option<&Variable> {
        self.program.variables.get(id.0 as usize)
    }

    fn variable_type(&self, id: VariableId) -> TypeId {
        self.variable(id).map_or(ERROR, |variable| variable.type_id)
    }

    fn declare_procedures(&mut self, script: &'a syntax::Script<'a>) {
        for door in self.doors {
            self.words.add(door.name.split('.').next().unwrap_or(""));
        }
        let mut list: Vec<&'a syntax::Procedure<'a>> = Vec::new();
        for item in &script.items {
            match item {
                syntax::Item::Procedure(procedure) => {
                    if let Some(narrowing) = procedure.path.get(1) {
                        // trace: D43
                        self.refuse_why(
                            narrowing.place,
                            format!(
                                "`{}` is a narrowing, so it's declared inside a `kinds.proc` block",
                                procedure.name()
                            ),
                            "a word and its kinds are declared together.",
                        );
                    }
                    list.push(procedure);
                }
                syntax::Item::Kinds(kinds) => {
                    for member in &kinds.members {
                        if member.path.first().map(|word| word.text) != Some(kinds.word.text) {
                            // trace: D43
                            let place = member.path.first().map_or(member.place, |word| word.place);
                            self.refuse_why(
                                place,
                                format!("`{}` isn't `{}` or a kind of it", member.name(), kinds.word.text),
                                "each procedure in `kinds.proc` is the word itself, or reads as \"a Y kind of X\" for its name `X.Y`.",
                            );
                        }
                        list.push(member);
                    }
                }
                _ => {}
            }
        }
        for procedure in list {
            self.declare_procedure(procedure);
        }
        // trace: D168. Each requirement's methods' first lines, each a method generic over `?Self`.
        for item in &script.items {
            let syntax::Item::Requirement(requirement) = item else { continue };
            let Some(number) = self.requirement_numbered(requirement.name.text) else {
                continue;
            };
            let number = u32::try_from(number).unwrap_or(u32::MAX);
            for method in &requirement.methods {
                let id = ProcedureId(u32::try_from(self.program.procedures.len()).unwrap_or(u32::MAX));
                self.requirement_owner = Some((number, requirement.name.text));
                self.declare_procedure(method);
                self.requirement_owner = None;
                if self.program.procedure(id).is_some() {
                    self.requirement_methods.push(((number, method.name().into_owned()), id));
                    // It has no body to check.
                    if let Some(state) = self.procedure_state.get_mut(id.0 as usize) {
                        *state = ProcedureState::Checked;
                    }
                }
            }
        }
        let mut meets_lists = Vec::new();
        // trace: D164. Each record's and `one_of`'s methods, known by their type and their own name.
        for item in &script.items {
            let (type_name, methods, meets) = match item {
                syntax::Item::Record(record) => (record.name.text, &record.methods, &record.meets),
                syntax::Item::OneOf(one_of) => (one_of.name.text, &one_of.methods, &one_of.meets),
                _ => continue,
            };

            let owner = if let Some(&index) = self.record_names.get(type_name) {
                self.program.types.intern(Type::Record(index))
            } else if let Some(&index) = self.one_of_names.get(type_name) {
                self.program.types.intern(Type::OneOf(index))
            } else {
                continue;
            };
            for method in methods {
                self.declare_method(method, owner, type_name);
            }
            meets_lists.push((Some(owner), type_name, meets));
        }
        // trace: D167, D168. A type meets the requirements its first line names, each method checked against the
        // requirement's.
        for (owner, type_name, meets) in meets_lists {
            let Some(owner) = owner else { continue };
            for requirement in meets {
                self.check_meets(owner, type_name, requirement);
            }
        }
    }

    /// trace: D168. A requirement's number, by the name this file knows it by.
    fn requirement_numbered(&self, name: &str) -> Option<usize> {
        if self.in_several_files() {
            let found = self.requirements.iter().find(|(known, _)| *known == name);
            return found.map(|&(_, number)| number as usize);
        }
        self.program.types.requirement_names.iter().position(|known| known == name)
    }

    /// trace: D168. The script's requirements, by name, before any procedure's first line names one.
    fn declare_requirements(&mut self, script: &'a syntax::Script<'a>) {
        for item in &script.items {
            let syntax::Item::Requirement(requirement) = item else { continue };
            let name = requirement.name.text;
            let taken = self.requirement_numbered(name).is_some()
                || self.record_names.get(name).is_some()
                || self.one_of_names.get(name).is_some()
                || name == "Number";
            if taken {
                self.refuse_why(
                    requirement.name.place,
                    format!("`{name}` already names a type or a requirement"),
                    "each name means one thing.",
                );
                continue;
            }
            let number = u32::try_from(self.program.types.requirement_names.len()).unwrap_or(u32::MAX);
            self.program.types.requirement_names.push(name.to_owned());
            if self.in_several_files() {
                self.requirements.push((name, number));
            }
        }
    }

    /// trace: D167, D168. Checks that a type has every method a requirement it says it meets lists, each taking the
    /// same types (the type itself for `?Self`), with the same labels, result and failures.
    fn check_meets(&mut self, owner: TypeId, type_name: &str, requirement: &syntax::Word<'a>) {
        let Some(number) = self.requirement_numbered(requirement.text) else {
            self.refuse_why(
                requirement.place,
                format!("there's no requirement named `{}`", requirement.text),
                "a type meets requirements the script declares with `requirement`.",
            );
            return;
        };
        let number = u32::try_from(number).unwrap_or(u32::MAX);
        self.program.types.meets.push((owner, number));
        let listed: Vec<(String, ProcedureId)> = self
            .requirement_methods
            .iter()
            .filter(|((of, _), _)| *of == number)
            .map(|((_, name), id)| (name.clone(), *id))
            .collect();
        for (name, header) in listed {
            let found = self
                .methods
                .iter()
                .find(|((type_id, method), _)| *type_id == owner && *method == name)
                .map(|(_, id)| *id);
            let Some(method) = found else {
                self.refuse_why(
                    requirement.place,
                    format!("`{type_name}` meets `{}`, but has no method `{name}`", requirement.text),
                    "a type meeting a requirement has every method the requirement lists.",
                );
                continue;
            };
            if let Some(why) = self.method_differs(header, method, owner) {
                self.refuse_why(
                    requirement.place,
                    format!("`{type_name}`'s `{name}` isn't the one `{}` lists: {why}", requirement.text),
                    "a method meeting a requirement takes the same types, with `?Self` as the type, the same labels, and gives the same result and failures.",
                );
            }
        }
    }

    /// How a type's method differs from a requirement's, with `?Self` standing for the type, if it does.
    fn method_differs(&mut self, header: ProcedureId, method: ProcedureId, owner: TypeId) -> Option<String> {
        let (Some(header), Some(method)) =
            (self.program.procedure(header).cloned(), self.program.procedure(method).cloned())
        else {
            return None;
        };
        let self_type = header.type_parameters.first().copied()?;
        let types::Type::Parameter(self_number) = *self.program.types.get(self_type) else { return None };
        let map = [(self_number, owner)];
        if header.parameters.len() != method.parameters.len() {
            return Some(format!("it takes {} values, not {}", method.parameters.len(), header.parameters.len()));
        }
        for (position, (&wanted, &found)) in header.parameters.iter().zip(&method.parameters).enumerate() {
            let wanted = self.program.types.substitute(self.variable_type(wanted), &map);
            let found = self.variable_type(found);
            if self.program.types.resolve(wanted) != self.program.types.resolve(found) {
                let (wanted, found) = (self.describe(wanted), self.describe(found));
                return Some(format!("value {} is {found}, not {wanted}", position + 1));
            }
        }
        if header.labels != method.labels {
            return Some("its labels differ".to_owned());
        }
        let wanted = self.program.types.substitute(header.result, &map);
        if self.program.types.resolve(wanted) != self.program.types.resolve(method.result) {
            let (wanted, found) = (self.describe(wanted), self.describe(method.result));
            return Some(format!("it gives {found}, not {wanted}"));
        }
        let written = |checker: &Self, procedure: &Procedure| -> Vec<String> {
            let index = checker
                .program
                .procedures
                .iter()
                .position(|known| known.name == procedure.name && known.place == procedure.place);
            let mut names: Vec<String> = index
                .and_then(|index| checker.written_failures.get(index).cloned().flatten())
                .unwrap_or_default()
                .iter()
                .map(|word| word.text.to_owned())
                .collect();
            names.sort();
            names
        };
        if written(self, &header) != written(self, &method) {
            return Some("its failures differ".to_owned());
        }
        None
    }

    /// trace: D164. A method: a procedure inside its type, named after the type inside the program, whose first
    /// parameter is a value of the type, called only with a dot.
    fn declare_method(&mut self, method: &'a syntax::Procedure<'a>, owner: TypeId, type_name: &'a str) {
        let word = method.name();
        let name_place = method.path.first().map_or(method.place, |word| word.place);
        if self.methods.iter().any(|((earlier_owner, earlier), _)| *earlier_owner == owner && *earlier == word.as_ref())
        {
            self.refuse_why(
                name_place,
                format!("`{type_name}` has two methods named `{word}`"),
                "each of a type's methods has a name of its own.",
            );
            return;
        }
        if method.path.len() > 1 {
            self.refuse_why(
                name_place,
                format!("a method's name is one word, but this is `{word}`"),
                "a method is called with `|>` after its value, as `goblin |> is_alive`, where a narrowed name would read as one of a word's kinds.",
            );
            return;
        }
        let id = ProcedureId(u32::try_from(self.program.procedures.len()).unwrap_or(u32::MAX));
        self.method_owner = Some((owner, type_name));
        self.declare_procedure(method);
        self.method_owner = None;
        let Some(declared) = self.program.procedure(id) else { return };
        let first = declared.parameters.first().map(|&parameter| self.variable_type(parameter));
        if !first.is_some_and(|first| self.program.types.unify(first, owner)) {
            let place = method.parameters.first().map_or(name_place, |parameter| parameter.name.place);
            self.refuse_why(
                place,
                format!("`{word}`'s first parameter isn't a value of `{type_name}`, the type it's a method of"),
                "a method's first parameter is the value before `|>`, as `goblin` in `goblin |> is_alive`.",
            );
        }
        self.methods.push(((owner, word.into_owned()), id));
    }

    #[allow(clippy::too_many_lines)] // a procedure's first line, its labels and its defaults, in order
    fn declare_procedure(&mut self, procedure: &'a syntax::Procedure<'a>) {
        let name = procedure.name();
        let name_place = procedure.path.first().map_or(procedure.place, |word| word.place);
        let word = procedure.path.first().map_or("", |word| word.text);
        // A method is reached only through its type, so it shares no names with what's outside it (D164); so is a
        // requirement's (D168).
        let method_of = self
            .method_owner
            .map(|(_, type_name)| type_name)
            .or_else(|| self.requirement_owner.map(|(_, requirement_name)| requirement_name));
        // trace: D71, D93. One spelling means one thing, so a procedure can't take a built-in's or a door's name.
        if method_of.is_none() && BUILT_IN_WORDS.contains(&word) {
            self.refuse_why(
                name_place,
                format!("`{word}` is one of Lohk's own words, so a procedure can't be named `{word}`"),
                NO_SHADOWING,
            );
            return;
        }
        if method_of.is_none() && self.doors.iter().any(|door| first_word(&door.name) == word) {
            self.refuse_why(
                name_place,
                format!("`{word}` is one of the host's doors, so a procedure can't be named `{word}`"),
                NO_SHADOWING,
            );
            return;
        }
        if method_of.is_none()
            && let Some(&earlier) = self.procedure_names.get(name.as_ref())
        {
            let earlier_place = self.program.procedure(earlier).map_or(Place::default(), |earlier| earlier.place);
            self.messages.push(
                Message::refused(name_place, format!("the procedure `{name}` is declared twice"))
                    .with_because(format!("line {} declares it first", earlier_place.line), earlier_place)
                    .with_why("each procedure is declared once."),
            );
            return;
        }
        // trace: D161. A generic procedure's type parameters, each its own type, used in its first line and body. A
        // requirement's method has one more, `?Self`, the type meeting the requirement (D168).
        let mut type_parameters: Vec<TypeId> = Vec::new();
        if let Some((requirement, _)) = self.requirement_owner {
            type_parameters.push(self.program.types.new_parameter("?Self", Some(requirement)));
        }
        // trace: D222. A method of a generic record or `one_of` has its type's type parameters too.
        if let Some((owner, _)) = self.method_owner
            && let Some((_, generic)) = self.program.types.generic_of(owner)
        {
            type_parameters.extend(generic.args.iter().copied());
        }
        self.declare_type_parameters(&procedure.type_parameters, &mut type_parameters);
        self.header_parameters.clone_from(&type_parameters);
        let mut parameters: Vec<VariableId> = Vec::new();
        for parameter in &procedure.parameters {
            let duplicate = parameters
                .iter()
                .any(|&earlier| self.variable(earlier).is_some_and(|earlier| earlier.name == parameter.name.text));
            if duplicate {
                // trace: Unio D102
                self.refuse_why(
                    parameter.name.place,
                    format!("two parameters are named `{}`", parameter.name.text),
                    "each parameter has a name of its own.",
                );
            }
            // trace: D81. Every parameter writes its type; the parser refuses one that doesn't.
            let type_id = match &parameter.written_type {
                Some(written) => self.written_type(written),
                None => ERROR,
            };
            // trace: D165, D225. Any parameter can be `mut`, lent what its call gives it.
            let mutable = parameter.mutable;
            parameters.push(self.new_variable(Variable {
                name: parameter.name.text.to_owned(),
                type_id,
                kind: VariableKind::Parameter,
                mutable,
                changed: false,
                marked_unused: parameter.unused,
                read: false,
                top_level: false,
                captured: false,
                made_at: 0,
                place: parameter.name.place,
            }));
        }
        // trace: D81, D262. A procedure that gives back a value writes its type after `->`; one that doesn't gives
        // nothing.
        let result = match &procedure.result {
            Some(written) => self.written_type(written),
            None => NOTHING,
        };
        self.header_parameters.clear();
        // trace: D161. A type parameter its parameters and result never use could never be worked out at a call.
        for (&parameter, written) in
            type_parameters.iter().zip(procedure.type_parameters.iter().map(|written| &written.name))
        {
            let used = parameters.iter().any(|&variable| {
                let type_id = self.variable_type(variable);
                self.program.types.mentions_parameter(type_id, parameter)
            }) || self.program.types.mentions_parameter(result, parameter);
            if !used {
                self.refuse_why(
                    written.place,
                    format!("`{}` isn't in `{name}`'s parameters or result", written.text),
                    "a call works a type parameter out from its arguments, or from where its result goes, so it's used in one of them.",
                );
            }
        }
        // A procedure with no labels, or no defaults, has an empty list of them, which makes nothing (D140).
        let mut labels: Vec<Option<String>> =
            if procedure.labels.is_empty() { Vec::new() } else { vec![None; parameters.len()] };
        for declaration in &procedure.labels {
            let position =
                procedure.parameters.iter().position(|parameter| parameter.name.text == declaration.parameter.text);
            let Some(position) = position else {
                self.refuse(
                    declaration.parameter.place,
                    format!("`{}` isn't one of `{name}`'s parameters", declaration.parameter.text),
                );
                continue;
            };
            if labels.iter().flatten().any(|label| *label == declaration.label.text) {
                self.refuse_why(
                    declaration.label.place,
                    format!("two parameters have the label `{}`", declaration.label.text),
                    "each label names one argument.",
                );
                continue;
            }
            match labels.get_mut(position) {
                Some(slot) if slot.is_none() => *slot = Some(declaration.label.text.to_owned()),
                _ => self.refuse(
                    declaration.parameter.place,
                    format!("`{}` is given two labels", declaration.parameter.text),
                ),
            }
        }
        let mut defaults: Vec<Option<Expression>> =
            if procedure.defaults.is_empty() { Vec::new() } else { vec![None; parameters.len()] };
        for declaration in &procedure.defaults {
            let position = labels.iter().position(|label| label.as_deref() == Some(declaration.label.text));
            let Some(position) = position else {
                // trace: D42
                self.refuse_why(
                    declaration.label.place,
                    format!("`{}` isn't one of `{name}`'s labels", declaration.label.text),
                    "only a labelled parameter can have a default.",
                );
                continue;
            };
            let parameter_type = parameters.get(position).map_or(ERROR, |&parameter| self.variable_type(parameter));
            let Some(value) = self.plain_value(&declaration.value, parameter_type) else { continue };
            if !self.program.types.unify(value.type_id, parameter_type) {
                let found = self.describe(value.type_id);
                let wanted = self.describe(parameter_type);
                self.refuse(
                    declaration.value.place,
                    format!("this default is {found}, but `{}` is {wanted}", declaration.label.text),
                );
            }
            match defaults.get_mut(position) {
                Some(slot) if slot.is_none() => *slot = Some(value),
                _ => self.refuse(declaration.label.place, format!("`{}` has two defaults", declaration.label.text)),
            }
        }
        let can_fail = procedure.failures.is_some() || block_can_fail(&procedure.body);
        let labels_any_order = procedure.labels_any_order;
        let id = ProcedureId(u32::try_from(self.program.procedures.len()).unwrap_or(u32::MAX));
        let is_method = method_of.is_some();
        let full_name = match method_of {
            Some(type_name) => format!("{type_name}.{name}"),
            None => name.to_string(),
        };
        self.program.procedures.push(Procedure {
            name: full_name,
            type_parameters,
            instance_of: None,
            method: is_method,
            requirement: self.requirement_owner.map(|(requirement, _)| requirement),
            parameters,
            labels,
            labels_any_order,
            defaults,
            result,
            can_fail,
            failures: Vec::new(),
            can_pause: false,
            body: Vec::new(),
            place: procedure.place,
            end_place: procedure.end_place,
        });
        self.procedure_syntax.push(procedure);
        self.procedure_files.push(self.file);
        self.procedure_state.push(ProcedureState::Unchecked);
        self.written_failures.push(procedure.failures.clone());
        if method_of.is_none() {
            self.procedure_names.insert(name, id);
            self.words.add(word);
        }
    }

    /// A default: a value written out plainly, or a top-level name made from one with no `mut`, of the parameter's
    /// type, never a calculation or a call (D42, D104).
    fn plain_value(&mut self, expression: &syntax::Expression<'a>, wanted: TypeId) -> Option<Expression> {
        if !is_plain(expression, &self.plain_names) {
            // trace: D104
            self.refuse_why(
                expression.place,
                "a default is a value written out plainly, never a calculation or a call",
                "a default is the same every time: a number, text, `true` or `false`, a list, a record, a case, or an immutable top-level variable made from one.",
            );
            return None;
        }
        // Each top-level name in it stands for the value it was made from (D103, D104).
        let outside = std::mem::replace(&mut self.plain_depth, 1);
        let value = self.expression(expression, Some(wanted));
        self.plain_depth = outside;
        Some(value)
    }

    /// trace: D103, D104, D276. A top-level name in a plain value, as the value it was made from, which is the same every time,
    /// worked out among the names of the file that made it. Nothing outside a plain value.
    fn plain_name(&mut self, name: &str, wanted: Option<TypeId>, place: Place) -> Option<Expression> {
        if self.plain_depth == 0 {
            return None;
        }
        let mut plain = *self.plain_names.get(name)?;
        if let Some(&global) = self.globals.get(name) {
            self.mark_read(global);
        }
        let from = self.file;
        // A name made from a name is followed along, however many there are.
        while let syntax::ExpressionKind::Name(next) = &plain.value.kind {
            self.enter(plain.file);
            if let Some(&global) = self.globals.get(next) {
                self.mark_read(global);
            }
            let Some(&found) = self.plain_names.get(next) else { break };
            plain = found;
        }
        self.enter(plain.file);
        self.plain_depth += 1;
        let value = if self.plain_depth > DEEPEST_PLAIN {
            self.not_built(place, format!("a plain value more than {DEEPEST_PLAIN} top-level variables deep isn't"));
            Self::error(place)
        } else {
            self.expression_as_written(plain.value, wanted)
        };
        self.plain_depth -= 1;
        self.enter(from);
        Some(Expression { place, ..value })
    }

    /// trace: D103, D104. The top-level names made with no `mut` from a value written out plainly, which are known
    /// while loading, and the ones made with `mut`, which aren't.
    fn collect_plain_names(&mut self, script: &'a syntax::Script<'a>) {
        for item in &script.items {
            let syntax::Item::Statement(statement) = item else { continue };
            let syntax::StatementKind::Name { marker, name, value, assign, .. } = &statement.kind else {
                continue;
            };
            // trace: D237. `name <- value` changes a name; it never makes one.
            if *marker == syntax::Marker::None && *assign == syntax::Assign::Arrow {
                continue;
            }
            if self.plain_names.contains_key(name.text) || self.changing_names.contains(name.text) {
                continue;
            }
            if *marker == syntax::Marker::Mut {
                self.changing_names.add(name.text);
            } else if *marker == syntax::Marker::None && is_plain(value, &self.plain_names) {
                self.plain_names.insert(name.text, files::Plain { value, file: self.file });
            }
        }
    }

    /// Finds the top level's own names before anything is checked, so procedures can use them (D4, D56).
    fn declare_globals(&mut self, script: &syntax::Script<'a>) {
        let mut position = 0usize;
        for item in &script.items {
            let syntax::Item::Statement(statement) = item else { continue };
            if let syntax::StatementKind::Name { marker, name, assign, .. } = &statement.kind
                && (*marker != syntax::Marker::None || *assign == syntax::Assign::Equals)
                && !self.globals.contains_key(name.text)
            {
                let type_id = self.program.types.fresh();
                let id = self.new_variable(Variable {
                    name: name.text.to_owned(),
                    type_id,
                    kind: VariableKind::Named,
                    mutable: *marker == syntax::Marker::Mut,
                    changed: false,
                    marked_unused: *marker == syntax::Marker::Unused,
                    read: false,
                    top_level: true,
                    captured: false,
                    made_at: position,
                    place: name.place,
                });
                self.globals.insert(name.text, id);
            }
            position += 1;
        }
    }

    // ---- names ----

    /// Finds a name that exists here. Inside a procedure, the top level's names are visible too (D56).
    fn lookup(&mut self, name: &str, place: Place) -> Option<VariableId> {
        for scope in self.context.scopes.iter().rev() {
            if let Some(&id) = scope.get(name) {
                return Some(id);
            }
        }
        self.context.procedure?;
        let id = *self.globals.get(name)?;
        if let Some(variable) = self.program.variables.get_mut(id.0 as usize) {
            variable.captured = true;
        }
        if !self.made.contains(&id) && self.reported_early_use.insert(id) {
            // trace: D67. The top level reaches this procedure before the line that makes the name has run.
            let made_at = self.variable(id).map_or(place, |variable| variable.place);
            let mut message = Message::refused(place, format!("`{name}` is reached here before the top level has made it"))
                .with_because(format!("line {} makes it", made_at.line), made_at)
                .with_why("the top level runs from top to bottom when the script loads, and a procedure it calls runs right then.");
            if let Some(line) = self.top_level_line {
                message = message.with_when(format!("the top level's line {} runs this", self.line_in_file(line.line)));
            }
            self.messages.push(message);
        }
        Some(id)
    }

    fn mark_read(&mut self, id: VariableId) {
        if let Some(variable) = self.program.variables.get_mut(id.0 as usize) {
            variable.read = true;
        }
    }

    fn declare(&mut self, name: &'a str, id: VariableId) {
        if let Some(scope) = self.context.scopes.last_mut() {
            scope.insert(name, id);
        }
    }

    /// Whether a new name may be spelt `name`: one spelling means one thing, so it can't be a word that's already a
    /// procedure, a door or one of Lohk's own words (D71).
    fn check_new_name(&mut self, name: &syntax::Word<'_>) -> bool {
        let word = name.text;
        if word == "all" {
            // trace: D83
            self.refuse_why(
                name.place,
                "a name can't be `all`",
                "`{all: value}` always means a list or array whose every item starts as `value`, so `all` can't name anything else.",
            );
            return false;
        }
        let taken_by = if BUILT_IN_WORDS.contains(&word) {
            "one of Lohk's own words"
        } else if self.words.contains(word) {
            // The words taken hold the doors' first words too; which it is only matters for the message.
            if self.doors.iter().any(|door| door.name.split('.').next() == Some(word)) {
                "one of the host's doors"
            } else {
                "a procedure"
            }
        } else if self.handler_groups.contains_key(word) {
            "a handler group"
        } else {
            return true;
        };
        self.refuse_why(
            name.place,
            format!("`{word}` is already {taken_by}, so nothing else can be named `{word}`"),
            NO_SHADOWING,
        );
        false
    }

    /// Refuses a name made inside a procedure with a top-level name's spelling (D71).
    fn refuse_top_level_spelling(&mut self, name: &syntax::Word<'_>, what: &str) {
        let Some(&global) = self.globals.get(name.text) else { return };
        let made = self.variable(global).map_or(Place::default(), |variable| variable.place);
        self.messages.push(
            Message::refused(
                name.place,
                format!("`{}` is already a top-level variable, so {what} can't be named `{}`", name.text, name.text),
            )
            .with_because(format!("line {} makes it", made.line), made)
            .with_why(NO_SHADOWING),
        );
    }

    /// trace: D37, D61. A case takes out only the values it reads: some of them, by name, in the order they're
    /// declared.
    fn check_case_values(&mut self, case: &syntax::MatchCase<'a>, fields: &[(String, TypeId)]) {
        let written: Vec<&str> = case.values.iter().map(|word| word.text).collect();
        let declared: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
        if let Some(word) = case.values.iter().find(|word| !declared.contains(&word.text)) {
            self.refuse_why(
                word.place,
                format!("the case `{}` has no value `{}`", case.name.text, word.text),
                "a case's values come out by name.",
            );
            return;
        }
        let mut left = declared.iter();
        let in_order = written.iter().all(|name| left.any(|declared| declared == name));
        // A value taken out twice is refused as a name made twice.
        let twice = written.iter().enumerate().any(|(at, name)| written.iter().skip(at + 1).any(|later| later == name));
        if !in_order && !twice {
            // trace: D87. A case takes out its values in their declared order.
            let ordered: Vec<&str> = declared.iter().filter(|name| written.contains(name)).copied().collect();
            self.refuse_why(
                case.name.place,
                format!(
                    "the case `{}`'s values are taken out in the order they're declared: `{}`",
                    case.name.text,
                    ordered.join("`, `")
                ),
                "a case's values come out in the order its type declares them, skipping any that aren't read.",
            );
        }
    }

    /// Marks a name `unused`: never read, on purpose (D2, D61).
    fn mark_unused(&mut self, id: VariableId, unused: bool) {
        if let Some(variable) = self.program.variables.get_mut(id.0 as usize) {
            variable.marked_unused = unused;
        }
    }

    /// Makes a name that's new in the current block, as a loop's item or a case's value.
    fn make_local(&mut self, name: &syntax::Word<'a>, type_id: TypeId, kind: VariableKind) -> VariableId {
        let local = self.context.scopes.iter().rev().find_map(|scope| scope.get(name.text).copied());
        if let Some(existing) = local {
            self.refuse_existing(name, existing);
        } else if self.context.procedure.is_some() && self.globals.contains_key(name.text) {
            // trace: D71
            let what = if kind == VariableKind::CaseValue { "a `case`'s value" } else { "a `for_each` variable" };
            self.refuse_top_level_spelling(name, what);
        }
        self.check_new_name(name);
        let id = self.new_variable(Variable {
            name: name.text.to_owned(),
            type_id,
            kind,
            mutable: false,
            changed: false,
            marked_unused: false,
            read: false,
            top_level: false,
            captured: false,
            made_at: 0,
            place: name.place,
        });
        self.declare(name.text, id);
        id
    }

    /// trace: D56
    #[cold]
    fn refuse_existing(&mut self, name: &syntax::Word<'a>, existing: VariableId) {
        let earlier = self.variable(existing).map_or(Place::default(), |variable| variable.place);
        self.messages.push(
            Message::refused(name.place, format!("`{}` already exists, so it can't be made again", name.text))
                .with_because(format!("line {} makes it", earlier.line), earlier)
                .with_why("while a variable exists, it can't be made again."),
        );
    }

    /// trace: D2, D61, D135
    fn check_unused(&mut self, scope: &Names<'a, VariableId>) {
        let before = self.messages.len();
        self.check_unused_in(scope);
        // trace: D206, D207. An editor marks these once the cursor has left the name's block.
        for message in self.messages.iter_mut().skip(before) {
            message.concern = crate::message::Concern::NotUsedYet;
        }
    }

    fn check_unused_in(&mut self, scope: &Names<'a, VariableId>) {
        let mut unchanged: Vec<(Place, String, VariableKind)> = scope
            .values()
            .filter_map(|&id| self.variable(id))
            .filter(|variable| {
                variable.mutable
                    && !variable.changed
                    && (variable.kind == VariableKind::Parameter
                        || (variable.kind == VariableKind::Named && variable.read))
            })
            .map(|variable| (variable.place, variable.name.clone(), variable.kind))
            .collect();
        unchanged.sort_by_key(|(place, _, _)| (place.line, place.column));
        for (place, name, kind) in unchanged {
            // trace: D135, D237. `mut` promises a change; the fix takes it away, and `<-` with it.
            let line = self.source_line(place.line);
            let at = place.column.saturating_sub(1) as usize;
            let before: String = line.chars().take(at).collect();
            let after: String = line.chars().skip(at).collect();
            let mut message = Message::refused(place, format!("`{name}` is never changed, so it's made without `mut`"))
                .with_why("`mut` marks a mutable variable, one that changes; one that never does is made with `=` and no `mut`.");
            if let Some(start) = before.rfind("mut ") {
                let after = if kind == VariableKind::Named { after.replacen(" <- ", " = ", 1) } else { after };
                let before = format!("{}{}", before.get(..start).unwrap_or(""), before.get(start + 4..).unwrap_or(""));
                message = message.with_fix(format!("{before}{after}"));
            }
            self.messages.push(message);
        }
        let mut unused: Vec<(Place, String, VariableKind)> = scope
            .values()
            .filter_map(|&id| self.variable(id))
            .filter(|variable| !variable.read && !variable.marked_unused)
            // trace: D165. A `mut` first parameter that's changed is used: its value goes back to the caller.
            .filter(|variable| !(variable.kind == VariableKind::Parameter && variable.mutable && variable.changed))
            .map(|variable| (variable.place, variable.name.clone(), variable.kind))
            .collect();
        unused.sort_by_key(|(place, _, _)| (place.line, place.column));
        for (place, name, kind) in unused {
            match kind {
                VariableKind::Named => self.refuse(place, format!("`{name}` is never used")),
                VariableKind::Parameter => self.refuse_why(
                    place,
                    format!("`{name}` is never used"),
                    &format!("a parameter that's never read on purpose is marked, as `unused {name}`."),
                ),
                VariableKind::LoopCounter => self.refuse_why(
                    place,
                    format!("`{name}` is never used"),
                    &format!("a `for`'s counter that's never read on purpose is marked, as `for unused {name}`."),
                ),
                VariableKind::LoopItem => self.refuse_why(
                    place,
                    format!("`{name}` is never used"),
                    &format!("a `for_each` variable that's never read on purpose is marked, as `for_each unused {name}`."),
                ),
                VariableKind::LoopPosition => self.refuse_why(
                    place,
                    format!("`{name}` is never used"),
                    &format!("an `at` variable that's never read is marked, as `at key unused {name}`, or the `at` part is left out."),
                ),
                VariableKind::CaseValue => self.refuse_why(
                    place,
                    format!("`{name}` is never used"),
                    "a `case` takes out only the values it reads.",
                ),
            }
        }
    }

    // ---- procedures ----

    /// Checks a procedure's body the first time it's needed: when it's called, or after the top level.
    fn ensure_checked(&mut self, id: ProcedureId) {
        let index = id.0 as usize;
        if self.procedure_state.get(index) != Some(&ProcedureState::Unchecked) {
            return;
        }
        let Some(&procedure) = self.procedure_syntax.get(index) else { return };
        if let Some(state) = self.procedure_state.get_mut(index) {
            *state = ProcedureState::InProgress;
        }
        let from = self.enter(self.procedure_files.get(index).copied().unwrap_or(self.file));
        // The procedure's own context reuses the room of one kept from an earlier procedure, and the scope tables
        // kept so far (D140).
        let mut fresh = self.spare_contexts.pop().unwrap_or_default();
        fresh.procedure = Some(id);
        fresh.spare_scopes = std::mem::take(&mut self.context.spare_scopes);
        let saved = std::mem::replace(&mut self.context, fresh);
        self.demand_depth += 1;
        let mut scope = self.context.spare_scope();
        // Each written parameter made one variable, in order, so the two lists pair up.
        for (position, written) in procedure.parameters.iter().enumerate() {
            let parameter = self.program.procedure(id).and_then(|procedure| procedure.parameters.get(position));
            let Some(&parameter) = parameter else { continue };
            // trace: D71. A parameter can't take a spelling that already means something.
            let word = &written.name;
            self.check_new_name(word);
            self.refuse_top_level_spelling(word, "a parameter");
            scope.insert(word.text, parameter);
        }
        self.context.scopes.push(scope);
        let body = self.block(&procedure.body);
        let scope = self.context.scopes.pop().unwrap_or_default();
        self.check_unused(&scope);
        self.context.keep_scope(scope);
        let result = self.program.procedure(id).map_or(ERROR, |procedure| procedure.result);
        if self.context.returned_value == Some(true) {
            if !Self::block_leaves(&body) {
                // trace: D68, Unio D57, D149
                self.refuse_why(
                    procedure.end_place,
                    format!("`{}` gives a value, but it can reach its `end` without a `return`", procedure.name()),
                    "when any `return` in a procedure gives a value, every way through ends in one; a `while` counts as able to end, whatever its condition.",
                );
            }
        } else if let Some(last) = body.last().filter(|last| matches!(last.kind, StatementKind::Return(None))) {
            // trace: D68, Unio D57
            self.refuse_why(
                last.place,
                "this `return` is the procedure's last line, where the procedure ends anyway",
                "a bare `return` leaves a procedure early.",
            );
        } else if !self.program.types.unify(result, NOTHING) {
            // trace: D6
            let wanted = self.describe(result);
            self.refuse_why(
                procedure.result.as_ref().map_or(procedure.place, |written| written.place),
                format!("`{}` says it gives {wanted}, but it has no `return` with a value", procedure.name()),
                "a procedure's result comes from its `return`s.",
            );
        }
        if let Some(slot) = self.program.procedures.get_mut(index) {
            slot.body = body;
        }
        if let Some(state) = self.procedure_state.get_mut(index) {
            *state = ProcedureState::Checked;
        }
        let mut used = std::mem::replace(&mut self.context, saved);
        self.context.spare_scopes = std::mem::take(&mut used.spare_scopes);
        if self.spare_contexts.len() < SPARE_LIMIT {
            self.spare_contexts.push(used.emptied());
        }
        self.demand_depth -= 1;
        self.enter(from);
        self.solve_ready();
    }

    // ---- blocks and statements ----

    fn block(&mut self, statements: &[syntax::Statement<'a>]) -> Block {
        self.context.open_scope();
        let mut block = Vec::with_capacity(statements.len());
        // The line before, when it always leaves this block, or is an `if` or a `match` that can.
        let mut left: Option<(Place, Leaving)> = None;
        for statement in statements {
            if let Some((place, leaving)) = left.take() {
                self.refuse_after_leaving(statement.place, place, leaving);
            }
            if let Some(checked) = self.statement(statement) {
                left = Self::leaving(&checked).map(|leaving| (checked.place, leaving));
                block.push(checked);
            }
        }
        let scope = self.context.scopes.pop().unwrap_or_default();
        self.check_unused(&scope);
        self.context.keep_scope(scope);
        block
    }

    /// trace: D68, Unio D9, D57. Nothing follows a line that always leaves, or an `if` where any way leaves.
    #[cold]
    fn refuse_after_leaving(&mut self, place: Place, before: Place, leaving: Leaving) {
        match leaving {
            Leaving::Always => self.messages.push(
                Message::refused(place, "this line can never run")
                    .with_because(format!("line {} always leaves this block", before.line), before)
                    .with_why("it comes after a `return`, `break` or `fail` in the same block."),
            ),
            Leaving::SomeWayOfIf => self.messages.push(
                Message::refused(place, "this line follows an `if` that can leave")
                    .with_because(format!("line {} opens that `if`", before.line), before)
                    .with_why(
                        "when any way through an `if` leaves, nothing may follow its `end`; what runs afterwards goes in the ways that don't leave.",
                    ),
            ),
            // trace: D86. D68's rule covers `match`.
            Leaving::SomeWayOfMatch => self.messages.push(
                Message::refused(place, "this line follows a `match` that can leave")
                    .with_because(format!("line {} opens that `match`", before.line), before)
                    .with_why(
                        "when any case of a `match` leaves, nothing may follow its `end`; what runs afterwards goes in the cases that don't leave.",
                    ),
            ),
            // trace: D80, Unio D57
            Leaving::Use => self.messages.push(
                Message::refused(place, "this line can never run")
                    .with_because(format!("line {} gives the case its value with `instead`", before.line), before)
                    .with_why("`instead` ends its case: the call has its value and the script carries on after the `otherwise`, so anything else the case does goes before it."),
            ),
        }
    }

    /// trace: D283. How many loops out from the innermost is the one that makes `name`, for a `break name`, which counts
    /// as using the name.
    fn loop_making(&mut self, name: &syntax::Word<'a>) -> Option<u32> {
        let loops = self.context.loops.get(self.context.loops_outside..).unwrap_or(&[]);
        if name.text == crate::syntax::lexer::CURSOR {
            let names = loops.iter().rev().flatten().flatten().map(|name| (*name).to_owned()).collect();
            self.cursor_loops(names);
            return None;
        }
        let Some(out) = loops.iter().rev().position(|names| names.contains(&Some(name.text))) else {
            self.refuse_why(
                name.place,
                format!("no loop around this `break` makes `{}`", name.text),
                "`break name` leaves the loop whose first line makes that name, a `for` or a `for_each`; a plain `break` leaves the loop it's in.",
            );
            return None;
        };
        // Naming the loop uses its name, as reading it does.
        self.name(name.text, name.place);
        u32::try_from(out).ok()
    }

    /// How a statement can leave the block it's in, when it can: always, or by some way through an `if` or a
    /// `match`.
    fn leaving(statement: &Statement) -> Option<Leaving> {
        if matches!(statement.kind, StatementKind::Use(_)) {
            return Some(Leaving::Use);
        }
        if Self::leaves(statement) {
            return Some(Leaving::Always);
        }
        match &statement.kind {
            StatementKind::If { branches, otherwise } => (branches.iter().any(|(_, block)| Self::can_leave(block, 0))
                || otherwise.as_ref().is_some_and(|block| Self::can_leave(block, 0)))
            .then_some(Leaving::SomeWayOfIf),
            StatementKind::Match { arms, .. } => {
                arms.iter().any(|arm| Self::can_leave(&arm.body, 0)).then_some(Leaving::SomeWayOfMatch)
            }
            _ => None,
        }
    }

    /// Whether some way through a block leaves it by `return` or `fail`, or by a `break` out of a loop around it.
    /// `loops` counts the loops entered inside the block: a `break` in one of those only leaves that loop.
    fn can_leave(block: &[Statement], loops: u32) -> bool {
        block.iter().any(|statement| match &statement.kind {
            StatementKind::Return(_) | StatementKind::Fail(_) => true,
            StatementKind::Break(out) => *out >= loops,
            StatementKind::If { branches, otherwise } => {
                branches.iter().any(|(_, block)| Self::can_leave(block, loops))
                    || otherwise.as_ref().is_some_and(|block| Self::can_leave(block, loops))
            }
            StatementKind::Match { arms, .. } => arms.iter().any(|arm| Self::can_leave(&arm.body, loops)),
            StatementKind::While { body, .. }
            | StatementKind::ForRange { body, .. }
            | StatementKind::ForEach { body, .. } => Self::can_leave(body, loops + 1),
            _ => false,
        })
    }

    /// Whether a statement always leaves its block, by `return`, `break` or `fail`.
    fn leaves(statement: &Statement) -> bool {
        match &statement.kind {
            StatementKind::Return(_) | StatementKind::Break(_) | StatementKind::Fail(_) => true,
            StatementKind::If { branches, otherwise: Some(otherwise) } => {
                branches.iter().all(|(_, block)| Self::block_leaves(block)) && Self::block_leaves(otherwise)
            }
            StatementKind::Match { arms, .. } => {
                !arms.is_empty() && arms.iter().all(|arm| Self::block_leaves(&arm.body))
            }
            _ => false,
        }
    }

    /// Whether a block always leaves: one of its lines does. A line after that one has its own message.
    fn block_leaves(block: &Block) -> bool {
        block.iter().any(Self::leaves)
    }

    fn statement(&mut self, statement: &syntax::Statement<'a>) -> Option<Statement> {
        let place = statement.place;
        // trace: D239. What this line works out, it settled; a procedure it calls may be checked meanwhile.
        let around = std::mem::replace(&mut self.program.types.line, place);
        let checked = self.statement_here(statement);
        self.program.types.line = around;
        checked
    }

    #[allow(clippy::too_many_lines)] // one case per kind of statement
    fn statement_here(&mut self, statement: &syntax::Statement<'a>) -> Option<Statement> {
        let place = statement.place;
        let kind = match &statement.kind {
            syntax::StatementKind::Name { marker, name, limits, assign, value, type_note } => {
                let limits = limits.as_ref().map_or(&[][..], |limits| limits.as_slice());
                self.name_statement((*marker, *assign), name, limits, value, type_note.as_deref())?
            }
            syntax::StatementKind::Change { place: target, assign, value } => {
                if *assign == syntax::Assign::Equals {
                    self.refuse_equals_change(target.place);
                }
                self.change(target, value)?
            }
            // trace: D194. The editor's cursor on a line of its own.
            syntax::StatementKind::Expression(expression) if Self::is_cursor(expression) => {
                self.cursor_line_start();
                return None;
            }
            syntax::StatementKind::Expression(expression) => {
                let checked = self.expression(expression, None);
                if !self.program.types.is_error(checked.type_id) {
                    let is_call = matches!(
                        Self::without_handling(&checked).kind,
                        // A call that was refused has had its message already.
                        ExpressionKind::Error
                            | ExpressionKind::Inside { .. }
                            | ExpressionKind::Call { .. }
                            | ExpressionKind::DoorCall { .. }
                            | ExpressionKind::ListAdd { .. }
                            | ExpressionKind::ListRemove { .. }
                            | ExpressionKind::DictRemove { .. }
                    );
                    // trace: D70, Unio D120, D161
                    if !is_call {
                        let found = self.describe(checked.type_id);
                        self.refuse_why(
                            expression.place,
                            format!("this line works out {found}, but nothing uses it"),
                            "a line that only works out a value does nothing; keep the value in a variable, or put it into a mutable one with `<-`.",
                        );
                    } else if !self.program.types.unify(checked.type_id, NOTHING) {
                        let found = self.describe(checked.type_id);
                        self.refuse_why(
                            expression.place,
                            format!("this call gives {found}, but nothing uses it"),
                            "a call that gives a value is used: kept in a variable, passed on, or compared; `unused name = …` drops it on purpose.",
                        );
                    }
                }
                StatementKind::Evaluate(checked)
            }
            syntax::StatementKind::If { branches, otherwise } => {
                let mut checked_branches = Vec::new();
                for (condition, body) in branches {
                    let condition = self.condition(condition, "if");
                    checked_branches.push((condition, self.block(body)));
                }
                let otherwise = otherwise.as_ref().map(|body| self.block(body));
                StatementKind::If { branches: checked_branches, otherwise }
            }
            syntax::StatementKind::While { condition, body } => {
                self.refuse_bin_rat_equality(condition);
                let condition = self.condition(condition, "while");
                self.context.loops.push([None, None]);
                let body = self.block(body);
                self.context.loops.pop();
                StatementKind::While { condition, body }
            }
            syntax::StatementKind::ForEach { item, item_unused, position, position_unused, source, body } => {
                self.for_each(item, (*item_unused, *position_unused), position.as_ref(), source, body)?
            }
            syntax::StatementKind::For { counter, counter_unused, from, end, inclusive, step, body } => {
                self.for_counting(counter, *counter_unused, (from, end, *inclusive, step.as_ref()), body)
            }
            syntax::StatementKind::Match { subject, cases } => self.match_statement(subject, cases),
            syntax::StatementKind::Break(Some(name)) => StatementKind::Break(self.loop_making(name)?),
            syntax::StatementKind::Break(None) => {
                if self.context.loops.is_empty() {
                    // trace: Unio D32
                    self.refuse_why(
                        place,
                        "this `break` isn't inside a loop",
                        "`break` leaves the innermost loop it's in.",
                    );
                    return None;
                }
                StatementKind::Break(0)
            }
            syntax::StatementKind::Return(value) => self.return_statement(value.as_ref(), place)?,
            syntax::StatementKind::Fail(name) => {
                if self.context.procedure.is_none() {
                    // trace: D67
                    self.refuse_why(place, "`fail` hands a failure to a caller, and the top level has none", TOP_LEVEL);
                    return None;
                }
                StatementKind::Fail(self.failure(name.text))
            }
            syntax::StatementKind::Use(value) => {
                let Some(&wanted) = self.context.use_types.last() else {
                    // trace: Unio D40
                    self.refuse_why(
                        place,
                        "this `instead` isn't inside an `otherwise` case",
                        "`instead` gives the value an `otherwise` case carries on with.",
                    );
                    return None;
                };
                let checked = self.expression(value, Some(wanted));
                self.expect(&checked, wanted, "the call it stands in for");
                StatementKind::Use(checked)
            }
        };
        Some(Statement { kind, place })
    }

    /// The call inside any `?`, `??` or `otherwise` around it.
    fn without_handling(expression: &Expression) -> &Expression {
        match &expression.kind {
            ExpressionKind::Try(inner) => Self::without_handling(inner),
            ExpressionKind::Handle { call, .. } | ExpressionKind::Otherwise { call, .. } => {
                Self::without_handling(call)
            }
            _ => expression,
        }
    }

    /// Unifies an expression's type with what's wanted, refusing a mismatch.
    fn expect(&mut self, expression: &Expression, wanted: TypeId, role: &str) -> bool {
        if self.program.types.unify(expression.type_id, wanted) {
            return true;
        }
        let found = self.found(expression.place, expression.type_id);
        let wanted_text = self.describe(wanted);
        // trace: Unio D89: "but" sets what's expected against what was found.
        let mut message = Message::refused(expression.place, format!("{found}, but {role} is {wanted_text}"));
        // trace: D239. A type that came from a name's first use points back at it.
        if let Some(settled) = self.program.types.settled_by(wanted).filter(|settled| settled.line != 0) {
            message = message.with_because(format!("line {} settled that, using it first", settled.line), settled);
        }
        self.messages.push(message);
        false
    }

    /// trace: D241, D242. What was found where something else goes: the value as it's written and what it is, as
    /// "`\"five\"` is text in quotes (`Text`, …)", or "this is …" where it's long or holds a backtick.
    #[cold]
    fn found(&self, place: Place, type_id: TypeId) -> String {
        let line = &self.source_line(place.line);
        let from = place.column.saturating_sub(1) as usize;
        let written: String = line.chars().skip(from).take(place.width as usize).collect();
        let shows = !written.is_empty()
            && place.width <= 40
            && !written.contains(['`', '\n'])
            && !written.starts_with(' ')
            && !written.ends_with(' ');
        if shows {
            format!("`{written}` is {}", self.program.types.describe_shown(type_id))
        } else {
            format!("this is {}", self.describe(type_id))
        }
    }

    /// trace: D16, Unio D187
    fn condition(&mut self, condition: &syntax::Expression<'a>, word: &str) -> Expression {
        let checked = self.expression(condition, Some(BOOL));
        if !self.program.types.unify(checked.type_id, BOOL) {
            let found = self.found(condition.place, checked.type_id);
            let hint = match self.program.types.get(checked.type_id) {
                Type::Int => ", as in `not_eq 0`",
                Type::BinRat => ", as in `not_eq 0.0`",
                _ => "",
            };
            self.refuse_why(
                condition.place,
                format!("`{word}` checks what's true or false (`Bool`), but {found}"),
                &format!("a number or text doesn't stand for true or false; compare it{hint}."),
            );
        }
        checked
    }

    /// trace: Unio D184: `eq` and `not_eq` between two `BinRat`s are refused in a `while` condition.
    fn refuse_bin_rat_equality(&mut self, condition: &syntax::Expression<'a>) {
        match &condition.kind {
            syntax::ExpressionKind::Binary { operator, left, right, operator_place } => {
                if matches!(operator, syntax::BinaryOperator::Equal | syntax::BinaryOperator::NotEqual) {
                    let saved = self.messages.len();
                    let left_type = self.peek_type(left);
                    let right_type = self.peek_type(right);
                    self.messages.truncate(saved);
                    if left_type == Some(BIN_RAT) && right_type == Some(BIN_RAT) {
                        self.refuse_why(
                            *operator_place,
                            format!("`{}` compares two numbers written with a point in a `while` condition", operator.text()),
                            "such a number (`BinRat`, IEEE 754 binary64) that changes each pass rarely lands exactly on a value, so the loop could never \
                             stop; `<`, `>`, `at_least` or `at_most` say \"until it reaches\".",
                        );
                    }
                }
                self.refuse_bin_rat_equality(left);
                self.refuse_bin_rat_equality(right);
            }
            syntax::ExpressionKind::Unary { operand, .. } => self.refuse_bin_rat_equality(operand),
            syntax::ExpressionKind::Group(inner) => self.refuse_bin_rat_equality(inner),
            _ => {}
        }
    }

    /// The type of a simple expression, when it's plain to see: a literal or an existing name.
    fn peek_type(&mut self, expression: &syntax::Expression<'a>) -> Option<TypeId> {
        match &expression.kind {
            syntax::ExpressionKind::BinRat { .. } => Some(BIN_RAT),
            syntax::ExpressionKind::Int(_) => Some(INT),
            syntax::ExpressionKind::Group(inner) => self.peek_type(inner),
            syntax::ExpressionKind::Unary { operator: syntax::UnaryOperator::Negate, operand } => {
                self.peek_type(operand)
            }
            syntax::ExpressionKind::Name(name) => {
                let id = self.context.scopes.iter().rev().find_map(|scope| scope.get(name).copied()).or_else(|| {
                    if self.context.procedure.is_some() { self.globals.get(name).copied() } else { None }
                })?;
                Some(self.program.types.resolve(self.variable_type(id)))
            }
            syntax::ExpressionKind::Binary { operator, left, .. } if operator.is_maths() => self.peek_type(left),
            _ => None,
        }
    }

    /// `name = value`, `unused name = value` and `mut name <- value`, each making a name, with its limits when it has any;
    /// or `name <- value`, which only changes one (D2, D3, D56, D237, D239).
    fn name_statement(
        &mut self,
        (marker, assign): (syntax::Marker, syntax::Assign),
        name: &syntax::Word<'a>,
        limits: &[Setting<'a>],
        value: &syntax::Expression<'a>,
        type_note: Option<&(String, Place)>,
    ) -> Option<StatementKind> {
        let existing = self.lookup(name.text, name.place);
        if marker == syntax::Marker::None
            && limits.is_empty()
            && let Some(existing) = existing
        {
            if assign == syntax::Assign::Arrow {
                return self.set(existing, name, value);
            }
            if self.variable(existing).is_some_and(|variable| variable.mutable) {
                // trace: D237. `hp = 20` where `hp` can change has one fix, `hp <- 20`.
                self.refuse_equals_change(name.place);
                return self.set(existing, name, value);
            }
        }
        if let Some(existing) = existing {
            self.refuse_existing(name, existing);
            return None;
        }
        let no_such_name = self.refuse_wrong_making(marker, assign, name, value);
        let name_is_free = self.check_new_name(name);
        // trace: D147. A name being made has no value yet, so `_` means nothing in its value.
        let outer = self.current.take();
        let made = self.made_value(name, limits, value);
        self.current = outer;
        let (checked, type_id) = made?;
        if self.program.types.resolve(checked.type_id) == NOTHING {
            // trace: Unio D38
            self.refuse_why(
                value.place,
                "this gives nothing, so there's no value for the variable",
                "a procedure that gives nothing back can't be used as a value.",
            );
            return None;
        }
        if !name_is_free {
            return None;
        }
        let at_top_level =
            self.context.procedure.is_none() && self.context.scopes.len() == 1 + usize::from(self.in_several_files());
        let id = match self.globals.get(name.text).copied() {
            Some(global) if at_top_level => {
                let variable_type = self.variable_type(global);
                self.program.types.unify(variable_type, type_id);
                let ranged = self.program.types.limits(type_id).is_some();
                if let Some(variable) = self.program.variables.get_mut(global.0 as usize) {
                    // trace: D128. A ranged name keeps its limits, which its plain type, worked out, doesn't carry.
                    if ranged {
                        variable.type_id = type_id;
                    }
                    variable.mutable = marker == syntax::Marker::Mut;
                    variable.marked_unused = marker == syntax::Marker::Unused;
                    variable.place = name.place;
                }
                self.made.insert(global);
                global
            }
            _ => self.new_variable(Variable {
                name: name.text.to_owned(),
                type_id,
                kind: VariableKind::Named,
                mutable: marker == syntax::Marker::Mut,
                changed: false,
                marked_unused: marker == syntax::Marker::Unused,
                read: false,
                top_level: false,
                captured: false,
                made_at: 0,
                place: name.place,
            }),
        };
        self.declare(name.text, id);
        if no_such_name {
            self.mark_read(id);
        }
        if marker == syntax::Marker::Mut && assign == syntax::Assign::Equals {
            self.wrong_makings.push(WrongMaking { name: name.place, variable: id });
        }
        // trace: D208. Checked once every type is worked out.
        if let Some((note, place)) = type_note {
            self.type_notes.push((id, note.clone(), *place));
        }
        Some(StatementKind::Make { variable: id, value: checked })
    }

    /// A new name's value and its type, with the name's limits when it has any (D239): a list's shape its value, a number
    /// lands in its range. An empty `{}` or a `Maybe.none` leaves what it holds open, for its first use to settle.
    fn made_value(
        &mut self,
        name: &syntax::Word<'a>,
        limits: &[Setting<'a>],
        value: &syntax::Expression<'a>,
    ) -> Option<(Expression, TypeId)> {
        let limits: Vec<&Setting<'a>> = limits.iter().collect();
        let of_list = limits.first().is_some_and(|(path, _)| path.first().is_some_and(|word| word.text == "len"));
        let (checked, type_id) = if limits.is_empty() {
            let checked = self.expression(value, None);
            let type_id = checked.type_id;
            (checked, type_id)
        } else if of_list {
            let limit = self.list_limit(&limits, name.place);
            let item = self.program.types.fresh();
            let wanted = limit.map_or(ERROR, |limit| self.list_type(item, limit));
            let checked = self.expression(value, Some(wanted));
            self.expect(&checked, wanted, &format!("`{}`", name.text));
            (checked, wanted)
        } else {
            let checked = self.expression(value, None);
            if self.program.types.is_open(checked.type_id) {
                self.not_built(name.place, "a limit on a value whose type a later line settles (D239) isn't");
                return None;
            }
            let ranged = self.ranged_type(checked.type_id, &limits, name.place);
            (self.land(checked, ranged), ranged)
        };
        if !self.program.types.is_settled(type_id) {
            self.program.types.wait_for(type_id);
        }
        Some((checked, type_id))
    }

    /// trace: D235, D237. The wrong one of `=` and `<-` where a name is made. Gives whether the line was a `<-` with nothing
    /// to change, whose name is made all the same, and counts as read, so its uses aren't refused as well.
    fn refuse_wrong_making(
        &mut self,
        marker: syntax::Marker,
        assign: syntax::Assign,
        name: &syntax::Word<'a>,
        value: &syntax::Expression<'a>,
    ) -> bool {
        if assign == syntax::Assign::Equals {
            // A name that's right to make with `=`, or a `mut` one whose fix waits until every change is known.
            return false;
        }
        match marker {
            syntax::Marker::None => {
                let line: Vec<char> = self.source_line(value.place.line).chars().collect();
                let from = value.place.column.saturating_sub(1) as usize;
                let written: String = line.get(from..).unwrap_or(&[]).iter().take(value.place.width as usize).collect();
                let written = if written.contains('`') || value.place.line != name.place.line || written.is_empty() {
                    "value".to_owned()
                } else {
                    written
                };
                self.refuse_why(
                    name.place,
                    format!("there's no variable `{}` to change", name.text),
                    &format!(
                        "`name <- value` changes a mutable variable. A new one is made with `=`, as `{} = {written}`.",
                        name.text
                    ),
                );
                true
            }
            syntax::Marker::Unused => {
                let symbol = self.symbol_after(name.place);
                let mut message = Message::refused(symbol, "a name that never changes is made with `=`")
                    .with_why("`=` says what a name is, for good, and `<-` puts a value into one that can change, made with `mut`.");
                if let Some(fixed) = self.with_symbol(symbol, "=") {
                    message = message.with_fix(fixed);
                }
                self.messages.push(message);
                false
            }
            syntax::Marker::Mut => false,
        }
    }

    /// trace: D237. Each name made with `mut` and `=`: one that's changed somewhere is made with `<-`, and one that never
    /// is without `mut`, so there's exactly one fix.
    fn fix_wrong_makings(&mut self) {
        for WrongMaking { name, variable } in std::mem::take(&mut self.wrong_makings) {
            let symbol = self.symbol_after(name);
            let Some(found) = self.variable(variable) else { continue };
            let changed = found.changed;
            let mut message = Message::refused(symbol, "a name made with `mut` takes its value with `<-`").with_why(
                "`=` says what a name is, for good, and `<-` puts a value into one that can change, made with `mut`.",
            );
            let fixed = if changed {
                self.with_symbol(symbol, "<-")
            } else {
                let line = self.source_line(name.line);
                let before: String = line.chars().take(name.column.saturating_sub(1) as usize).collect();
                let after: String = line.chars().skip(name.column.saturating_sub(1) as usize).collect();
                before.rfind("mut ").map(|start| {
                    format!("{}{}{after}", before.get(..start).unwrap_or(""), before.get(start + 4..).unwrap_or(""))
                })
            };
            if let Some(fixed) = fixed {
                message = message.with_fix(fixed);
            }
            self.messages.push(message);
        }
    }

    /// trace: D237. A change written with `=`, refused with the same line and `<-` as the fix.
    #[cold]
    fn refuse_equals_change(&mut self, target: Place) {
        let symbol = self.symbol_after(target);
        let mut message = Message::refused(target.to(symbol), "a change is written with `<-`")
            .with_why("`=` says what a name is, for good, and `<-` puts a value into one that can change.");
        if let Some(fixed) = self.with_symbol(symbol, "<-") {
            message = message.with_fix(fixed);
        }
        self.messages.push(message);
    }

    /// Where the `=` or `<-` after a name or a part of one is, past its limits: the first one outside text on its line.
    #[cold]
    fn symbol_after(&self, target: Place) -> Place {
        let line: Vec<char> = self.source_line(target.line).chars().collect();
        let start = (target.column + target.width).saturating_sub(1) as usize;
        let mut in_text = false;
        let mut at = start;
        while let Some(&character) = line.get(at) {
            let width = match character {
                '"' => {
                    in_text = !in_text;
                    0
                }
                '\\' if in_text => {
                    at += 1;
                    0
                }
                '=' if !in_text => 1,
                '<' if !in_text && line.get(at + 1) == Some(&'-') => 2,
                _ => 0,
            };
            if width > 0 {
                return Place::new(target.line, u32::try_from(at + 1).unwrap_or(u32::MAX), width);
            }
            at += 1;
        }
        target
    }

    /// The line with the `=` or `<-` at `place` written as `symbol`.
    #[cold]
    fn with_symbol(&self, place: Place, symbol: &str) -> Option<String> {
        let mut line: Vec<char> = self.source_line(place.line).chars().collect();
        let from = place.column.checked_sub(1)? as usize;
        let to = from + place.width as usize;
        if to > line.len() {
            return None;
        }
        line.splice(from..to, symbol.chars());
        Some(line.into_iter().collect())
    }

    /// trace: D208. Each type note names its name's type, so it can't go stale.
    fn check_type_notes(&mut self) {
        for (variable, note, place) in std::mem::take(&mut self.type_notes) {
            let Some(found) = self.variable(variable) else { continue };
            let (name, type_id) = (found.name.clone(), found.type_id);
            if self.program.types.is_error(type_id) || !self.program.types.is_settled(type_id) {
                continue;
            }
            let written = self.program.types.written(type_id);
            if note == written {
                continue;
            }
            let line = self.source_line(place.line);
            let at = line.char_indices().nth(place.column.saturating_sub(1) as usize).map_or(line.len(), |(at, _)| at);
            let fixed = format!("{}\\\\ {written}", line.get(..at).unwrap_or(""));
            self.messages.push(
                Message::refused(place, format!("this note doesn't give `{name}`'s type"))
                    .with_fix(fixed)
                    .with_why("a type note gives the type of the name its line makes, so it can't go stale."),
            );
        }
    }

    /// Whether `variable` may be changed here, refusing when it may not (D2, Unio D147, D173).
    fn check_changeable(&mut self, variable: VariableId, name: &str, place: Place) -> bool {
        if self.refuse_changing_taken(name, variable, place) {
            return false;
        }
        let Some(found) = self.variable(variable) else { return false };
        let (kind, mutable, made_place) = (found.kind, found.mutable, found.place);
        if self.context.iterating.contains(&variable) {
            // trace: Unio D173
            self.refuse_why(
                place,
                format!("`{name}` is being gone through by a `for_each`, so it can't change here"),
                "what a `for_each` goes through can't change inside it.",
            );
            return false;
        }
        if mutable {
            if let Some(found) = self.program.variables.get_mut(variable.0 as usize) {
                found.changed = true;
            }
            return true;
        }
        // trace: D2, D237. A name made with `=` is refused where it's made, with that line made with `mut` and `<-` as
        // the fix; the others can never change, and their `why:` says so.
        if kind == VariableKind::Named {
            let line = self.source_line(made_place.line);
            let at =
                line.char_indices().nth(made_place.column.saturating_sub(1) as usize).map_or(line.len(), |(at, _)| at);
            let made = line.get(at..).unwrap_or("").replacen(" = ", " <- ", 1);
            let fixed = format!("{}mut {made}", line.get(..at).unwrap_or(""));
            let already = self
                .messages
                .iter()
                .any(|message| message.place == made_place && message.fix.as_deref() == Some(fixed.as_str()));
            if !already {
                self.messages.push(
                    Message::refused(made_place, format!("`{name}` can't be given a new value"))
                        .with_fix(fixed)
                        .with_because(format!("line {} gives it a new value", place.line), place)
                        .with_why("a variable changes only when it's mutable, made with `mut` and `<-`."),
                );
            }
            return false;
        }
        let (because, why) = match kind {
            VariableKind::Parameter => (
                format!("line {} makes it a parameter", made_place.line),
                "a parameter never changes; a mutable variable made from it can.",
            ),
            VariableKind::LoopItem | VariableKind::LoopPosition => (
                format!("line {} makes it for each pass of the loop", made_place.line),
                "a `for_each`'s variables never change; each pass gives them their next values.",
            ),
            VariableKind::LoopCounter => (
                format!("line {} makes it for each pass of the loop", made_place.line),
                "a `for`'s counter never changes; each pass gives it the next number.",
            ),
            VariableKind::CaseValue | VariableKind::Named => (
                format!("line {} takes it out of a case", made_place.line),
                "a value taken out of a case never changes; a mutable variable made from it can.",
            ),
        };
        self.messages.push(
            Message::refused(place, format!("`{name}` can't be given a new value"))
                .with_because(because, made_place)
                .with_why(why),
        );
        false
    }

    /// `name <- value` where `name` already exists: a change (D2, D237).
    fn set(
        &mut self,
        variable: VariableId,
        name: &syntax::Word<'a>,
        value: &syntax::Expression<'a>,
    ) -> Option<StatementKind> {
        let changeable = self.check_changeable(variable, name.text, name.place);
        let wanted = self.variable_type(variable);
        // trace: D147. `_` is the name's value.
        let current = Expression { kind: ExpressionKind::Variable(variable), type_id: wanted, place: name.place };
        let checked = self.with_current(current, |checker| checker.expression(value, Some(wanted)));
        self.expect(&checked, wanted, &format!("`{}`", name.text));
        let checked = self.land(checked, wanted);
        changeable.then_some(StatementKind::Set { variable, value: checked })
    }

    /// `name'field <- value`, `name[pos: n] <- value` and `name[key: k] <- value` (D27, D32, D237, Unio D80).
    #[allow(clippy::too_many_lines)] // a field, an item and a key, each checked and landed
    fn change(&mut self, target: &syntax::Expression<'a>, value: &syntax::Expression<'a>) -> Option<StatementKind> {
        self.check_marks(target);
        let (receiver, step) = match &target.kind {
            syntax::ExpressionKind::Member { receiver, name, .. } => (receiver, Step::Field(name)),
            syntax::ExpressionKind::Bracketed { receiver, entries } => (receiver, Step::Reach(entries)),
            _ => return None,
        };
        // trace: D62. The change is made to a name's own value, or to a part of it reached through fields and places.
        let (variable, described, changeable, way) = if let syntax::ExpressionKind::Name(name) = &receiver.kind {
            let Some(variable) = self.lookup(name, receiver.place) else {
                self.refuse(receiver.place, format!("there's no variable `{name}` here"));
                return None;
            };
            (variable, format!("`{name}`"), self.check_changeable(variable, name, receiver.place), None)
        } else {
            let (way, described, changeable) = self.way_in(receiver)?;
            (way.part, described, changeable, Some(way))
        };
        let mut way = way;
        let mut variable = variable;
        // trace: D147. A position or key `_` reads through is worked out once, under a hidden name, so a change to a
        // name's own item uses a way in with no steps, which works out what it needs before it's taken (D62).
        if way.is_none() && matches!(step, Step::Reach(_)) && uses_current(value) {
            let part = self.hidden(self.variable_type(variable), receiver.place, true);
            way = Some(Inside { lets: Vec::new(), root: variable, steps: Vec::new(), types: Vec::new(), part });
            variable = part;
        }
        // trace: D147. What `_` reads starts from the name, or from the part reached the way the change reaches it.
        let base = match &way {
            Some(way) => self.way_read(way, target.place),
            None => Expression {
                kind: ExpressionKind::Variable(variable),
                type_id: self.variable_type(variable),
                place: target.place,
            },
        };
        let name = described.as_str();
        let open = self.variable_type(variable);
        self.work_out_from_step(open, &step);
        let variable_type = self.program.types.resolve(self.variable_type(variable));
        let kind = self.program.types.get(variable_type).clone();
        let statement = match step {
            Step::Field(field) => {
                let Type::Record(record) = kind else {
                    if !matches!(kind, Type::Error) {
                        let found = self.describe(variable_type);
                        self.refuse(field.place, format!("{name} is {found}, which has no fields to change"));
                    }
                    return None;
                };
                let field_type = self
                    .program
                    .types
                    .records
                    .get(record as usize)
                    .and_then(|record| record.fields.iter().find(|(known, _)| *known == field.text))
                    .map(|(_, field_type)| *field_type);
                let Some(field_type) = field_type else {
                    let found = self.describe(variable_type);
                    self.refuse(field.place, format!("{found} has no field `{}`", field.text));
                    return None;
                };
                let current = Expression {
                    kind: ExpressionKind::Member { receiver: Box::new(base), name: field.text.to_owned() },
                    type_id: field_type,
                    place: target.place,
                };
                let checked = self.with_current(current, |checker| checker.expression(value, Some(field_type)));
                self.expect(&checked, field_type, &format!("the field `{}`", field.text));
                let checked = self.land(checked, field_type);
                StatementKind::SetField { variable, field: field.text.to_owned(), value: checked }
            }
            Step::Reach(entries) => {
                let [entry] = entries else {
                    self.refuse(target.place, "an item is reached with one of `pos:`, `offset:` or `key:`");
                    return None;
                };
                let label = entry.label.as_ref().map(|label| label.text);
                let kind = self.open_item(kind, variable_type, label, target.place, name);
                match (kind, label) {
                    (Type::List { item, .. } | Type::Array { item, .. }, Some(label @ ("pos" | "offset"))) => {
                        let index = self.expression(&entry.value, Some(INT));
                        self.expect(&index, INT, &format!("`{label}:`"));
                        let index = self.worked_out_once(index, way.as_mut(), value);
                        let current = Expression {
                            kind: ExpressionKind::Item {
                                receiver: Box::new(base),
                                index: Box::new(index.clone()),
                                zero_based: label == "offset",
                            },
                            type_id: item,
                            place: target.place,
                        };
                        let checked = self.with_current(current, |checker| checker.expression(value, Some(item)));
                        self.expect(&checked, item, "an item of the list");
                        let checked = self.land(checked, item);
                        StatementKind::SetItem { variable, index, zero_based: label == "offset", value: checked }
                    }
                    (Type::Dict { key, value: value_type }, Some("key")) => {
                        let checked_key = self.expression(&entry.value, Some(key));
                        self.expect(&checked_key, key, "the dictionary's key");
                        let checked_key = self.worked_out_once(checked_key, way.as_mut(), value);
                        // A key may be missing, so `_` here fails with `missing` as the lookup does (D32).
                        let current = Expression {
                            kind: ExpressionKind::Lookup { dict: Box::new(base), key: Box::new(checked_key.clone()) },
                            type_id: value_type,
                            place: target.place,
                        };
                        let checked = self.with_current(current, |checker| checker.expression(value, Some(value_type)));
                        self.expect(&checked, value_type, "the dictionary's value");
                        let checked = self.land(checked, value_type);
                        StatementKind::SetKey { variable, key: checked_key, value: checked }
                    }
                    // trace: D5. A `key:` worked out a `Dict` before this, and a place an item; anything else is
                    // refused once the type is known.
                    (Type::Error | Type::Variable(_), _) => return None,
                    (Type::List { .. } | Type::Array { .. }, _) => {
                        // trace: Unio D75
                        self.refuse_why(
                            target.place,
                            "a list's item is reached with `pos:` or `offset:`",
                            "`pos:` counts from 1 and `offset:` from 0, so a bare number is never guessed at.",
                        );
                        return None;
                    }
                    (Type::Dict { .. }, _) => {
                        self.refuse(target.place, "a dictionary's value is reached with `key:`");
                        return None;
                    }
                    _ => {
                        let found = self.describe(variable_type);
                        self.refuse(target.place, format!("{name} is {found}, which has no items to change"));
                        return None;
                    }
                }
            }
        };
        if !changeable {
            return None;
        }
        let Some(way) = way else { return Some(statement) };
        Some(self.change_inside(way, statement, target.place))
    }

    /// Checks with `_` reading `current`, as it does in the value of a `<-` that changes something (D147).
    fn with_current<T>(&mut self, current: Expression, check: impl FnOnce(&mut Self) -> T) -> T {
        let outer = self.current.replace(current);
        let checked = check(self);
        self.current = outer;
        checked
    }

    /// The part a way reaches, read through the way's steps, whose places are already worked out under hidden
    /// names, so reading it runs nothing more (D62, D147).
    fn way_read(&self, way: &Inside, place: Place) -> Expression {
        let mut read =
            Expression { kind: ExpressionKind::Variable(way.root), type_id: self.variable_type(way.root), place };
        for (position, step) in way.steps.iter().enumerate() {
            let type_id = way.types.get(position + 1).copied().unwrap_or_else(|| self.variable_type(way.part));
            let kind = match step {
                PathStep::Field(name) => ExpressionKind::Member { receiver: Box::new(read), name: name.clone() },
                PathStep::Item { index, zero_based } => ExpressionKind::Item {
                    receiver: Box::new(read),
                    index: Box::new(index.clone()),
                    zero_based: *zero_based,
                },
            };
            read = Expression { kind, type_id, place };
        }
        read
    }

    /// A change's own position or key, when `_` reads through it, worked out once under a hidden name on the way in
    /// (D147). A change whose value uses `_` always has a way in here.
    fn worked_out_once(
        &mut self,
        reach: Expression,
        way: Option<&mut Inside>,
        value: &syntax::Expression<'a>,
    ) -> Expression {
        match way {
            Some(way) if uses_current(value) => self.hoist(reach, &mut way.lets),
            _ => reach,
        }
    }

    /// Wraps a change in the way to the part it's made in, with what it needs worked out before the way in is
    /// taken (D62).
    fn change_inside(&mut self, mut way: Inside, statement: StatementKind, place: Place) -> StatementKind {
        let change = match statement {
            StatementKind::SetField { variable, field, value } => {
                StatementKind::SetField { variable, field, value: self.hoist(value, &mut way.lets) }
            }
            StatementKind::SetItem { variable, index, zero_based, value } => {
                let index = self.hoist(index, &mut way.lets);
                StatementKind::SetItem { variable, index, zero_based, value: self.hoist(value, &mut way.lets) }
            }
            StatementKind::SetKey { variable, key, value } => {
                let key = self.hoist(key, &mut way.lets);
                StatementKind::SetKey { variable, key, value: self.hoist(value, &mut way.lets) }
            }
            other => other,
        };
        StatementKind::Inside { path: way, change: Box::new(Statement { kind: change, place }) }
    }

    /// trace: D5, D62. With a value's type not worked out yet, a change at `pos:` or `offset:` says it's a list or an
    /// array, either of which is changed the same way; which one, and the item's type, are settled once a later line
    /// says. Gives the kind to change through.
    fn open_item(&mut self, kind: Type, subject: TypeId, label: Option<&str>, place: Place, what: &str) -> Type {
        if !matches!(kind, Type::Variable(_)) || !matches!(label, Some("pos" | "offset")) {
            return kind;
        }
        let item = self.program.types.fresh();
        self.require(subject, Requirement::ChangedItem { item }, place, what);
        Type::List { item, max: None }
    }

    /// trace: D5. With a value's type not worked out yet, a step into it can say what it must be: a field only one
    /// record has makes it that record, and a `key:` makes it a `Dict`. A place, `pos:` or `offset:`, doesn't say
    /// whether it's a list or an array, so that's left alone.
    fn work_out_from_step(&mut self, type_id: TypeId, step: &Step) {
        if !matches!(self.program.types.get(type_id), Type::Variable(_)) {
            return;
        }
        match step {
            Step::Field(field) => {
                let mut with_field = (0u32..)
                    .zip(&self.program.types.records)
                    .filter(|(_, record)| record.fields.iter().any(|(known, _)| *known == field.text))
                    .map(|(index, _)| index);
                if let (Some(only), None) = (with_field.next(), with_field.next()) {
                    let record = self.program.types.intern(Type::Record(only));
                    self.program.types.unify(type_id, record);
                }
            }
            Step::Reach(entries) => {
                if let [entry] = entries
                    && entry.label.as_ref().is_some_and(|label| label.text == "key")
                {
                    let (key, value) = (self.program.types.fresh(), self.program.types.fresh());
                    let dict = self.program.types.dict(key, value);
                    self.program.types.unify(type_id, dict);
                }
            }
        }
    }

    /// trace: D5. With a `match`'s value not worked out yet, its cases say what it must be: `some` and `none` make
    /// it a `Maybe`, and cases only one `one_of` has make it that `one_of`.
    fn work_out_from_cases(&mut self, type_id: TypeId, cases: &[syntax::MatchCase<'a>]) {
        if !matches!(self.program.types.get(type_id), Type::Variable(_)) || cases.is_empty() {
            return;
        }
        if cases.iter().all(|case| case.name.text == "some" || case.name.text == "none") {
            let inner = self.program.types.fresh();
            let maybe = self.program.types.maybe(inner);
            self.program.types.unify(type_id, maybe);
            return;
        }
        let mut with_cases = (0u32..)
            .zip(&self.program.types.one_ofs)
            .filter(|(_, one_of)| {
                cases.iter().all(|case| one_of.cases.iter().any(|known| known.name == case.name.text))
            })
            .map(|(index, _)| index);
        if let (Some(only), None) = (with_cases.next(), with_cases.next()) {
            let one_of = self.program.types.intern(Type::OneOf(only));
            self.program.types.unify(type_id, one_of);
        }
    }

    /// A hidden name, for a value worked out ahead of a change or for the part being changed (D62).
    #[cold]
    fn hidden(&mut self, type_id: TypeId, place: Place, mutable: bool) -> VariableId {
        self.new_variable(Variable {
            name: String::new(),
            type_id,
            kind: VariableKind::Named,
            mutable,
            // A hidden name is Lohk's own, never the script's to answer for.
            changed: true,
            marked_unused: false,
            read: true,
            top_level: false,
            captured: false,
            made_at: 0,
            place,
        })
    }

    /// Puts a value under a hidden name, to be worked out ahead of a change to a part (D62). A plain value or a
    /// name stays as it is: reading it runs nothing.
    pub(super) fn hoist(&mut self, value: Expression, lets: &mut Vec<(VariableId, Expression)>) -> Expression {
        if matches!(
            value.kind,
            ExpressionKind::Error
                | ExpressionKind::Int(_)
                | ExpressionKind::BinRat(_)
                | ExpressionKind::Bool(_)
                | ExpressionKind::Text(_)
                | ExpressionKind::Variable(_)
        ) {
            return value;
        }
        let (type_id, place) = (value.type_id, value.place);
        let hidden = self.hidden(type_id, place, false);
        lets.push((hidden, value));
        Expression { kind: ExpressionKind::Variable(hidden), type_id, place }
    }

    /// The name a change starts from and the steps written after it, outermost first (D62).
    fn written_way<'w>(&mut self, receiver: &'w syntax::Expression<'a>) -> Option<WrittenWay<'w, 'a>> {
        let mut written = Vec::new();
        let mut current = receiver;
        loop {
            match &current.kind {
                syntax::ExpressionKind::Name(name) => {
                    written.reverse();
                    return Some((name, current.place, written));
                }
                syntax::ExpressionKind::Member { receiver, name, .. } => {
                    written.push((Step::Field(name), current.place));
                    current = receiver;
                }
                syntax::ExpressionKind::Bracketed { receiver, entries } => {
                    written.push((Step::Reach(entries), current.place));
                    current = receiver;
                }
                _ => {
                    self.refuse_why(
                        current.place,
                        "a change reaches into a mutable variable, and this isn't a variable",
                        "a change is a variable changing its own value.",
                    );
                    return None;
                }
            }
        }
    }

    /// The way from a `mut` name to a part of it, through fields and places (D62): the way, how to speak of the
    /// part in a message, and whether the name can change here.
    pub(super) fn way_in(&mut self, receiver: &syntax::Expression<'a>) -> Option<(Inside, String, bool)> {
        self.check_marks(receiver);
        let (name, name_place, written) = self.written_way(receiver)?;
        let Some(root) = self.lookup(name, name_place) else {
            self.refuse(name_place, format!("there's no variable `{name}` here"));
            return None;
        };
        let changeable = self.check_changeable(root, name, name_place);
        let mut way = Inside { lets: Vec::new(), root, steps: Vec::new(), types: Vec::new(), part: root };
        let mut reached = self.program.types.resolve(self.variable_type(root));
        for (step, place) in written {
            self.work_out_from_step(reached, &step);
            reached = self.program.types.resolve(reached);
            let kind = self.program.types.get(reached).clone();
            let found = self.describe(reached);
            way.types.push(reached);
            match step {
                Step::Field(field) => {
                    let Type::Record(record) = kind else {
                        if !matches!(kind, Type::Error) {
                            self.refuse(field.place, format!("this is {found}, which has no fields"));
                        }
                        return None;
                    };
                    let field_type = self
                        .program
                        .types
                        .records
                        .get(record as usize)
                        .and_then(|record| record.fields.iter().find(|(known, _)| *known == field.text))
                        .map(|(_, field_type)| *field_type);
                    let Some(field_type) = field_type else {
                        self.refuse(field.place, format!("{found} has no field `{}`", field.text));
                        return None;
                    };
                    way.steps.push(PathStep::Field(field.text.to_owned()));
                    reached = self.program.types.resolve(field_type);
                }
                Step::Reach(entries) => {
                    let [entry] = entries else {
                        self.refuse(place, "an item is reached with one of `pos:`, `offset:` or `key:`");
                        return None;
                    };
                    let label = entry.label.as_ref().map(|label| label.text);
                    let kind = self.open_item(kind, reached, label, place, "this");
                    match (kind, label) {
                        (Type::List { item, .. } | Type::Array { item, .. }, Some(label @ ("pos" | "offset"))) => {
                            let index = self.expression(&entry.value, Some(INT));
                            self.expect(&index, INT, &format!("`{label}:`"));
                            let index = self.hoist(index, &mut way.lets);
                            way.steps.push(PathStep::Item { index, zero_based: label == "offset" });
                            reached = self.program.types.resolve(item);
                        }
                        (Type::Dict { .. }, _) => {
                            // trace: D90. A missing key would have nowhere to be dealt with.
                            self.refuse_why(
                                place,
                                "a change can't go through a key of pairs (`Dict`) on its way, since the key might be missing",
                                "a lookup is dealt with on its own line: the value is taken out, as `mut north <- shops[key: \"north\"] ?? crash`, changed, and put back, as `shops[key: \"north\"] <- north`.",
                            );
                            return None;
                        }
                        (Type::Error | Type::Variable(_), _) => return None,
                        (Type::List { .. } | Type::Array { .. }, _) => {
                            // trace: Unio D75
                            self.refuse_why(
                                place,
                                "a list's item is reached with `pos:` or `offset:`",
                                "`pos:` counts from 1 and `offset:` from 0, so a bare number is never guessed at.",
                            );
                            return None;
                        }
                        _ => {
                            self.refuse(place, format!("this is {found}, which has no items"));
                            return None;
                        }
                    }
                }
            }
        }
        way.part = self.hidden(reached, receiver.place, true);
        Some((way, format!("this part of `{name}`"), changeable))
    }

    /// trace: D6, Unio D57
    fn return_statement(&mut self, value: Option<&syntax::Expression<'a>>, place: Place) -> Option<StatementKind> {
        let Some(procedure) = self.context.procedure else {
            // trace: D67
            self.refuse_why(place, "`return` hands a value to a caller, and the top level has none", TOP_LEVEL);
            return None;
        };
        let result = self.program.procedure(procedure).map_or(ERROR, |procedure| procedure.result);
        let disagree = "every `return` in a procedure must agree.";
        let written = self.procedure_syntax.get(procedure.0 as usize).is_some_and(|syntax| syntax.result.is_some());
        if let Some(value) = value
            && !written
        {
            // trace: D81. The header says what a procedure gives back.
            let checked = self.expression(value, None);
            let found = self.program.types.written(checked.type_id);
            let header =
                self.procedure_syntax.get(procedure.0 as usize).map_or(Place::default(), |syntax| syntax.place);
            let mut message = Message::refused(
                value.place,
                format!(
                    "this `return` gives back {}, but the procedure's first line doesn't say so",
                    self.describe(checked.type_id)
                ),
            )
            .with_because(format!("line {} is its first line", header.line), header)
            .with_why(
                "a procedure that gives back a value writes its type after `->`, as `proc double(a : Int) -> Int`.",
            );
            if !self.program.types.is_error(checked.type_id) && self.program.types.is_settled(checked.type_id) {
                message = message.with_fix(header_with(&self.source_line(header.line), &format!(" {found}"), None));
            }
            self.messages.push(message);
            return None;
        }
        if let Some(value) = value {
            if self.context.returned_value == Some(false) {
                self.refuse_why(value.place, "this `return` gives a value, but an earlier one gives none", disagree);
                return None;
            }
            self.context.returned_value = Some(true);
            let checked = self.expression(value, Some(result));
            let checked = self.land(checked, result);
            if self.program.types.resolve(checked.type_id) == NOTHING {
                self.refuse_why(
                    value.place,
                    "this gives nothing, so there's nothing to return",
                    "a procedure that gives nothing back can't be used as a value.",
                );
                return None;
            }
            if !self.program.types.unify(checked.type_id, result) {
                let found = self.describe(checked.type_id);
                let wanted = self.describe(result);
                self.refuse_why(
                    value.place,
                    format!("this `return` gives {found}, but the procedure gives {wanted}"),
                    disagree,
                );
            }
            Some(StatementKind::Return(Some(checked)))
        } else {
            if self.context.returned_value == Some(true) || !self.program.types.unify(result, NOTHING) {
                self.refuse_why(place, "this `return` gives no value, but the procedure gives one", disagree);
                return None;
            }
            self.context.returned_value = Some(false);
            Some(StatementKind::Return(None))
        }
    }

    /// trace: D22, D33, Unio D170 to D174
    #[allow(clippy::too_many_lines)] // a range and a list take the same line, read here in one place
    fn for_each(
        &mut self,
        item: &syntax::Word<'a>,
        (item_unused, position_unused): (bool, bool),
        position: Option<&(syntax::PositionKind, syntax::Word<'a>)>,
        source: &syntax::Expression<'a>,
        body: &[syntax::Statement<'a>],
    ) -> Option<StatementKind> {
        // trace: D172, D238. A `range(…)` written into a `for_each`, as other languages count, is `for`'s job: refused,
        // with the `for` line as the fix. A script's own `range` is a procedure like any other.
        if let Some((receiver, entries)) = source.kind.as_call()
            && matches!(&receiver.kind, syntax::ExpressionKind::Name(name) if *name == "range")
            && self.visible("range").is_none()
            && !self.words.contains("range")
        {
            let mut message = Message::refused(source.place, "`for_each` goes through items, and counting is `for`")
                .with_why("`for` counts from one number to another, as `for i from 1 to 3`; `for_each` goes through a list's items.");
            if position.is_none()
                && let Some(fixed) = self.counting_line(item, item_unused, entries, source.place)
            {
                message = message.with_fix(fixed);
            }
            self.messages.push(message);
            // The loop is still checked, as counting, so nothing in it is refused only because of its first line.
            let (from, end, inclusive, step) = self.range_parts(entries, source.place)?;
            self.context.open_scope();
            let item_id = self.make_local(item, INT, VariableKind::LoopCounter);
            self.mark_unused(item_id, item_unused);
            if let Some((_, word)) = position {
                let id = self.make_local(word, INT, VariableKind::LoopPosition);
                self.mark_unused(id, true);
            }
            self.context.loops.push([Some(item.text), position.map(|(_, word)| word.text)]);
            let body = self.block(body);
            self.context.loops.pop();
            let scope = self.context.scopes.pop().unwrap_or_default();
            self.check_unused(&scope);
            self.context.keep_scope(scope);
            return Some(StatementKind::ForRange {
                item: item_id,
                position: None,
                from: Box::new(from),
                end: Box::new(end),
                inclusive,
                step: step.map(Box::new),
                body,
            });
        }
        let checked = self.expression(source, None);
        let item_type = self.program.types.fresh();
        let mut position_type = INT;
        match (self.program.types.get(checked.type_id).clone(), position.map(|(kind, _)| *kind)) {
            (Type::Dict { key, value }, Some(syntax::PositionKind::Key) | None) => {
                self.program.types.unify(item_type, value);
                position_type = key;
            }
            (Type::Dict { .. }, Some(kind)) => {
                // trace: D105. How something is gone through matches how it's reached.
                let word = if kind == syntax::PositionKind::Pos { "pos" } else { "offset" };
                let line = self.source_line(source.place.line);
                let fixed = line.replacen(&format!(" at {word} "), " at key ", 1);
                self.messages.push(
                    Message::refused(source.place, format!("`at {word}` is for going through a list; pairs (`Dict`) are gone through `at key`"))
                        .with_fix(fixed)
                        .with_why("pairs are never reached by position, so going through them gives each key; a count for showing is kept in a mutable variable."),
                );
            }
            (Type::Variable(_), Some(syntax::PositionKind::Key)) => {
                let key = self.program.types.fresh();
                let dict = self.program.types.dict(key, item_type);
                self.program.types.unify(checked.type_id, dict);
                position_type = key;
            }
            (_, Some(syntax::PositionKind::Key)) => {
                if !self.program.types.is_error(checked.type_id) {
                    let found = self.describe(checked.type_id);
                    self.refuse(
                        source.place,
                        format!(
                            "`at key` is for going through pairs, like `{{\"sword\": 1}}` (`Dict`), but this is {found}"
                        ),
                    );
                }
            }
            _ => self.require(
                checked.type_id,
                Requirement::Iterable { item: item_type },
                source.place,
                "`for_each` goes through a list, an array, pairs or text",
            ),
        }
        let root = Self::root_variable(&checked);
        self.context.open_scope();
        let item_id = self.make_local(item, item_type, VariableKind::LoopItem);
        self.mark_unused(item_id, item_unused);
        let position_id = position.map(|(kind, word)| {
            let id = self.make_local(word, position_type, VariableKind::LoopPosition);
            self.mark_unused(id, position_unused);
            (id, *kind)
        });
        if let Some(root) = root {
            self.context.iterating.push(root);
        }
        self.context.loops.push([Some(item.text), position.map(|(_, word)| word.text)]);
        let body = self.block(body);
        self.context.loops.pop();
        if root.is_some() {
            self.context.iterating.pop();
        }
        let scope = self.context.scopes.pop().unwrap_or_default();
        self.check_unused(&scope);
        self.context.keep_scope(scope);
        Some(StatementKind::ForEach { item: item_id, position: position_id, source: checked, body })
    }

    /// The numbers of a `range(…)` as other languages write it, refused already: where it starts, where it ends and whether the end is in it, and its step (D22, Unio
    /// D170, D172). A range of plain numbers that could never end is refused.
    #[cold]
    pub(super) fn range_parts(
        &mut self,
        entries: &[syntax::Entry<'a>],
        place: Place,
    ) -> Option<(Expression, Expression, bool, Option<Expression>)> {
        let mut from = None;
        let mut end = None;
        let mut step = None;
        for entry in entries {
            let label = entry.label.as_ref().map(|label| label.text);
            let checked = self.expression(&entry.value, Some(INT));
            self.expect(&checked, INT, "a `range`'s number");
            match label {
                Some("from") if from.is_none() => from = Some(checked),
                Some("to") if end.is_none() => end = Some((checked, true)),
                Some("before") if end.is_none() => end = Some((checked, false)),
                Some("step_by") if step.is_none() => step = Some(checked),
                _ => {
                    self.refuse_why(
                        entry.value.place,
                        "a `range` takes `from:`, one of `to:` or `before:`, and an optional `step_by:`",
                        "`to:` includes its number and `before:` stops short of it.",
                    );
                    return None;
                }
            }
        }
        let (Some(from), Some((end, inclusive))) = (from, end) else {
            self.refuse_why(
                place,
                "a `range` takes `from:`, one of `to:` or `before:`, and an optional `step_by:`",
                "`to:` includes its number and `before:` stops short of it.",
            );
            return None;
        };
        self.refuse_plain_range(&from, &end, inclusive, step.as_ref(), place);
        Some((from, end, inclusive, step))
    }

    /// trace: D172. The `for` line for a `for_each` over a `range(…)` written on one line, when its parts are
    /// `from:`, `to:` or `before:` and `step_by:`.
    #[cold]
    fn counting_line(
        &self,
        item: &syntax::Word<'a>,
        item_unused: bool,
        entries: &[syntax::Entry<'a>],
        place: Place,
    ) -> Option<String> {
        let line: Vec<char> = self.source_line(place.line).chars().collect();
        let text_of = |at: Place| -> Option<String> {
            let from = at.column.checked_sub(1)? as usize;
            let to = from + at.width as usize;
            (at.line == place.line).then(|| line.get(from..to).map(|part| part.iter().collect()))?
        };
        let mut parts = [None, None, None];
        for entry in entries {
            let value = text_of(entry.value.place)?;
            match entry.label.as_ref()?.text {
                "from" => parts[0] = Some(format!("from {value}")),
                label @ ("to" | "before") => parts[1] = Some(format!("{label} {value}")),
                "step_by" => parts[2] = Some(format!("step_by {value}")),
                _ => return None,
            }
        }
        let [Some(from), Some(end), step] = parts else { return None };
        let indentation: String = line.iter().take_while(|&&character| character == ' ').collect();
        let unused = if item_unused { "unused " } else { "" };
        let step = step.map(|step| format!(" {step}")).unwrap_or_default();
        Some(format!("{indentation}for {unused}{} {from} {end}{step}", item.text))
    }

    /// trace: D172. `for i from 1 to 3`: a new immutable counter for each pass, ending with the loop.
    fn for_counting(
        &mut self,
        counter: &syntax::Word<'a>,
        counter_unused: bool,
        (from, end, inclusive, step): (
            &syntax::Expression<'a>,
            &syntax::Expression<'a>,
            bool,
            Option<&syntax::Expression<'a>>,
        ),
        body: &[syntax::Statement<'a>],
    ) -> StatementKind {
        let number = |checker: &mut Self, expression: &syntax::Expression<'a>, what: &str| {
            let checked = checker.expression(expression, Some(INT));
            checker.expect(&checked, INT, what);
            checked
        };
        let from = number(self, from, "a `for`'s first number");
        let end = number(self, end, "a `for`'s last number");
        let step = step.map(|step| number(self, step, "a `for`'s step"));
        self.refuse_plain_count(&from, &end, step.as_ref());
        self.context.open_scope();
        let counter_id = self.make_local(counter, INT, VariableKind::LoopCounter);
        self.mark_unused(counter_id, counter_unused);
        self.context.loops.push([Some(counter.text), None]);
        let body = self.block(body);
        self.context.loops.pop();
        let scope = self.context.scopes.pop().unwrap_or_default();
        self.check_unused(&scope);
        self.context.keep_scope(scope);
        StatementKind::ForRange {
            item: counter_id,
            position: None,
            from: Box::new(from),
            end: Box::new(end),
            inclusive,
            step: step.map(Box::new),
            body,
        }
    }

    /// trace: D172. A `for` whose step Lohk can see is 0, or whose numbers it can see count away from the end, is
    /// refused; one it can't see stops with a failed check when it starts.
    fn refuse_plain_count(&mut self, from: &Expression, end: &Expression, step: Option<&Expression>) {
        let plain = |expression: &Expression| match expression.kind {
            ExpressionKind::Int(value) => Some(value),
            _ => None,
        };
        let step_value = match step {
            Some(step) => plain(step),
            None => Some(1),
        };
        if step_value == Some(0) {
            let place = step.map_or(from.place, |step| step.place);
            self.refuse_why(place, "this `for` counts by 0", "a `for` that counts by 0 never reaches its end.");
            return;
        }
        if let (Some(start), Some(last), Some(by)) = (plain(from), plain(end), step_value) {
            let away = if by > 0 { start > last } else { start < last };
            if away {
                self.refuse_why(
                    from.place.to(end.place),
                    format!("this `for` counts by {by} from {start}, away from its end, {last}"),
                    "a `for` counts towards its end; `step_by` with a negative number counts down.",
                );
            }
        }
    }

    /// The name an expression reads from, when it's a name or a part of one.
    fn root_variable(expression: &Expression) -> Option<VariableId> {
        match &expression.kind {
            ExpressionKind::Variable(variable) => Some(*variable),
            ExpressionKind::Member { receiver, .. } | ExpressionKind::Item { receiver, .. } => {
                Self::root_variable(receiver)
            }
            _ => None,
        }
    }

    /// A range of plain numbers with a step of 0, or one pointing away from its end, is refused (Unio D172).
    fn refuse_plain_range(
        &mut self,
        from: &Expression,
        end: &Expression,
        inclusive: bool,
        step: Option<&Expression>,
        place: Place,
    ) {
        let plain = |expression: &Expression| match expression.kind {
            ExpressionKind::Int(value) => Some(value),
            _ => None,
        };
        let step_value = match step {
            Some(step) => plain(step),
            None => Some(1),
        };
        if step_value == Some(0) {
            self.refuse_why(place, "this range's step is 0", "a range with a step of 0 never reaches its end.");
            return;
        }
        if let (Some(from), Some(end), Some(step)) = (plain(from), plain(end), step_value) {
            let away = if step > 0 { from > end } else { from < end };
            let _ = inclusive;
            if away {
                self.refuse_why(
                    place,
                    format!("this range counts by {step} from {from}, away from its end, {end}"),
                    "a range's step points towards its end; a negative `step_by:` counts down.",
                );
            }
        }
    }

    /// trace: D37, D38
    fn match_statement(&mut self, subject: &syntax::Expression<'a>, cases: &[syntax::MatchCase<'a>]) -> StatementKind {
        let checked = self.expression(subject, None);
        self.work_out_from_cases(checked.type_id, cases);
        let subject_type = self.program.types.resolve(checked.type_id);
        let case_types: Vec<CaseType> = match self.program.types.get(subject_type).clone() {
            Type::OneOf(one_of) => {
                self.program.types.one_ofs.get(one_of as usize).map(|one_of| one_of.cases.clone()).unwrap_or_default()
            }
            Type::Maybe(inner) => vec![
                CaseType { name: "none".to_owned(), fields: Vec::new() },
                CaseType { name: "some".to_owned(), fields: vec![("value".to_owned(), inner)] },
            ],
            Type::Error => Vec::new(),
            Type::Variable(_) => {
                self.not_built(
                    subject.place,
                    "working out a type from a later line (D5), which this `match` needs, isn't",
                );
                Vec::new()
            }
            _ => {
                let found = self.describe(subject_type);
                self.refuse_why(
                    subject.place,
                    format!("`match` reads which case a value is, but this is {found}"),
                    "only a `one_of` or a `Maybe` has cases.",
                );
                Vec::new()
            }
        };
        let known = !case_types.is_empty();
        // A `mut` name could be given a new value inside a case while that case's values are still in use, so the
        // matched name can't change inside the `match`, as what a `for_each` goes through can't.
        let root = Self::root_variable(&checked);
        let mut arms: Vec<MatchArm> = Vec::new();
        // trace: D194, D37. The editor's cursor after `case`: the cases not handled yet.
        if cases.iter().any(|case| case.name.text == crate::syntax::lexer::CURSOR) {
            let handled: Vec<&str> = cases.iter().map(|case| case.name.text).collect();
            self.cursor_cases(subject_type, &handled);
        }
        for case in cases {
            let index = case_types.iter().position(|known| known.name == case.name.text);
            if known && index.is_none() {
                let found = self.describe(subject_type);
                self.refuse(case.name.place, format!("{found} has no case `{}`", case.name.text));
            }
            let case_number = u32::try_from(index.unwrap_or(0)).unwrap_or(0);
            if known && index.is_some() && arms.iter().any(|arm| arm.case == case_number) {
                self.refuse_why(
                    case.name.place,
                    format!("the case `{}` is handled twice", case.name.text),
                    "a `match` has one `case` for each case.",
                );
            }
            self.context.open_scope();
            let mut values = Vec::new();
            let fields =
                index.and_then(|index| case_types.get(index)).map(|case| case.fields.clone()).unwrap_or_default();
            if index.is_some() {
                self.check_case_values(case, &fields);
            }
            for word in &case.values {
                let field = fields.iter().position(|(name, _)| *name == word.text);
                let type_id = field.and_then(|field| fields.get(field)).map_or(ERROR, |(_, type_id)| *type_id);
                let id = self.make_local(word, type_id, VariableKind::CaseValue);
                values.push((u32::try_from(field.unwrap_or(0)).unwrap_or(0), id));
            }
            if let Some(root) = root {
                self.context.iterating.push(root);
            }
            let body = self.block(&case.body);
            if root.is_some() {
                self.context.iterating.pop();
            }
            // trace: D61. A value taken out and never read is refused.
            if let Some(scope) = self.context.scopes.pop() {
                self.check_unused(&scope);
            }
            arms.push(MatchArm { case: case_number, values, body });
        }
        if known {
            let missing: Vec<String> = case_types
                .iter()
                .enumerate()
                .filter(|(index, _)| !arms.iter().any(|arm| arm.case as usize == *index))
                .map(|(_, case)| format!("`{}`", case.name))
                .collect();
            if !missing.is_empty() {
                // trace: D37
                self.refuse_why(
                    subject.place,
                    format!("this `match` has no `case` for {}", missing.join(", ")),
                    "a `match` covers every case; there's no catch-all.",
                );
            }
        }
        StatementKind::Match { subject: checked, arms }
    }

    /// Turns a host's type into the script's. A record or a `one_of` must be declared by the script, the same way.
    #[cold]
    fn host_type(&mut self, host: &'a HostType) -> TypeId {
        match host {
            HostType::Nothing => NOTHING,
            HostType::Int => INT,
            HostType::BinRat => BIN_RAT,
            HostType::Bool => BOOL,
            HostType::Text => TEXT,
            HostType::Decimal => types::DECIMAL,
            HostType::List(item) => {
                let item = self.host_type(item);
                self.program.types.list(item)
            }
            HostType::Dict(key, value) => {
                let key = self.host_type(key);
                let value = self.host_type(value);
                self.program.types.dict(key, value)
            }
            HostType::Maybe(inner) => {
                let inner = self.host_type(inner);
                self.program.types.maybe(inner)
            }
            // trace: D85. The host's types were declared from its own description before anything else.
            HostType::Record { name, .. } => match self.record_names.get(name.as_str()) {
                Some(&record) if self.host_type_names.contains(name.as_str()) => {
                    self.program.types.intern(Type::Record(record))
                }
                _ => {
                    self.messages.push(Message::internal(format!("the host's record `{name}` wasn't opened")));
                    ERROR
                }
            },
            HostType::OneOf { name, .. } => match self.one_of_names.get(name.as_str()) {
                Some(&one_of) if self.host_type_names.contains(name.as_str()) => {
                    self.program.types.intern(Type::OneOf(one_of))
                }
                _ => {
                    self.messages.push(Message::internal(format!("the host's `one_of` `{name}` wasn't opened")));
                    ERROR
                }
            },
            // trace: D111
            HostType::Measured { base, unit } => {
                let base = self.host_type(base);
                match self.host_unit(unit) {
                    Some(unit) => self.measured_type(base, unit),
                    None => ERROR,
                }
            }
            // trace: D72. A type met again inside itself is the one opened around it.
            HostType::Named(name) => {
                let found = self
                    .record_names
                    .get(name.as_str())
                    .map(|&record| Type::Record(record))
                    .or_else(|| self.one_of_names.get(name.as_str()).map(|&one_of| Type::OneOf(one_of)));
                match found {
                    Some(found) if self.host_type_names.contains(name.as_str()) => self.program.types.intern(found),
                    _ => {
                        self.messages.push(Message::internal(format!("the host's type `{name}` wasn't opened")));
                        ERROR
                    }
                }
            }
        }
    }
}

/// Whether an expression is a value written out plainly, which is the same every time (D104): a number, text with
/// nothing filled in, a `Bool`, a list, an array's `{all: …}`, a `Dict`, a record or a case built from plain values,
/// or an immutable top-level variable made from one.
fn is_plain(expression: &syntax::Expression, names: &Names<'_, files::Plain>) -> bool {
    use syntax::ExpressionKind as Kind;
    match &expression.kind {
        Kind::Int(_) | Kind::BinRat { .. } | Kind::Exact(_) | Kind::Bool(_) | Kind::EmptyDict => true,
        Kind::Text(text) => !text.replace("\\{", "").contains('{'),
        Kind::Unary { operator: syntax::UnaryOperator::Negate, operand } => {
            matches!(operand.kind, Kind::Int(_) | Kind::BinRat { .. } | Kind::Exact(_))
        }
        Kind::Name(name) => names.contains_key(name),
        Kind::List(items) => items.iter().all(|item| is_plain(item, names)),
        Kind::Pairs(pairs) => pairs.iter().all(|(key, value)| {
            (matches!(&key.kind, Kind::Name(name) if *name == "all") || is_plain(key, names)) && is_plain(value, names)
        }),
        Kind::Group(inner) => is_plain(inner, names),
        Kind::Member { .. } | Kind::TypeName(_) => expressions::type_path(expression).is_some(),
        Kind::Bracketed { receiver, entries } => {
            expressions::type_path(receiver).is_some() && entries.iter().all(|entry| is_plain(&entry.value, names))
        }
        _ => false,
    }
}

/// A procedure's header line with something added after its name and parameters: a type before any `! { … }`,
/// or `! { … }` in place of the one written, at the line's end (D81, D84, D262).
pub(super) fn header_with(line: &str, result: &str, failures: Option<&str>) -> String {
    let (head, written_failures) = match line.find(" ! {") {
        Some(at) => (line.get(..at).unwrap_or(line), line.get(at..).unwrap_or("")),
        None => (line, ""),
    };
    let failures = failures.map_or_else(|| written_failures.to_owned(), str::to_owned);
    format!("{head}{result}{failures}")
}

/// One limit as written, as `len.max: 10`: its name and its value.
type Setting<'a> = (Vec<syntax::Word<'a>>, syntax::Expression<'a>);

/// A list's limit: `len.max: n`, or `len: n`, which makes it an array (D73, Unio D167).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ListLimit {
    Most(i64),
    Exactly(i64),
}

/// The first limit's name, as `len.max`.
fn limit_name(settings: &[&Setting<'_>]) -> String {
    settings
        .first()
        .map_or_else(String::new, |(path, _)| path.iter().map(|word| word.text).collect::<Vec<_>>().join("."))
}

/// The plain number type a type is read as, when it's a number's (D262).
fn plain_number_type(name: &str) -> Option<TypeId> {
    match name {
        "Int" => Some(INT),
        "BinRat" => Some(BIN_RAT),
        "Decimal" => Some(types::DECIMAL),
        _ => None,
    }
}

/// The name a change starts from, where it's written, and the steps after it with their places (D62).
type WrittenWay<'w, 'a> = (&'a str, Place, Vec<(Step<'w, 'a>, Place)>);

enum Step<'w, 'a> {
    Field(&'w syntax::Word<'a>),
    Reach(&'w [syntax::Entry<'a>]),
}

/// Whether a block has a `fail` or a `?` anywhere in it: whether its procedure can fail at all (D44).
fn block_can_fail(block: &[syntax::Statement]) -> bool {
    block.iter().any(statement_can_fail)
}

fn statement_can_fail(statement: &syntax::Statement) -> bool {
    match &statement.kind {
        syntax::StatementKind::Fail(_) => true,
        syntax::StatementKind::Name { value, .. } | syntax::StatementKind::Use(value) => expression_can_fail(value),
        syntax::StatementKind::Change { place, value, .. } => expression_can_fail(place) || expression_can_fail(value),
        syntax::StatementKind::Expression(expression) => expression_can_fail(expression),
        syntax::StatementKind::If { branches, otherwise } => {
            branches.iter().any(|(condition, block)| expression_can_fail(condition) || block_can_fail(block))
                || otherwise.as_ref().is_some_and(|block| block_can_fail(block))
        }
        syntax::StatementKind::While { condition, body } => expression_can_fail(condition) || block_can_fail(body),
        syntax::StatementKind::ForEach { source, body, .. } => expression_can_fail(source) || block_can_fail(body),
        syntax::StatementKind::For { from, end, step, body, .. } => {
            expression_can_fail(from)
                || expression_can_fail(end)
                || step.as_ref().is_some_and(expression_can_fail)
                || block_can_fail(body)
        }
        syntax::StatementKind::Match { subject, cases } => {
            expression_can_fail(subject) || cases.iter().any(|case| block_can_fail(&case.body))
        }
        syntax::StatementKind::Return(value) => value.as_ref().is_some_and(expression_can_fail),
        syntax::StatementKind::Break(_) => false,
    }
}

/// Whether a value written out is past a hard edge of a ranged number, Lohk seeing it while loading (D128).
fn edge_passed(
    types: &types::TypeTable,
    value: &ExpressionKind,
    (edge, kind): (types::Edge, LimitKind),
    below: bool,
) -> bool {
    let order = match value {
        // trace: D256
        ExpressionKind::Int(number) if kind == LimitKind::Exact => {
            Exact::from_int(*number).compare(&types.exact_edge_value(edge))
        }
        ExpressionKind::Number(number) if kind == LimitKind::Exact => {
            number.exact().compare(&types.exact_edge_value(edge))
        }
        ExpressionKind::Int(number) if !edge.big => number.cmp(&edge.bits.cast_signed()),
        ExpressionKind::Int(number) => crate::big::Big::from_i64(*number).compare(&types.edge_value(edge)),
        ExpressionKind::BinRat(number) => match number.partial_cmp(&f64::from_bits(edge.bits)) {
            Some(order) => order,
            None => return false,
        },
        // trace: D115, D243. One past 64 bits is seen too.
        ExpressionKind::Number(crate::decimal::Number::Huge(number)) => number.compare(&types.edge_value(edge)),
        _ => return false,
    };
    if below { order == std::cmp::Ordering::Less } else { order == std::cmp::Ordering::Greater }
}

/// Whether a value uses `_` anywhere in it (D147).
fn uses_current(expression: &syntax::Expression) -> bool {
    use syntax::ExpressionKind as Kind;
    let entries = |entries: &[syntax::Entry]| entries.iter().any(|entry| uses_current(&entry.value));
    match &expression.kind {
        Kind::Call { parts } => entries(parts),
        Kind::Bracketed { receiver, entries: inside } => uses_current(receiver) || entries(inside),
        Kind::Member { receiver: inner, .. }
        | Kind::Group(inner)
        | Kind::Try(inner)
        | Kind::Unary { operand: inner, .. }
        | Kind::MeasureTo { value: inner, .. }
        | Kind::Measured { number: inner, .. } => uses_current(inner),
        Kind::As(conversion) => uses_current(&conversion.value),
        Kind::Binary { left, right, .. } => uses_current(left) || uses_current(right),
        Kind::List(items) => items.iter().any(uses_current),
        Kind::Pairs(pairs) => pairs.iter().any(|(key, value)| uses_current(key) || uses_current(value)),
        // A fallback value is looked into; a handler's cases or an `otherwise`'s may hold `_` in a statement as well
        // as a value, so they count as using it.
        Kind::Handled { call, fallback } => {
            uses_current(call)
                || match fallback {
                    syntax::Fallback::Value(value) => uses_current(value),
                    syntax::Fallback::Ignore | syntax::Fallback::Crash => false,
                    syntax::Fallback::Handler(_) => true,
                }
        }
        Kind::Current | Kind::Otherwise { .. } => true,
        Kind::Slide { start, steps } => {
            uses_current(start)
                || steps.iter().any(|step| uses_current(&step.target) || step.arguments.as_deref().is_some_and(entries))
        }
        _ => false,
    }
}

fn expression_can_fail(expression: &syntax::Expression) -> bool {
    use syntax::ExpressionKind as Kind;
    let entries_can_fail = |entries: &[syntax::Entry]| entries.iter().any(|entry| expression_can_fail(&entry.value));
    match &expression.kind {
        Kind::Try(_) => true,
        Kind::MeasureTo { value, .. } => expression_can_fail(value),
        Kind::As(conversion) => expression_can_fail(&conversion.value),
        Kind::Measured { .. }
        | Kind::Unit(_)
        | Kind::Int(_)
        | Kind::BinRat { .. }
        | Kind::Exact(_)
        | Kind::Bool(_)
        | Kind::Text(_)
        | Kind::Name(_)
        | Kind::Current
        | Kind::TypeName(_)
        | Kind::EmptyDict => false,
        Kind::Member { receiver, .. } => expression_can_fail(receiver),
        Kind::Call { parts } => entries_can_fail(parts),
        Kind::Bracketed { receiver, entries } => expression_can_fail(receiver) || entries_can_fail(entries),
        Kind::List(items) => items.iter().any(expression_can_fail),
        Kind::Pairs(pairs) => pairs.iter().any(|(key, value)| expression_can_fail(key) || expression_can_fail(value)),
        Kind::Unary { operand, .. } => expression_can_fail(operand),
        Kind::Binary { left, right, .. } => expression_can_fail(left) || expression_can_fail(right),
        Kind::Group(inner) => expression_can_fail(inner),
        Kind::Handled { call, fallback } => {
            expression_can_fail(call)
                || matches!(fallback, syntax::Fallback::Value(value) if expression_can_fail(value))
        }
        Kind::Otherwise { call, cases, .. } => {
            expression_can_fail(call) || cases.iter().any(|case| block_can_fail(&case.body))
        }
        Kind::Slide { start, steps } => {
            expression_can_fail(start)
                || steps.iter().any(|step| step.arguments.as_deref().is_some_and(entries_can_fail))
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::signature::DoorParameter;

    /// The test host's doors, as `tests/README.md` describes them.
    pub(crate) fn test_doors() -> Vec<DoorSignature> {
        let door =
            |name: &str, parameters: Vec<(Option<&str>, HostType)>, result: HostType, can_pause: bool| DoorSignature {
                name: name.to_owned(),
                parameters: parameters
                    .into_iter()
                    .map(|(label, host_type)| DoorParameter { label: label.map(str::to_owned), host_type })
                    .collect(),
                result,
                failures: Vec::new(),
                can_pause,
            };
        vec![
            door("show_msg", vec![(None, HostType::Text)], HostType::Nothing, false),
            door("show_msg.same_line", vec![(None, HostType::Text)], HostType::Nothing, false),
            door("ask", vec![(None, HostType::Text)], HostType::Text, false),
            door("rand", vec![(Some("from"), HostType::Int), (Some("to"), HostType::Int)], HostType::Int, false),
            door("wait", vec![(Some("seconds"), HostType::Int)], HostType::Nothing, true),
        ]
    }

    pub(crate) fn check_source(source: &str) -> Result<Program, Vec<Message>> {
        let script = crate::syntax::parser::parse(source).map_err(|message| vec![message])?;
        check(&script, &test_doors(), &[], &[])
    }

    /// What each refusal says, and the first one's fix.
    fn whats_and_fix(source: &str) -> (Vec<String>, Option<String>) {
        let fix = check_source(source).err().and_then(|messages| messages.first().and_then(|first| first.fix.clone()));
        (whats(source), fix)
    }

    fn whats(source: &str) -> Vec<String> {
        match check_source(source) {
            Ok(_) => Vec::new(),
            Err(messages) => messages
                .iter()
                .map(|message| format!("{}: {}", message.kind.word(), message.what.clone().unwrap_or_default()))
                .collect(),
        }
    }

    // trace: D60, D61
    #[test]
    fn d61_unread_parameters_and_loop_names_take_unused() {
        assert_eq!(
            whats("proc tick(amount : Int)\n    show_msg(\"x\")\nend\n"),
            vec!["refused: `amount` is never used"]
        );
        assert!(whats("proc tick(unused amount : Int)\n    show_msg(\"x\")\nend\n").is_empty());
        assert!(whats("proc tick\n    show_msg(\"x\")\nend\ntick()\n").is_empty());
        assert_eq!(whats("for round from 1 to 3\n    show_msg(\"x\")\nend\n"), vec!["refused: `round` is never used"]);
        assert!(whats("for unused round from 1 to 3\n    show_msg(\"x\")\nend\n").is_empty());
        let event =
            "one_of Event\n    healed{amount : Int, by : Text}\nend\nevent = Event.healed{amount: 1, by: \"Mia\"}\n";
        assert!(whats(&format!("{event}match event\n    case healed{{by}}\n        show_msg(by)\nend\n")).is_empty());
        assert_eq!(
            whats(&format!("{event}match event\n    case healed{{amount, by}}\n        show_msg(by)\nend\n")),
            vec!["refused: `amount` is never used"]
        );
    }

    // trace: D64, D96
    #[test]
    fn d64_two_texts_compare_with_equals_and_nothing_else() {
        assert!(whats("answer = \"yes\"\nif answer eq \"yes\"\n    show_msg(answer)\nend\n").is_empty());
        assert!(whats("answer = \"yes\"\nif answer not_eq \"\"\n    show_msg(answer)\nend\n").is_empty());
        assert_eq!(
            whats("answer = \"yes\"\nif answer < \"zebra\"\n    show_msg(answer)\nend\n"),
            vec!["refused: two texts aren't put in order with `<`, `>`, `at_least` or `at_most`"]
        );
    }

    // trace: D68, Unio D9, D57, D149
    #[test]
    fn d68_returns_and_ifs_that_leave() {
        let guard = "proc pick(n : Int) -> Int\n    if n > 0\n        return 1\n    end\n    return 2\nend\n";
        assert_eq!(whats(guard), vec!["refused: this line follows an `if` that can leave"]);
        let after = "proc pick(n : Int) -> Int\n    return n\n    show_msg(\"x\")\nend\n";
        assert_eq!(whats(after), vec!["refused: this line can never run"]);
        let bare = "proc tick(n : Int)\n    show_msg(n as Text)\n    return\nend\n";
        assert_eq!(
            whats(bare),
            vec!["refused: this `return` is the procedure's last line, where the procedure ends anyway"]
        );
        let forever = "proc first_big(start : Int) -> Int\n    mut n <- start\n    while true\n        if n > 100\n            return n\n        else\n            n <- n + 1\n        end\n    end\nend\n";
        assert_eq!(
            whats(forever),
            vec!["refused: `first_big` gives a value, but it can reach its `end` without a `return`"]
        );
        let fine = "proc first_big(start : Int) -> Int\n    mut n <- start\n    while true\n        if n > 100\n            return n\n        else\n            n <- n + 1\n        end\n    end\n    return n\nend\n";
        assert!(whats(fine).is_empty(), "{:?}", whats(fine));
    }

    // trace: D69
    #[test]
    fn d69_a_for_each_over_a_top_level_name() {
        let changes = "mut enemies <- {1, 2}\nproc hurt(n : Int)\n    enemies |> add(n)\nend\nproc all\n    for_each e in enemies\n        hurt(e)\n    end\nend\n";
        assert_eq!(
            whats(changes),
            vec!["refused: `hurt` can change `enemies`, which this `for_each` is going through"]
        );
        let copied = "mut enemies <- {1, 2}\nproc hurt(n : Int)\n    enemies |> add(n)\nend\nproc all\n    now = enemies\n    for_each e in now\n        hurt(e)\n    end\nend\n";
        assert!(whats(copied).is_empty(), "{:?}", whats(copied));
    }

    // trace: D70, D71
    #[test]
    fn d70_dropped_values_and_d71_no_shadowing() {
        let call = "proc two -> Int\n    return 2\nend\ntwo()\n";
        assert_eq!(
            whats(call),
            vec!["refused: this call gives a whole number, like `5` (`Int`, any size), but nothing uses it"]
        );
        assert!(whats("proc two -> Int\n    return 2\nend\nunused dropped = two()\n").is_empty());
        assert_eq!(
            whats("score = 1\nscore + 1\n"),
            vec!["refused: this line works out a whole number, like `5` (`Int`, any size), but nothing uses it"]
        );
        let parameter = "results = {3}\nproc best(results : List<Int>) -> Int\n    return results'len\nend\nshow_msg(results'len as Text)\n";
        assert_eq!(
            whats(parameter),
            vec!["refused: `results` is already a top-level variable, so a parameter can't be named `results`"]
        );
        let procedure = "proc roll -> Int\n    return 4\nend\nroll = roll()\nshow_msg(roll as Text)\n";
        assert_eq!(
            whats(procedure).first().map(String::as_str),
            Some("refused: `roll` is already a procedure, so nothing else can be named `roll`")
        );
        assert_eq!(
            whats("show_msg = \"hi\"\n").first().map(String::as_str),
            Some("refused: `show_msg` is already one of the host's doors, so nothing else can be named `show_msg`")
        );
    }

    // trace: D72
    #[test]
    fn d72_records_in_records_and_types_that_hold_themselves() {
        let tree = "one_of Tree\n    leaf\n    node{left : Tree, right : Tree}\nend\n";
        assert!(whats(tree).is_empty(), "{:?}", whats(tree));
        let nested =
            "record Stats\n    hp : Int\nend\n\nrecord Enemy\n    stats : Stats\n    friends : List<Enemy>\nend\n";
        assert!(whats(nested).is_empty(), "{:?}", whats(nested));
        assert_eq!(
            whats("record Node\n    value : Int\n    next : Node\nend\n"),
            vec!["refused: `Node`'s field `next` holds a `Node`, with no way for a value to end"]
        );
        assert!(whats("record Node\n    value : Int\n    next : Maybe<Node>\nend\n").is_empty());
        assert_eq!(
            whats("one_of Loop\n    again{more : Loop}\nend\n"),
            vec!["refused: every case of `Loop` holds more that can't end, so no value of it could end"]
        );
    }

    // trace: D73
    #[test]
    fn d73_a_list_moves_between_limits() {
        let bags = "small_bag[len.max: 3] = {\"a\"}\nbig_bag = {\"a\", \"b\"}\n";
        let shown = "show_msg(moved'len as Text)\n";
        assert!(whats(&format!("{bags}moved[len.max: 10] = small_bag\nunused other = big_bag\n{shown}")).is_empty());
        assert!(whats(&format!("{bags}moved = small_bag\nunused other = big_bag\n{shown}")).is_empty());
        assert_eq!(
            whats(&format!("{bags}moved[len.max: 2] = small_bag\nunused other = big_bag\n{shown}")),
            vec!["refused: this can fail with `full`, and nothing deals with the failure"]
        );
        assert!(
            whats(&format!("{bags}moved[len.max: 2] = big_bag ?? {{}}\nunused other = small_bag\n{shown}")).is_empty()
        );
        assert_eq!(
            whats("few[len.max: 2] = {1, 2, 3}\nshow_msg(few'len as Text)\n"),
            vec!["refused: this list has 3 items, but its `len.max` is 2"]
        );
        assert_eq!(
            whats("ages = {\"ann\": 1, \"ann\": 3}\nshow_msg(ages'len as Text)\n"),
            vec!["refused: the key \"ann\" is written twice in this dictionary"]
        );
    }

    // trace: D2
    #[test]
    fn d02_an_unused_name_is_refused() {
        // trace: D135, D236. A name never used and a `mut` never changed, with nothing else refused.
        assert_eq!(
            whats("mut tries <- 0\ntires = tries + 1\n"),
            vec!["refused: `tries` is never changed, so it's made without `mut`", "refused: `tires` is never used"]
        );
        assert_eq!(
            whats("lives = 3\nlives <- 4\nshow_msg(\"{lives}\")\n"),
            vec!["refused: `lives` can't be given a new value"]
        );
    }

    // trace: D81, D88
    #[test]
    fn d81_a_procedure_header_writes_its_types() {
        assert_eq!(
            whats(
                "mut score <- 0\nproc on_hit(points : Int)\n    score <- score + points\nend\nshow_msg(\"{score}\")\n"
            ),
            Vec::<String>::new()
        );
        assert_eq!(whats("proc add(a, b)\n    show_msg(\"x\")\nend\n"), vec!["refused: the parameter `a` has no type"]);
        assert_eq!(
            whats("proc double(n : Int)\n    return n * 2\nend\n"),
            vec![
                "refused: this `return` gives back a whole number, like `5` (`Int`, any size), but the procedure's first line doesn't say so"
            ]
        );
        assert!(
            whats("proc add(a : Int, b : Int) -> Int\n    return a + b\nend\nshow_msg(\"{add(1, 2)}\")\n").len() == 1
        );
        // trace: D229. Each parameter gives its own type; a group is refused, with each type written as the fix.
        let grouped = whats_and_fix("proc add(a, b : Int) -> Int\n    return a + b\nend\n");
        assert_eq!(grouped.0, vec!["refused: the parameter `a` has no type"]);
        assert_eq!(grouped.1.as_deref(), Some("proc add(a : Int, b : Int) -> Int"));
        // trace: D262. A type stands after a spaced `:`.
        let tight = whats_and_fix("proc add(a: Int) -> Int\n    return a\nend\n");
        assert_eq!(tight.0, vec!["refused: this line's spacing isn't the fixed spacing"]);
        assert_eq!(tight.1.as_deref(), Some("proc add(a : Int) -> Int"));
        assert!(
            whats("proc add(a : Int, b : Int) -> Int\n    return a + b\nend\nsum = add(1, 2)\nshow_msg(\"{sum}\")\n")
                .is_empty()
        );
    }

    // trace: D6, D81
    #[test]
    fn d06_every_return_must_agree() {
        let messages = whats(
            "proc pick(n : Int) -> Int\n    if n > 0\n        return 1\n    else\n        return \"none\"\n    end\nend\n",
        );
        assert_eq!(
            messages,
            vec![
                "refused: this `return` gives text in quotes, like `\"hi\"` (`Text`, Unicode 17 in UTF-8), but the procedure gives a whole number, like `5` (`Int`, any size)"
            ]
        );
    }

    // trace: D44, Unio D23
    #[test]
    fn d44_a_failure_must_be_dealt_with() {
        let source = "proc risky(n : Int) -> Int ! {too_big}\n    if n > 1\n        fail too_big\n    else\n        return n\n    end\nend\nx = risky(2)\nshow_msg(\"{x}\")\n";
        assert_eq!(whats(source), vec!["refused: this can fail with `too_big`, and nothing deals with the failure"]);
        // trace: D84. A procedure that can fail says so in its header.
        let unwritten = "proc risky(n : Int) -> Int\n    if n > 1\n        fail too_big\n    else\n        return n\n    end\nend\nx = risky(2) ?? 0\nshow_msg(\"{x}\")\n";
        assert_eq!(whats(unwritten), vec!["refused: `risky` can fail with `too_big`, but its header doesn't say so"]);
    }
}
