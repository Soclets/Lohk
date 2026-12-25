//! A loaded script: what a host holds and calls into (D4, D48).

use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};

use super::convert::{Argument, Arguments, FromLohk, IntoLohk};
use std::sync::Arc;

use super::doors::{Doors, Loaded, ScriptText};
use super::files::WholeScript;
use super::value::Value;
use crate::check::tree::Program;
use crate::check::{check, check_files};
use crate::compile::bytecode::{Compiled, CompiledProcedure, Crossing};
use crate::compile::compiler::{Shortcuts, compile_taking};
use crate::message::{FilePart, Message, MessageKind, Messages, Place};
use crate::signature::{DoorSignature, HostType};
use crate::syntax::parser::parse;
use crate::vm::crossing::{CrossingError, DEEPEST, describe, plain_slot, plain_value, to_slot, to_value};
use crate::vm::heap::Heap;
use crate::vm::machine::{Machine, Outcome, Stop, Task, run};

/// What a script compiled to, with the whole script's text when it's in several files (D277).
pub(crate) type Prepared = (Compiled, Option<String>);

/// What a host allows a script (D14): how many steps each run between pauses may take (D53), and how many bytes
/// the whole script may hold, all its tasks together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub steps: u64,
    pub memory: usize,
}

/// What can go wrong with a script. None of these harms the host (D14, D48).
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// The script was refused at load time, or a call into it was refused: it names a procedure the script doesn't
    /// have, or gives or expects the wrong types (D17, D48). A refused call leaves the script as it was.
    Refused(Messages),
    /// The script stopped: a check failed, a limit was reached, or `?? crash` met a failure (D14, D17). All its
    /// tasks are over, and it can't be called again (D54).
    Stopped(Message),
    /// The procedure the host called failed on purpose, with this failure (D44). The script carries on.
    Failed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Refused(messages) => write!(formatter, "{messages}"),
            Error::Stopped(message) => write!(formatter, "{message}"),
            Error::Failed(failure) => writeln!(formatter, "failed: the procedure failed with `{failure}`"),
        }
    }
}

impl std::error::Error for Error {}

/// A task: one call into a script that's paused at a door (D49, D51).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TaskId {
    index: u32,
    generation: u32,
}

impl TaskId {
    /// The task as one number, for a host that holds it outside Rust, as the C API does (D136).
    #[must_use]
    pub fn to_bits(self) -> u64 {
        (u64::from(self.generation) << 32) | u64::from(self.index)
    }

    /// A task from [`TaskId::to_bits`]'s number. One that was never a task's is refused where it's used.
    #[must_use]
    pub fn from_bits(bits: u64) -> TaskId {
        let low = bits & u64::from(u32::MAX);
        TaskId { index: u32::try_from(low).unwrap_or(0), generation: u32::try_from(bits >> 32).unwrap_or(0) }
    }
}

/// How a call into a script came back.
#[derive(Clone, Debug, PartialEq)]
pub enum Called<R> {
    /// The procedure ran to its end, giving this.
    Finished(R),
    /// A door paused the script (D49), or the debugger did (D203); [`Script::paused_by`] says which. The host resumes
    /// the task, or cancels it, whenever it likes.
    Paused(TaskId),
}

/// What paused a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PausedBy {
    /// A door that pauses (D49): the host resumes it with the door's value.
    Door,
    /// trace: D203. The debugger, at a breakpoint or a step: the host calls [`Script::resume_debugged`], which goes
    /// on once the editor says so.
    Debugger,
}

/// Where the debugger paused a task (D203).
#[derive(Clone, Copy, Debug)]
struct DebugPause {
    /// The statement's debug site.
    site: u32,
    /// The steps left of the run it paused in: a paused script spends none (D14).
    steps_left: u64,
}

#[derive(Clone)]
struct Running {
    task: Task,
    /// The procedure the host called, by its place among the script's procedures.
    procedure: usize,
    /// Set while the debugger has it paused, boxed so a task moves as cheaply as before (D203).
    debug: Option<Box<DebugPause>>,
}

/// trace: D205. The script as the host last called or resumed it, while debugging: going back puts it back so and
/// runs that call or resume again, quietly, up to the earlier statement.
struct Snapshot {
    machine: Machine,
    running: Running,
    /// The statement count and the place in the doors' record then.
    events: u64,
    replayed: usize,
}

#[derive(Default)]
struct TaskSlot {
    generation: u32,
    running: Option<Running>,
}

/// A script's tasks: the first held in the script itself, since most scripts pause one task at a time, and any more
/// in a list of their own.
#[derive(Default)]
struct Tasks {
    first: Option<TaskSlot>,
    more: Vec<TaskSlot>,
}

impl Tasks {
    fn len(&self) -> usize {
        usize::from(self.first.is_some()) + self.more.len()
    }

    fn get(&self, index: usize) -> Option<&TaskSlot> {
        if index == 0 { self.first.as_ref() } else { self.more.get(index - 1) }
    }

    fn get_mut(&mut self, index: usize) -> Option<&mut TaskSlot> {
        if index == 0 { self.first.as_mut() } else { self.more.get_mut(index - 1) }
    }

    fn push(&mut self, slot: TaskSlot) {
        if self.first.is_none() {
            self.first = Some(slot);
        } else {
            self.more.push(slot);
        }
    }

    fn clear(&mut self) {
        self.first = None;
        self.more.clear();
    }

    fn iter(&self) -> impl Iterator<Item = &TaskSlot> {
        self.first.iter().chain(&self.more)
    }
}

/// A loaded script (D4). Each one is fully separate, with its own names, memory, limits and doors (D49), and can
/// move between threads.
pub struct Script {
    name: Arc<str>,
    /// The script's text, for the lines its messages show, and what it compiled to. Both are shared with any
    /// other script loaded from the same text with the same doors.
    source: ScriptText,
    compiled: Arc<Compiled>,
    doors: Doors,
    machine: Machine,
    tasks: Tasks,
    limits: Limits,
    /// Why the script stopped, once it has.
    stopped: Option<Message>,
    /// A finished task's room, kept for the next call to run in.
    spare_task: Option<Task>,
    /// trace: D226. The values the last call that finished left in its `mut` parameters, in order.
    changed: Vec<Value>,
    /// The numbers of the built-in failures `missing`, `not_an_int` and `full`.
    failures: [u32; 3],
    /// Loaded from a `.lohkc` file (D141).
    from_file: bool,
    /// The debugger it runs under, when its host turned the debugger on (D202).
    debugger: Option<crate::debug::Debugger>,
    /// What's kept only while debugging, in a box of its own: a game loads scripts by the thousand, and each is copied and
    /// held at its full size.
    debugging: Option<Box<Debugging>>,
    /// The script's number in its debugger, which follows every script its host loads for it (D202).
    debug_id: u32,
}

/// What a script keeps only while it's debugged.
#[derive(Default)]
struct Debugging {
    /// The script as the host last called or resumed it (D205).
    snapshot: Option<Snapshot>,
    /// What the host did to the script since it loaded, for replaying the past (D217).
    actions: Vec<HostAction>,
    /// trace: D217. A look-only replay of the past, while a thread looks at it.
    past: Option<Box<Script>>,
    /// A quiet replay's top level, stopped in the past while it loaded, with its debug site (D217).
    top_pause: Option<(Task, u32)>,
}

/// trace: D217. One thing a host did to a script, kept while debugging to replay its past exactly (D50).
#[derive(Clone, Debug)]
enum HostAction {
    Call { procedure: String, arguments: Vec<Argument> },
    Resume { task: TaskId, value: Value },
    Cancel { task: TaskId },
}

impl fmt::Debug for Script {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Script")
            .field("name", &self.name)
            .field("stopped", &self.stopped.is_some())
            .finish_non_exhaustive()
    }
}

/// What a run the debugger stopped to go back says (D205).
const REWOUND: &str = "the debugger went back to an earlier line";

fn refusal(file: &str, what: impl Into<String>) -> Error {
    let mut message = Message::new(MessageKind::Refused, Place::default(), what);
    file.clone_into(&mut message.file);
    Error::Refused(Messages::one(message))
}

/// Messages with their files and lines filled in, for a script whose files have these parts of `text`.
#[cold]
fn located(mut messages: Vec<Message>, parts: &[FilePart], name: &str, text: &str) -> Vec<Message> {
    for message in &mut messages {
        message.locate_in(parts, name, text);
    }
    messages
}

/// trace: D4, D278. The procedure a host calls `name`, by its place: any of them, or in a script with `priv` ones or several
/// files, one the file the host loads has.
fn find_procedure<'c>(compiled: &'c Compiled, name: &str) -> Option<(usize, &'c CompiledProcedure)> {
    let Some(callable) = &compiled.callable else {
        return compiled.procedures.iter().enumerate().find(|(_, found)| same_name(&found.name, name));
    };
    let index = callable.iter().find(|(known, _)| same_name(known, name))?.1 as usize;
    Some((index, compiled.procedures.get(index)?))
}

/// Whether two names are the same, a short one compared a word at a time rather than through the system's byte
/// comparison, which costs more than such a name (D140).
#[inline]
fn same_name(known: &str, wanted: &str) -> bool {
    let (known, wanted) = (known.as_bytes(), wanted.as_bytes());
    if known.len() != wanted.len() {
        return false;
    }
    if known.len() > 8 {
        return known == wanted;
    }
    let word = |bytes: &[u8]| bytes.iter().rev().fold(0u64, |word, &byte| (word << 8) | u64::from(byte));
    word(known) == word(wanted)
}

/// Whether a Rust type's Lohk type is the one a script's value has.
/// trace: D226. Whether a host's value fits how a parameter crosses, to pick a generic procedure's instance by its
/// types; a type met again inside itself is checked as the value crosses.
fn value_fits(value: &Value, crossing: &Crossing, depth: usize) -> bool {
    if depth > DEEPEST {
        return false;
    }
    match (value, crossing) {
        (Value::Nothing, Crossing::Nothing)
        | (Value::Int(_), Crossing::Int)
        | (Value::BinRat(_), Crossing::BinRat)
        | (Value::Bool(_), Crossing::Bool)
        | (Value::Text(_), Crossing::Text)
        | (Value::Decimal(_), Crossing::Decimal)
        | (_, Crossing::Itself { .. }) => true,
        (Value::List(items), Crossing::List(item)) => items.iter().all(|found| value_fits(found, item, depth + 1)),
        (Value::Dict(pairs), Crossing::Dict(key, value)) => pairs.iter().all(|(found_key, found_value)| {
            value_fits(found_key, key, depth + 1) && value_fits(found_value, value, depth + 1)
        }),
        (Value::Maybe(found), Crossing::Maybe { inner, .. }) => {
            found.as_ref().is_none_or(|found| value_fits(found, inner, depth + 1))
        }
        (Value::Record(found), Crossing::Record { fields, .. }) => {
            found.len() == fields.len()
                && found.iter().zip(fields).all(|(found, (_, field))| value_fits(found, field, depth + 1))
        }
        (Value::Case { case, fields: found }, Crossing::OneOf { cases, .. }) => {
            cases.get(*case as usize).is_some_and(|crossing| {
                found.len() == crossing.fields.len()
                    && found.iter().zip(&crossing.fields).all(|(found, (_, field))| value_fits(found, field, depth + 1))
            })
        }
        _ => false,
    }
}

fn fits(host: &HostType, crossing: &Crossing) -> bool {
    match (host, crossing) {
        (HostType::Nothing, Crossing::Nothing)
        | (HostType::Int, Crossing::Int)
        | (HostType::BinRat, Crossing::BinRat)
        | (HostType::Bool, Crossing::Bool)
        | (HostType::Text, Crossing::Text)
        | (HostType::Decimal, Crossing::Decimal) => true,
        (HostType::Measured { base, .. }, crossing) => fits(base, crossing),
        // trace: D72. A type met again inside itself, on either side, is the one around it, which is being matched.
        (HostType::Named(host_name), Crossing::Itself { name }) => host_name == name,
        (HostType::List(host), Crossing::List(crossing)) => fits(host, crossing),
        (HostType::Dict(host_key, host_value), Crossing::Dict(key, value)) => {
            fits(host_key, key) && fits(host_value, value)
        }
        (HostType::Maybe(host), Crossing::Maybe { inner, .. }) => fits(host, inner),
        (HostType::Record { name: host_name, fields: host_fields }, Crossing::Record { name, fields, .. }) => {
            host_name == name
                && host_fields.len() == fields.len()
                && host_fields.iter().zip(fields).all(|((host_field, host_type), (field, crossing))| {
                    host_field == field && fits(host_type, crossing)
                })
        }
        (HostType::OneOf { name: host_name, cases: host_cases }, Crossing::OneOf { name, cases }) => {
            host_name == name
                && host_cases.len() == cases.len()
                && host_cases.iter().zip(cases).all(|((host_case, host_fields), case)| {
                    *host_case == case.name
                        && host_fields.len() == case.fields.len()
                        && host_fields.iter().zip(&case.fields).all(|((host_field, host_type), (field, crossing))| {
                            host_field == field && fits(host_type, crossing)
                        })
                })
        }
        _ => false,
    }
}

/// The doors as a value the debugger works out sees them: none (D204).
struct NoDoors;

impl crate::vm::machine::DoorCaller for NoDoors {
    fn call_door(&self, _door: u32, _bits: &[u64], _values: &mut Vec<Value>) -> crate::vm::machine::DoorAnswer {
        crate::vm::machine::DoorAnswer::Mistake("a value the debugger gives a name can't call a door".to_owned())
    }
}

/// trace: D204. A new value for a `mut` name the debugger changes, written as a script writes a value. It's checked as
/// a value given to a name of type `type_text` is, with the script's own types and the host's, and worked out as Lohk
/// works out any line, quietly, in memory of its own: none of the script's names, procedures or doors, which would
/// reach the paused script's own state, or the game's.
#[cold]
pub(crate) fn read_debug_value(
    (source, files): (&str, &[FilePart]),
    doors: &Doors,
    limits: Limits,
    written: &str,
    type_text: &str,
) -> Result<Value, String> {
    if written.contains('\n') || written.trim().is_empty() {
        return Err("a new value is written on one line".to_owned());
    }
    // The value is read as a procedure's result, which the editor never sees, so a message about one says only what
    // the value is.
    let what = |message: &Message| {
        let what = message.what.clone().unwrap_or_else(|| "it can't be read".to_owned());
        match what.strip_prefix("this `return` gives ").and_then(|rest| rest.split_once(", but the procedure gives")) {
            Some((found, _)) => format!("this is {found}"),
            None => what,
        }
    };
    // Read together with the script, so its types are known, then kept apart from everything in it that runs.
    let procedure = format!("proc changed_value -> {type_text}\n    return {}\nend\n", written.trim());
    let signatures = doors.shared_signatures();
    let (types, units) = (doors.shared_types(), doors.unit_groups());
    let inspection = if files.is_empty() {
        let combined = format!("{}\n{procedure}", source.trim_end());
        let mut tree = parse(&combined).map_err(|message| what(&message))?;
        let Some(value) = tree.items.pop() else { return Err("it can't be read".to_owned()) };
        super::files::only_types(&mut tree);
        tree.items.push(value);
        crate::check::inspect(&tree, &signatures, &types, units)
    } else {
        // trace: D277
        WholeScript::again(files, source)
            .and_then(|whole| {
                whole.with_value(&procedure, |files| crate::check::inspect_files(files, &signatures, &types, units))
            })
            .map_err(|message| what(&message))?
    };
    if let Some(refused) =
        inspection.messages.iter().find(|message| message.concern != crate::message::Concern::NotUsedYet)
    {
        return Err(what(refused));
    }
    let compiled =
        crate::compile::compiler::compile(&inspection.program, &signatures).map_err(|message| what(&message))?;
    let Some(procedure) = compiled.procedures.iter().find(|procedure| procedure.name == "changed_value") else {
        return Err("it can't be worked out".to_owned());
    };
    let mut machine = Machine { heap: Heap::new(limits.memory), ..Machine::default() };
    let full = |_| "it would take more memory than the script may hold".to_owned();
    machine.heap.charge((compiled.global_count as usize).saturating_mul(crate::vm::heap::SLOT_COST)).map_err(full)?;
    machine.globals = vec![0; compiled.global_count as usize];
    for text in &compiled.texts {
        let handle = machine.heap.new_text(text, text.len()).map_err(full)?;
        machine.texts.push(handle);
    }
    for number in &compiled.numbers {
        let handle = machine.heap.new_number(number.clone()).map_err(full)?;
        machine.numbers.push(handle);
    }
    let mut task = Task::default();
    task.start(&mut machine.heap, procedure.entry, procedure.frame_size).map_err(full)?;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        run(&mut machine, &mut task, &compiled, &NoDoors, limits.steps, compiled.built_in_failures)
    }));
    match outcome {
        Ok(Ok(Outcome::Finished)) => {
            let slot = task.stack.first().copied().unwrap_or(0);
            to_value(slot, &procedure.result, &machine.heap, &compiled.layouts)
                .map_err(|_| "it can't be worked out".to_owned())
        }
        Ok(Ok(Outcome::Failed(failure))) => Err(format!("it fails with `{}`", compiled.failure_name(failure))),
        Ok(Err((Stop::CheckFailed { what, .. } | Stop::NotDesigned(what) | Stop::HostMistake(what), _))) => Err(what),
        Ok(Err((Stop::OutOfSteps, _))) => Err("it takes more steps than the script may take".to_owned()),
        Ok(Err((Stop::OutOfMemory { .. }, _))) => Err("it would take more memory than the script may hold".to_owned()),
        _ => Err("it can't be worked out".to_owned()),
    }
}

impl Script {
    /// A task's DAP thread, for the debugger: the script's top level is its first, and each task its place plus 2
    /// (D203).
    fn thread_of(&self, task: TaskId) -> u32 {
        crate::debug::top_thread(self.debug_id).saturating_add(task.index).saturating_add(1)
    }

    /// Loads a script: reads it, checks it, compiles it, and runs its top level once (D4, D17, D48).
    ///
    /// `name` is the file's name, as `goblin.lohk`, for messages. The script gets these doors and limits, and
    /// nothing else.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Refused`] with every message when the script doesn't pass checking, and
    /// [`Error::Stopped`] when its top level stops.
    pub fn load(name: &str, source: &str, doors: &Doors, limits: Limits) -> Result<Script, Error> {
        Self::load_as(name, source, doors, limits, Shortcuts::All)
    }

    /// Loads a script compiled plainly, with none of the compiler's shortcuts for a list's items. It runs the same
    /// script to the same answers, only slower: the fuzzer loads every script both ways and compares them.
    ///
    /// # Errors
    ///
    /// As [`Script::load`].
    #[doc(hidden)]
    pub fn load_plainly(name: &str, source: &str, doors: &Doors, limits: Limits) -> Result<Script, Error> {
        Self::load_as(name, source, doors, limits, Shortcuts::None)
    }

    /// Loads a script compiled with every shortcut but names letting go of their values early (D186). It gives the
    /// same results; only the copies it makes, and so the steps and memory they're counted as, can differ. The test
    /// runner and the fuzzer run every script both ways and compare them.
    ///
    /// # Errors
    ///
    /// As [`Script::load`].
    #[doc(hidden)]
    pub fn load_without_letting_go_early(
        name: &str,
        source: &str,
        doors: &Doors,
        limits: Limits,
    ) -> Result<Script, Error> {
        Self::load_as(name, source, doors, limits, Shortcuts::AllButLettingGoEarly)
    }

    fn load_as(name: &str, source: &str, doors: &Doors, limits: Limits, shortcuts: Shortcuts) -> Result<Script, Error> {
        let plain = shortcuts != Shortcuts::All;
        // The same text loaded again with the same doors has already been checked and compiled.
        let prepared = match doors.kept(name, source).filter(|_| !plain) {
            Some(loaded) => Ok(Ok(loaded)),
            None => catch_unwind(AssertUnwindSafe(|| Self::prepare(name, source, doors, shortcuts))).map(|prepared| {
                prepared.map(|(compiled, whole)| {
                    let loaded = Loaded {
                        source: ScriptText::Shared(whole.map_or_else(|| source.into(), Arc::from)),
                        compiled: Arc::new(compiled),
                        name: name.into(),
                    };
                    if !plain {
                        doors.keep(loaded.clone());
                    }
                    loaded
                })
            }),
        };
        let loaded = match prepared {
            Ok(Ok(loaded)) => loaded,
            Ok(Err(messages)) => return Err(Error::Refused(Messages { list: messages })),
            Err(_) => {
                let mut message = Message::internal("loading a script went wrong");
                name.clone_into(&mut message.file);
                return Err(Error::Stopped(message));
            }
        };
        Self::from_loaded(loaded, name, doors, limits, false)
    }

    /// A script from what was compiled, set up and with its top level run.
    pub(crate) fn from_loaded(
        loaded: Loaded,
        name: &str,
        doors: &Doors,
        limits: Limits,
        from_file: bool,
    ) -> Result<Script, Error> {
        let Loaded { source: shared_source, compiled, name: kept_name } = loaded;
        let failures = compiled.built_in_failures;
        // The name is shared with the last script loaded from this text under it, as it usually is.
        let shared_name = if *kept_name == *name { kept_name } else { Arc::from(name) };
        let mut script = Script {
            name: shared_name,
            source: shared_source,
            compiled,
            doors: doors.clone(),
            machine: Machine { heap: Heap::new(limits.memory), ..Machine::default() },
            tasks: Tasks::default(),
            limits,
            stopped: None,
            spare_task: None,
            changed: Vec::new(),
            failures,
            from_file,
            debugger: None,
            debugging: None,
            debug_id: 0,
        };
        script.start()?;
        Ok(script)
    }

    /// trace: D202. Loads a script to run under Lohk's debugger: compiled with a mark at each statement's start, where
    /// the debugger decides whether it pauses, and with every door's answer recorded for stepping back (D205). The
    /// host calls [`crate::debug::Debugger::begin_run`] first. Loading runs the top level, so a breakpoint there
    /// pauses the loading itself, until the editor moves the script on.
    ///
    /// # Errors
    ///
    /// As [`Script::load`].
    #[cold]
    pub fn load_for_debugger(
        name: &str,
        source: &str,
        doors: &Doors,
        limits: Limits,
        debugger: &crate::debug::Debugger,
    ) -> Result<Script, Error> {
        let prepared = catch_unwind(AssertUnwindSafe(|| {
            Self::prepare_with(name, source, doors, |program, signatures| {
                crate::compile::compiler::compile_for_debugger(&program, signatures)
            })
        }));
        let (compiled, whole) = match prepared {
            Ok(Ok(prepared)) => prepared,
            Ok(Err(messages)) => return Err(Error::Refused(Messages { list: messages })),
            Err(_) => {
                let mut message = Message::internal("loading a script went wrong");
                name.clone_into(&mut message.file);
                return Err(Error::Stopped(message));
            }
        };
        let failures = compiled.built_in_failures;
        let mut script = Script {
            name: Arc::from(name),
            source: ScriptText::Shared(whole.map_or_else(|| source.into(), Arc::from)),
            compiled: Arc::new(compiled),
            doors: doors.clone(),
            machine: Machine { heap: Heap::new(limits.memory), ..Machine::default() },
            tasks: Tasks::default(),
            limits,
            stopped: None,
            spare_task: None,
            changed: Vec::new(),
            failures,
            from_file: false,
            debugger: Some(debugger.clone()),
            debugging: None,
            debug_id: debugger.add_script(name),
        };
        script.start()?;
        Ok(script)
    }

    /// Checks a script against a host's doors without running any of it (D17).
    ///
    /// # Errors
    ///
    /// Returns [`Error::Refused`] with every message when the script doesn't pass checking.
    pub fn check(name: &str, source: &str, doors: &Doors) -> Result<(), Error> {
        match catch_unwind(AssertUnwindSafe(|| Self::prepare(name, source, doors, Shortcuts::All))) {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(messages)) => Err(Error::Refused(Messages { list: messages })),
            Err(_) => {
                let mut message = Message::internal("checking a script went wrong");
                name.clone_into(&mut message.file);
                Err(Error::Stopped(message))
            }
        }
    }

    /// Reads, checks and compiles a script for a `.lohkc` file (D141).
    pub(crate) fn prepare_for_file(name: &str, source: &str, doors: &Doors) -> Result<Prepared, Vec<Message>> {
        Self::prepare(name, source, doors, Shortcuts::All)
    }

    /// The whole text of a script and every file it uses, for a cache to know it by, or nothing when one can't be read.
    #[cold]
    pub(crate) fn prepare_whole(name: &str, source: &str, doors: &Doors) -> Option<String> {
        let files = doors.files().map(|files| |path: &[&str]| files(path));
        let files = files.as_ref().map(|files| files as super::files::FilesFrom);
        catch_unwind(AssertUnwindSafe(|| WholeScript::read(name, source, files))).ok()?.ok().map(|whole| whole.text)
    }

    /// The script's text, as it was loaded.
    #[must_use]
    pub(crate) fn source_text(&self) -> &str {
        self.source.as_str()
    }

    /// What the script compiled to.
    #[must_use]
    pub(crate) fn compiled_script(&self) -> &Compiled {
        &self.compiled
    }

    fn prepare(name: &str, source: &str, doors: &Doors, shortcuts: Shortcuts) -> Result<Prepared, Vec<Message>> {
        Self::prepare_with(name, source, doors, |program, signatures| compile_taking(program, signatures, shortcuts))
    }

    /// Reads and checks a script, with every file it uses (D276), and compiles it with `compile`. Every message has its file
    /// and line.
    fn prepare_with(
        name: &str,
        source: &str,
        doors: &Doors,
        compile: impl FnOnce(Program, &[DoorSignature]) -> Result<Compiled, Message>,
    ) -> Result<Prepared, Vec<Message>> {
        let signatures = doors.shared_signatures();
        let prepared = match parse(source) {
            Ok(tree) if !tree.uses.is_empty() => return Self::prepare_files(name, source, doors, compile),
            Ok(tree) => {
                let program = check(&tree, &signatures, &doors.shared_types(), doors.unit_groups());
                // The tree's lists are kept for the next script loaded on this thread (D140).
                crate::syntax::spare::recycle(tree);
                program.and_then(|program| compile(program, &signatures).map_err(|message| vec![message]))
            }
            Err(message) => Err(vec![message]),
        };
        match prepared {
            Ok(compiled) => Ok((compiled, None)),
            Err(messages) => Err(located(messages, &[], name, source)),
        }
    }

    /// trace: D277. [`Script::prepare_with`] for a script that uses others. It's on its own, so that loading a script in one file
    /// goes past none of it.
    #[cold]
    #[inline(never)]
    fn prepare_files(
        name: &str,
        source: &str,
        doors: &Doors,
        compile: impl FnOnce(Program, &[DoorSignature]) -> Result<Compiled, Message>,
    ) -> Result<Prepared, Vec<Message>> {
        let signatures = doors.shared_signatures();
        let files = doors.files().map(|files| |path: &[&str]| files(path));
        let files = files.as_ref().map(|files| files as super::files::FilesFrom);
        let whole = WholeScript::read(name, source, files).map_err(|message| vec![message])?;
        let compiled = whole
            .checked(false, |files| {
                check_files(files, &signatures, &doors.shared_types(), doors.unit_groups())
                    .and_then(|program| compile(program, &signatures).map_err(|message| vec![message]))
            })
            .unwrap_or_else(|message| Err(vec![message]));
        let WholeScript { text, parts, .. } = whole;
        match compiled {
            Ok(mut compiled) => {
                compiled.files = parts;
                Ok((compiled, Some(text)))
            }
            Err(messages) => Err(located(messages, &parts, name, &text)),
        }
    }

    /// Sets the script's memory up and runs its top level (D4). Under the debugger, stepping back inside the top level
    /// sets it up and runs it again, quietly, up to the earlier statement (D205, D215).
    fn start(&mut self) -> Result<(), Error> {
        if self.debugger.is_none() {
            return self.start_once();
        }
        self.start_debugged()
    }

    /// [`Script::start`] under the debugger, out of the way of a usual load.
    #[cold]
    #[inline(never)]
    fn start_debugged(&mut self) -> Result<(), Error> {
        loop {
            match self.start_once() {
                Err(Error::Stopped(_))
                    if self.debugger.as_ref().is_some_and(|debugger| {
                        debugger.rewinding_to(self.debug_id).is_some()
                            && !debugger.ended()
                            && self.stopped_by_rewinding()
                    }) =>
                {
                    self.stopped = None;
                    self.machine = Machine { heap: Heap::new(self.limits.memory), ..Machine::default() };
                    if let Some(debugger) = &self.debugger {
                        debugger.begin_script_run(self.debug_id);
                    }
                }
                ended => return ended,
            }
        }
    }

    /// Whether the script stopped because the debugger went back to an earlier statement (D205).
    fn stopped_by_rewinding(&self) -> bool {
        self.stopped.as_ref().is_some_and(|message| message.what.as_deref() == Some(REWOUND))
    }

    fn start_once(&mut self) -> Result<(), Error> {
        let globals = self.compiled.global_count as usize;
        let mut set_up = || -> Result<(), crate::vm::heap::HeapError> {
            self.machine.heap.charge(globals.saturating_mul(crate::vm::heap::SLOT_COST))?;
            self.machine.globals = vec![0; globals];
            for text in &self.compiled.texts {
                let handle = self.machine.heap.new_text(text, text.len())?;
                self.machine.texts.push(handle);
            }
            for number in &self.compiled.numbers {
                let handle = self.machine.heap.new_number(number.clone())?;
                self.machine.numbers.push(handle);
            }
            Ok(())
        };
        if let Err(error) = set_up() {
            return Err(self.stop(Stop::from(error), 0));
        }
        let mut task = Task::default();
        if let Err(error) =
            task.start(&mut self.machine.heap, self.compiled.top_level_entry, self.compiled.top_level_frame_size)
        {
            return Err(self.stop(Stop::from(error), 0));
        }
        if let Some(debugger) = &self.debugger {
            debugger.enter(self.debug_id, Some(crate::debug::top_thread(self.debug_id)));
        }
        let outcome = self.run(&mut task, self.limits.steps, true);
        if let Some(debugger) = &self.debugger {
            debugger.left(self.debug_id, None, crate::debug::RunEnd::Finished);
        }
        match outcome {
            Ok(Outcome::Finished) => {
                task.finish(&mut self.machine.heap);
                if self.machine.heap.has_wholes() {
                    self.let_go_of_wholes(None);
                }
                // The top level's room is where the first call runs.
                self.spare_task = Some(task);
                Ok(())
            }
            // trace: D217. A quiet replay of the past can stop in the top level, which is kept to be looked at.
            Ok(Outcome::DebugPaused { site, .. })
                if self.debugger.as_ref().is_some_and(crate::debug::Debugger::is_quiet) =>
            {
                self.debugging().top_pause = Some((task, site));
                Ok(())
            }
            Ok(Outcome::Paused | Outcome::Failed(_) | Outcome::DebugPaused { .. } | Outcome::Widen { .. }) => Err(self
                .stop(Stop::Internal("the top level paused or failed, which checking rules out".to_owned()), task.pc)),
            Err((stop, pc)) => Err(self.stop(stop, pc)),
        }
    }

    /// Runs a task until it finishes, pauses or stops, with `steps` to spend: a fresh step budget (D53), or what a
    /// pause for the debugger left (D203). `loading` is for the top level.
    fn run(&mut self, task: &mut Task, steps: u64, loading: bool) -> Result<Outcome, (Stop, usize)> {
        let mut outcome = self.run_once(task, steps, loading);
        while let Ok(Outcome::Widen { steps_left }) = outcome {
            self.widen(task)?;
            outcome = self.run_once(task, steps_left, loading);
        }
        outcome
    }

    /// trace: D243. Makes the script able to hold whole numbers past 64 bits, or lets go of the ones nothing uses,
    /// with every task's stack at hand.
    #[cold]
    #[inline(never)]
    fn widen(&mut self, task: &Task) -> Result<(), (Stop, usize)> {
        let mut stacks: Vec<&[u64]> = vec![&task.stack];
        let parked = self.tasks.iter().filter_map(|slot| slot.running.as_ref());
        stacks.extend(parked.map(|running| running.task.stack.as_slice()));
        self.machine.widen(&stacks, &self.compiled).map_err(|stop| (stop, task.pc))
    }

    /// As [`Script::run`], up to where the script must be made ready for a big number.
    fn run_once(&mut self, task: &mut Task, steps: u64, loading: bool) -> Result<Outcome, (Stop, usize)> {
        let (machine, compiled, doors) = (&mut self.machine, &self.compiled, &self.doors);
        let (failures, source, limits) = (self.failures, &self.source, self.limits);
        // The script's text is read only when the debugger works out a new value (D204).
        let reader = |written: &str, type_text: &str| {
            read_debug_value((source.as_str(), &compiled.files), doors, limits, written, type_text)
        };
        let script = self.debug_id;
        let debugging = self.debugger.as_ref().map(|debugger| crate::debug::DebugCaller {
            doors,
            debugger,
            loading,
            reader: &reader,
            script,
        });
        let caller: &dyn crate::vm::machine::DoorCaller = match &debugging {
            Some(debugging) => debugging,
            None => doors,
        };
        // A bug in Lohk must never take the host down with it (D14): it's caught and told like any other stop.
        match catch_unwind(AssertUnwindSafe(|| run(machine, task, compiled, caller, steps, failures))) {
            Ok(outcome) => outcome,
            Err(_) => Err((Stop::Internal("the VM went wrong while running".to_owned()), task.pc)),
        }
    }

    /// Stops the whole script: every task is over, its memory is freed, and the host is told why (D14, D54).
    fn stop(&mut self, stop: Stop, pc: usize) -> Error {
        let index = pc.saturating_sub(1);
        let mut place = self.compiled.places.get(index).copied().unwrap_or_default();
        // A check that fails in an instruction made of two fails in its first part, the maths, whose place is kept
        // apart from the instruction's own.
        if matches!(stop, Stop::CheckFailed { .. })
            && let Ok(found) = self.compiled.fused_places.binary_search_by_key(&index, |&(at, _)| at as usize)
            && let Some(&(_, maths)) = self.compiled.fused_places.get(found)
        {
            place = maths;
        }
        let mut message = match stop {
            Stop::CheckFailed { what, when, why } => {
                let mut message = Message::new(MessageKind::CheckFailed, place, what);
                message.when = when;
                message.why = why;
                message
            }
            Stop::OutOfSteps => Message::new(MessageKind::LimitReached, place, "the script ran out of steps")
                .with_when(format!("its host allows {} steps for each run between pauses", self.limits.steps))
                .with_why("a script that runs too long without pausing is stopped, so that it can't freeze its host."),
            Stop::OutOfMemory { needed, in_use, cap } => {
                Message::new(MessageKind::LimitReached, place, "the script ran out of memory")
                    .with_when(format!("it needed {needed} more bytes, with {in_use} in use; its host allows {cap}"))
                    .with_why("a script that would hold more memory than its host allows is stopped.")
            }
            Stop::Crashed { failure } => {
                let name = self.compiled.failure_name(failure).to_owned();
                // trace: Unio D152
                Message::new(MessageKind::Failed, place, format!("this failed with `{name}`"))
                    .with_why("`?? crash` stops the script when the call before it fails.")
            }
            Stop::NotDesigned(what) => Message::not_designed_yet(place, what),
            // trace: D243. Only what a host passes gets here: a number kept with no room left for it.
            Stop::Widen => Message::new(MessageKind::LimitReached, place, "the script ran out of memory")
                .with_when(format!("its host allows {} bytes", self.limits.memory))
                .with_why("a script that would hold more memory than its host allows is stopped."),
            // trace: D205. Only the debugger asks for this, and it runs the script again itself.
            Stop::Rewound => Message::new(MessageKind::LimitReached, place, REWOUND)
                .with_why("stepping back runs the script again from its start, quietly, up to the earlier line."),
            Stop::HostMistake(detail) => {
                let mut message =
                    Message::new(MessageKind::Internal, place, format!("the host's own code went wrong: {detail}"));
                message.why =
                    Some("this is a mistake in the program that runs this script, not in the script.".to_owned());
                message
            }
            Stop::Internal(detail) => {
                let mut message = Message::internal(detail);
                message.place = place;
                // trace: D141. Verifying can't see every change to a file, and a changed one can trip the VM's own
                // checks, which keep the host safe all the same.
                if self.from_file {
                    message.why = Some(format!(
                        "this script was loaded from a `.lohkc` file, which may have been changed after it was built; build it again with `lohk build`. If it wasn't changed, this is a bug in Lohk: please report it at {}.",
                        crate::message::REPORT_ADDRESS
                    ));
                }
                message
            }
        };
        message.locate_in(&self.compiled.files, &self.name, self.source.as_str());
        self.stopped = Some(message.clone());
        self.tasks.clear();
        self.machine = Machine::default();
        Error::Stopped(message)
    }

    fn check_running(&self) -> Result<(), Error> {
        match &self.stopped {
            Some(message) => Err(Error::Stopped(message.clone())),
            None => Ok(()),
        }
    }

    fn procedure(&self, name: &str) -> Result<(usize, &CompiledProcedure), Error> {
        find_procedure(&self.compiled, name)
            .ok_or_else(|| refusal(&self.name, format!("`{}` has no procedure named `{name}`", self.name)))
    }

    /// Matches a call's arguments to the procedure's parameters, by position and label (D41, D42).
    fn bind(&self, procedure: &CompiledProcedure, arguments: &[Argument]) -> Result<Vec<Value>, Error> {
        let name = &procedure.name;
        let count = procedure.parameters.len();
        let mut bound: Vec<Option<Value>> = vec![None; count];
        let mut next = 0usize;
        for argument in arguments {
            let position = if let Some(label) = &argument.label {
                procedure
                    .parameters
                    .iter()
                    .position(|parameter| parameter.label.as_deref() == Some(label.as_str()))
                    .ok_or_else(|| refusal(&self.name, format!("`{name}` has no label `{label}:`")))?
            } else {
                let found = (next..count).find(|&candidate| {
                    procedure.parameters.get(candidate).is_some_and(|parameter| parameter.label.is_none())
                });
                found.ok_or_else(|| {
                    refusal(&self.name, format!("`{name}` doesn't take this many unlabelled arguments"))
                })?
            };
            if argument.label.is_none() {
                next = position + 1;
            }
            match bound.get_mut(position) {
                Some(slot) if slot.is_none() => *slot = Some(argument.value.clone()),
                _ => return Err(refusal(&self.name, format!("an argument of `{name}` is given twice"))),
            }
        }
        let mut values = Vec::with_capacity(count);
        for (given, parameter) in bound.into_iter().zip(&procedure.parameters) {
            if let Some(value) = given.or_else(|| parameter.default.clone()) {
                values.push(value);
            } else {
                let what = match &parameter.label {
                    Some(label) => format!("this call to `{name}` leaves out `{label}:`"),
                    None => format!("this call to `{name}` leaves out `{}`", parameter.name),
                };
                return Err(refusal(&self.name, what));
            }
        }
        Ok(values)
    }

    /// Calls one of the script's procedures by name, with values (D4). The call is a task (D51).
    ///
    /// # Errors
    ///
    /// [`Error::Refused`] when the call doesn't fit the procedure, [`Error::Failed`] when the procedure fails on
    /// purpose, and [`Error::Stopped`] when the script stops.
    pub fn call_values(&mut self, procedure: &str, arguments: &[Argument]) -> Result<Called<Value>, Error> {
        self.check_running()?;
        // Borrowed where it lies, with no hold taken on it, which would cost two atomic operations a call (D140).
        let compiled = &self.compiled;
        // trace: D226. A method is called by its type and name, as `Enemy.take_damage`, with the value first.
        let Some((index, found)) = find_procedure(compiled, procedure) else {
            return Err(refusal(&self.name, format!("`{}` has no procedure named `{procedure}`", self.name)));
        };
        // trace: D161, D226. A generic procedure's types are filled in by the host's arguments, as a script's call
        // fills them in: the instance they fit.
        let (index, found) = if found.generic {
            let fitting = compiled.procedures.iter().enumerate().find(|(_, instance)| {
                !instance.generic
                    && same_name(&instance.name, &found.name)
                    && instance.parameters.len() == arguments.len()
                    && arguments
                        .iter()
                        .zip(&instance.parameters)
                        .all(|(argument, parameter)| value_fits(&argument.value, &parameter.crossing, 0))
            });
            let Some(fitting) = fitting else {
                let mut message = Message::not_built_yet(
                    Place::default(),
                    format!(
                        "a host calling `{procedure}`, a generic procedure, with types no call in the script fills it in with, isn't"
                    ),
                );
                message.file = self.name.to_string();
                return Err(Error::Refused(Messages::one(message)));
            };
            fitting
        } else {
            (index, found)
        };
        // The usual call gives every argument in order with no labels; anything else is matched up by label.
        let plain = arguments.len() == found.parameters.len()
            && arguments
                .iter()
                .zip(&found.parameters)
                .all(|(argument, parameter)| argument.label.is_none() && parameter.label.is_none());
        let bound = if plain { None } else { Some(self.bind(found, arguments)?) };
        let (entry, frame_size) = (found.entry, found.frame_size);
        // A call runs in the room the last finished one left, when there is one.
        let mut task = self.spare_task.take().unwrap_or_default();
        if let Err(error) = task.start(&mut self.machine.heap, entry, frame_size) {
            return Err(self.stop(Stop::from(error), entry as usize));
        }
        // The arguments go in as copies (D15), in the registers after the one the result comes back in.
        for (position, parameter) in found.parameters.iter().enumerate() {
            let value = match &bound {
                Some(values) => values.get(position),
                None => arguments.get(position).map(|argument| &argument.value),
            };
            let Some(value) = value else { continue };
            let crossing = &parameter.crossing;
            let slot = match plain_slot(value, crossing, &self.machine.heap) {
                Some(slot) => Ok(slot),
                None => to_slot(value, crossing, &mut self.machine.heap, &self.compiled.layouts),
            };
            match slot {
                Ok(slot) => {
                    if let Some(register) = task.stack.get_mut(position + 1) {
                        *register = slot;
                    }
                }
                Err(error) => {
                    for (earlier, parameter) in found.parameters.iter().enumerate().take(position) {
                        if parameter.crossing.is_reference() {
                            let slot = task.stack.get(earlier + 1).copied().unwrap_or(0);
                            self.machine.heap.release(slot, &self.compiled.layouts);
                        }
                    }
                    task.finish(&mut self.machine.heap);
                    return Err(match error {
                        CrossingError::Heap(error) => self.stop(Stop::from(error), entry as usize),
                        CrossingError::WrongType { found, .. } => refusal(
                            &self.name,
                            format!(
                                "argument {} of `{procedure}` is {}, but the call gives {found}",
                                position + 1,
                                self.compiled.types.describe(parameter.type_id)
                            ),
                        ),
                        // trace: D72
                        CrossingError::TooDeep => refusal(
                            &self.name,
                            format!(
                                "argument {} of `{procedure}` is nested more than {DEEPEST} deep, too deep to go into a script",
                                position + 1
                            ),
                        ),
                    });
                }
            }
        }
        let running = Running { task, procedure: index, debug: None };
        if self.debugger.is_none() {
            return self.drive_without_debugger(running, None);
        }
        self.remember(HostAction::Call { procedure: procedure.to_owned(), arguments: arguments.to_vec() });
        self.act(running, None)
    }

    /// A call or resume with no debugger, kept apart from the debugger's way: sharing one route cost every host's
    /// call 3 ns (D202's "pays nothing").
    fn drive_without_debugger(&mut self, mut running: Running, reuse: Option<TaskId>) -> Result<Called<Value>, Error> {
        let outcome = self.run_without_debugger(&mut running.task);
        self.settle(outcome, running, reuse)
    }

    /// Runs a task with a fresh step budget (D53), with no debugger.
    fn run_without_debugger(&mut self, task: &mut Task) -> Result<Outcome, (Stop, usize)> {
        let mut outcome = self.run_quickly(task, self.limits.steps);
        while let Ok(Outcome::Widen { steps_left }) = outcome {
            self.widen(task)?;
            outcome = self.run_quickly(task, steps_left);
        }
        outcome
    }

    /// As [`Script::run_without_debugger`], up to where the script must be made ready for a big number.
    #[inline]
    fn run_quickly(&mut self, task: &mut Task, steps: u64) -> Result<Outcome, (Stop, usize)> {
        let (machine, compiled, doors) = (&mut self.machine, &self.compiled, &self.doors);
        let failures = self.failures;
        match catch_unwind(AssertUnwindSafe(|| run(machine, task, compiled, doors, steps, failures))) {
            Ok(outcome) => outcome,
            Err(_) => Err((Stop::Internal("the VM went wrong while running".to_owned()), task.pc)),
        }
    }

    /// The host calls or resumes a task: while debugging, the script is kept as it is now, for stepping back (D205).
    fn act(&mut self, running: Running, reuse: Option<TaskId>) -> Result<Called<Value>, Error> {
        self.keep_for_stepping_back(&running);
        self.drive(running, reuse, self.limits.steps)
    }

    /// trace: D205. Keeps the script as the host calls or resumes it, for stepping back.
    #[cold]
    #[inline(never)]
    fn keep_for_stepping_back(&mut self, running: &Running) {
        if let Some(debugger) = self.debugger.as_ref().filter(|debugger| !debugger.is_quiet()) {
            let (events, replayed) = debugger.host_acts(self.debug_id);
            let snapshot = Snapshot { machine: self.machine.clone(), running: running.clone(), events, replayed };
            self.debugging().snapshot = Some(snapshot);
        }
    }

    /// Tells the debugger a run of a task starts.
    #[cold]
    #[inline(never)]
    fn debug_enter(&self, reuse: Option<TaskId>) {
        if let Some(debugger) = &self.debugger {
            debugger.enter(self.debug_id, reuse.map(|task| self.thread_of(task)));
        }
    }

    /// Tells the debugger how a run of a task ended.
    #[cold]
    #[inline(never)]
    fn debug_left(&self, outcome: &Result<Outcome, (Stop, usize)>, reuse: Option<TaskId>) {
        if let Some(debugger) = &self.debugger {
            let end = match outcome {
                Ok(Outcome::Paused) => crate::debug::RunEnd::Door,
                Ok(Outcome::DebugPaused { .. }) => crate::debug::RunEnd::Debugger,
                _ => crate::debug::RunEnd::Finished,
            };
            debugger.left(self.debug_id, reuse.map(|task| self.thread_of(task)), end);
        }
    }

    /// Runs a task on, with `steps` to spend, and deals with how it ends. `reuse` is the task's place when it was
    /// paused before.
    fn drive(&mut self, mut running: Running, reuse: Option<TaskId>, steps: u64) -> Result<Called<Value>, Error> {
        if self.debugger.is_some() {
            self.debug_enter(reuse);
        }
        let outcome = self.run(&mut running.task, steps, false);
        self.settle(outcome, running, reuse)
    }

    /// Deals with how a run of a task ended.
    fn settle(
        &mut self,
        outcome: Result<Outcome, (Stop, usize)>,
        mut running: Running,
        reuse: Option<TaskId>,
    ) -> Result<Called<Value>, Error> {
        let procedure_index = running.procedure;
        let Some(procedure) = self.compiled.procedures.get(procedure_index) else {
            return Err(self.stop(Stop::Internal("a task lost its procedure".to_owned()), 0));
        };
        if self.debugger.is_some() {
            self.debug_left(&outcome, reuse);
        }
        match outcome {
            Ok(Outcome::Paused) => Ok(Called::Paused(self.park(running, reuse))),
            Ok(Outcome::DebugPaused { site, steps_left }) => {
                running.debug = Some(Box::new(DebugPause { site, steps_left }));
                let id = self.park(running, reuse);
                if let (Some(debugger), Some(procedure)) =
                    (&self.debugger, self.compiled.procedures.get(procedure_index))
                {
                    debugger.stopped(self.thread_of(id), &procedure.name);
                }
                Ok(Called::Paused(id))
            }
            Ok(Outcome::Finished) => {
                // Where the procedure returned, for a value that can't go to the host.
                let returned_at = running.task.pc;
                // trace: D226. Each `mut` parameter's value goes back to the host with the result.
                let mut changed = Vec::new();
                for (position, parameter) in procedure.parameters.iter().enumerate().filter(|(_, found)| found.lent) {
                    let slot = running.task.stack.get(position + 1).copied().unwrap_or(0);
                    let value = match plain_value(slot, &parameter.crossing, &self.machine.heap) {
                        Some(value) => Ok(value),
                        None => to_value(slot, &parameter.crossing, &self.machine.heap, &self.compiled.layouts),
                    };
                    if parameter.crossing.is_reference() {
                        self.machine.heap.release(slot, &self.compiled.layouts);
                    }
                    match value {
                        Ok(value) => changed.push(value),
                        Err(error) => return Err(self.stop(Stop::from(error), returned_at)),
                    }
                }
                self.changed = changed;
                let slot = running.task.stack.first().copied().unwrap_or(0);
                // A plain number, a `Bool` or nothing is read straight from its bits; anything else is copied out.
                let value = if let Some(value) = plain_value(slot, &procedure.result, &self.machine.heap) {
                    Ok(value)
                } else {
                    let value = to_value(slot, &procedure.result, &self.machine.heap, &self.compiled.layouts);
                    if procedure.result.is_reference() {
                        self.machine.heap.release(slot, &self.compiled.layouts);
                    }
                    value
                };
                self.end_task(&mut running, reuse);
                match value {
                    Ok(value) => Ok(Called::Finished(value)),
                    Err(error) => Err(self.stop(Stop::from(error), returned_at)),
                }
            }
            Ok(Outcome::Widen { .. }) => {
                Err(self.stop(Stop::Internal("a run that stopped to hold a big number".to_owned()), running.task.pc))
            }
            Ok(Outcome::Failed(failure)) => {
                // trace: D224, D226. A call that fails changes nothing: what its `mut` parameters held is let go.
                self.release_lent(&running);
                self.changed.clear();
                self.end_task(&mut running, reuse);
                Err(Error::Failed(self.compiled.failure_name(failure).to_owned()))
            }
            Err((stop, pc)) => Err(self.stop(stop, pc)),
        }
    }

    /// Keeps a paused task in its place, a new one when it had none, giving its id.
    fn park(&mut self, running: Running, reuse: Option<TaskId>) -> TaskId {
        let id = if let Some(id) = reuse {
            id
        } else {
            let free = self.tasks.iter().position(|slot| slot.running.is_none());
            let index = free.unwrap_or(self.tasks.len());
            if free.is_none() {
                self.tasks.push(TaskSlot::default());
            }
            let generation = self.tasks.get(index).map_or(0, |slot| slot.generation);
            TaskId { index: u32::try_from(index).unwrap_or(u32::MAX), generation }
        };
        if let Some(slot) = self.tasks.get_mut(id.index as usize) {
            slot.running = Some(running);
        }
        id
    }

    /// Ends a task that ran to its end or failed. The procedure took its arguments over and freed them itself (D15),
    /// so only the stack is left to give back.
    /// trace: D225, D226. Lets go of what a host's call lent its `mut` parameters, which the procedure leaves for its
    /// caller rather than letting go itself.
    fn release_lent(&mut self, running: &Running) {
        let Some(procedure) = self.compiled.procedures.get(running.procedure) else { return };
        for (position, parameter) in procedure.parameters.iter().enumerate() {
            if parameter.lent && parameter.crossing.is_reference() {
                let slot = running.task.stack.get(position + 1).copied().unwrap_or(0);
                self.machine.heap.release(slot, &self.compiled.layouts);
            }
        }
    }

    /// trace: D226. The values the last call that finished left in its `mut` parameters, in the order the procedure
    /// declares them: each is the changed value of what the host gave, as a host only ever holds copies (D15).
    #[must_use]
    pub fn changed_values(&self) -> &[Value] {
        &self.changed
    }

    fn end_task(&mut self, running: &mut Running, reuse: Option<TaskId>) {
        running.task.finish(&mut self.machine.heap);
        if self.machine.heap.has_wholes() {
            self.let_go_of_wholes(reuse);
        }
        // Its room is kept for the next call, unless one is kept already.
        if self.spare_task.is_none() {
            self.spare_task = Some(std::mem::take(&mut running.task));
        }
        if let Some(id) = reuse {
            self.retire(id);
        }
    }

    /// trace: D15, D243. Lets go of the big whole numbers a call made and nothing holds once it's over, when enough
    /// calls have paid for looking, so that a script that holds none any more runs in the quick loop again.
    #[cold]
    #[inline(never)]
    fn let_go_of_wholes(&mut self, over: Option<TaskId>) {
        if self.machine.heap.wholes_due_after_call() {
            self.let_go_now(over);
        }
    }

    /// Lets go of every big whole number nothing holds, but for a task that's `over`.
    fn let_go_now(&mut self, over: Option<TaskId>) {
        if !self.machine.heap.has_wholes() {
            return;
        }
        let over = over.map(|id| id.index as usize);
        let parked = self.tasks.iter().enumerate().filter(|(index, _)| Some(*index) != over);
        let stacks: Vec<&[u64]> =
            parked.filter_map(|(_, slot)| slot.running.as_ref()).map(|running| running.task.stack.as_slice()).collect();
        // It fails only when there's no band to pick, which is already picked here.
        let _ = self.machine.widen(&stacks, &self.compiled);
    }

    /// Frees a task's place, so its `TaskId` can't be used again.
    fn retire(&mut self, id: TaskId) {
        if let Some(slot) = self.tasks.get_mut(id.index as usize) {
            slot.running = None;
            slot.generation = slot.generation.wrapping_add(1);
        }
    }

    fn take_task(&mut self, id: TaskId) -> Result<Running, Error> {
        self.check_running()?;
        let taken = self
            .tasks
            .get_mut(id.index as usize)
            .filter(|slot| slot.generation == id.generation)
            .and_then(|slot| slot.running.take());
        match taken {
            Some(running) => Ok(running),
            None => Err(refusal(
                &self.name,
                "this task isn't paused: it has finished, or was cancelled, or belongs to another script",
            )),
        }
    }

    /// Resumes a paused task with the value its door gives (D49). The run gets a fresh step budget (D53).
    ///
    /// # Errors
    ///
    /// [`Error::Refused`] when the task isn't paused or the value isn't the door's type; otherwise as
    /// [`Script::call_values`].
    pub fn resume_with_value(&mut self, task: TaskId, value: &Value) -> Result<Called<Value>, Error> {
        self.check_running()?;
        if self.debugger.is_some() && self.paused_by(task) == Some(PausedBy::Debugger) {
            return Err(refusal(
                &self.name,
                "the debugger paused this task, not a door, so it goes on with `resume_debugged`, once the editor says so",
            ));
        }
        // The usual resume gives a plain value and the task pauses again: it's run where it sits, nothing moved. Under
        // the debugger, every resume is kept for stepping back, so none is run in place.
        let in_place = if self.debugger.is_some() {
            None
        } else {
            let Script { tasks, machine, compiled, doors, limits, failures, .. } = self;
            let slot = tasks.get_mut(task.index as usize).filter(|slot| slot.generation == task.generation);
            let running = slot.and_then(|slot| slot.running.as_mut());
            let plain = running.and_then(|running| {
                let waiting = running.task.waiting?;
                let site = compiled.door_sites.get(waiting.site as usize)?;
                let slot = plain_slot(value, &site.result, &machine.heap)?;
                *running.task.stack.get_mut(waiting.slot)? = slot;
                running.task.waiting = None;
                Some(running)
            });
            plain.map(|running| {
                let (steps, failures) = (limits.steps, *failures);
                let doors: &Doors = doors;
                let pc = running.task.pc;
                catch_unwind(AssertUnwindSafe(|| run(machine, &mut running.task, compiled, doors, steps, failures)))
                    .unwrap_or_else(|_| Err((Stop::Internal("the VM went wrong while running".to_owned()), pc)))
            })
        };
        match in_place {
            Some(Ok(Outcome::Paused)) => return Ok(Called::Paused(task)),
            // trace: D243. It goes on out of its place, as any run that has to be made ready does.
            Some(Ok(Outcome::Widen { steps_left })) => {
                let mut running = self.take_task(task)?;
                let outcome = self.widen(&running.task).and_then(|()| self.run(&mut running.task, steps_left, false));
                return self.settle(outcome, running, Some(task));
            }
            Some(outcome) => {
                let running = self.take_task(task)?;
                return self.settle(outcome, running, Some(task));
            }
            None => {}
        }
        let mut running = self.take_task(task)?;
        let Some(waiting) = running.task.waiting else {
            return Err(
                self.stop(Stop::Internal("a paused task that isn't waiting on a door".to_owned()), running.task.pc)
            );
        };
        let Some(site) = self.compiled.door_sites.get(waiting.site as usize) else {
            return Err(self.stop(Stop::Internal("a paused task whose door is gone".to_owned()), running.task.pc));
        };
        match to_slot(value, &site.result, &mut self.machine.heap, &self.compiled.layouts) {
            Ok(slot) => {
                if let Some(register) = running.task.stack.get_mut(waiting.slot) {
                    *register = slot;
                }
            }
            Err(CrossingError::Heap(error)) => return Err(self.stop(Stop::from(error), running.task.pc)),
            Err(error @ (CrossingError::WrongType { .. } | CrossingError::TooDeep)) => {
                let what = match error {
                    CrossingError::WrongType { wanted, found } => {
                        format!("the door this task waits on gives {wanted}, but it was resumed with {found}")
                    }
                    _ => format!(
                        "this task was resumed with a value nested more than {DEEPEST} deep, too deep to go into a script"
                    ),
                };
                // The task stays paused, as it was.
                if let Some(slot) = self.tasks.get_mut(task.index as usize) {
                    slot.running = Some(running);
                }
                return Err(refusal(&self.name, what));
            }
        }
        running.task.waiting = None;
        if self.debugger.is_none() {
            return self.drive_without_debugger(running, Some(task));
        }
        self.remember(HostAction::Resume { task, value: value.clone() });
        self.act(running, Some(task))
    }

    /// Cancels a paused task: it ends right at its pause, and the script's other tasks carry on (D54).
    ///
    /// # Errors
    ///
    /// [`Error::Refused`] when the task isn't paused, and [`Error::Stopped`] when the script has stopped.
    pub fn cancel(&mut self, task: TaskId) -> Result<(), Error> {
        if self.debugger.is_some() {
            self.remember(HostAction::Cancel { task });
        }
        let mut running = self.take_task(task)?;
        // What each of the task's frames holds at its pause is freed, the arguments the host gave among it (D15).
        for slot in running.task.held_slots(&self.compiled) {
            self.machine.heap.release(slot, &self.compiled.layouts);
        }
        self.release_lent(&running);
        running.task.finish(&mut self.machine.heap);
        self.retire(task);
        if running.debug.is_some()
            && let Some(debugger) = &self.debugger
        {
            debugger.dropped(self.thread_of(task));
        }
        Ok(())
    }

    /// What paused a task: a door (D49) or the debugger (D203). `None` when the task isn't paused.
    #[must_use]
    pub fn paused_by(&self, task: TaskId) -> Option<PausedBy> {
        let slot = self.tasks.get(task.index as usize).filter(|slot| slot.generation == task.generation)?;
        let running = slot.running.as_ref()?;
        Some(if running.debug.is_some() { PausedBy::Debugger } else { PausedBy::Door })
    }

    /// trace: D203. For a task the debugger paused: answers what the editor has asked since, and goes on once the
    /// editor says so, giving how the task came back, as [`Script::resume`] does. Until then it gives
    /// [`Called::Paused`] at once, so a host calls it whenever it likes, as each frame, and carries on with
    /// everything else meanwhile. A host with nothing else to do waits on [`crate::debug::Debugger::wait`] first.
    ///
    /// # Errors
    ///
    /// As [`Script::resume`].
    pub fn resume_debugged<R: FromLohk>(&mut self, task: TaskId) -> Result<Called<R>, Error> {
        self.check_running()?;
        if let Some(slot) = self.tasks.get(task.index as usize)
            && let Some(running) = &slot.running
        {
            self.check_result::<R>(running.procedure)?;
        }
        let called = self.resume_debugged_values(task)?;
        self.typed(called)
    }

    /// [`Script::resume_debugged`], giving a [`Value`].
    ///
    /// # Errors
    ///
    /// As [`Script::resume_debugged`].
    pub fn resume_debugged_values(&mut self, task: TaskId) -> Result<Called<Value>, Error> {
        self.check_running()?;
        let Some(debugger) = self.debugger.clone() else {
            return Err(refusal(&self.name, "this script isn't running under the debugger"));
        };
        match self.paused_by(task) {
            Some(PausedBy::Debugger) => {}
            Some(PausedBy::Door) => {
                return Err(refusal(&self.name, "this task waits on a door, so it's resumed with the door's value"));
            }
            None => {
                return Err(refusal(
                    &self.name,
                    "this task isn't paused: it has finished, or was cancelled, or belongs to another script",
                ));
            }
        }
        self.answer_editor(&debugger);
        match debugger.order(self.thread_of(task)) {
            None => Ok(Called::Paused(task)),
            Some(crate::debug::Order::Go) => {
                self.debugging().past = None;
                let mut running = self.take_task(task)?;
                let steps = running.debug.take().map_or(self.limits.steps, |pause| pause.steps_left);
                self.drive(running, Some(task), steps)
            }
            Some(crate::debug::Order::Rewind) => {
                self.debugging().past = None;
                self.rewind(task, &debugger)
            }
            Some(crate::debug::Order::Past(at)) => {
                self.look_back(task, &debugger, crate::debug::PastStop::At(at));
                Ok(Called::Paused(task))
            }
            Some(crate::debug::Order::PastStep(mode)) => {
                let from = self
                    .debugging
                    .as_ref()
                    .and_then(|debugging| debugging.past.as_ref())
                    .and_then(|past| past.debugger.as_ref())
                    .and_then(crate::debug::Debugger::stopped_at);
                match from {
                    Some(from) => self.look_back(task, &debugger, crate::debug::PastStop::After(from, mode)),
                    None => self.come_back(task, &debugger),
                }
                Ok(Called::Paused(task))
            }
            Some(crate::debug::Order::Present) => {
                self.come_back(task, &debugger);
                Ok(Called::Paused(task))
            }
        }
    }

    /// What the script keeps while it's debugged, made the first time it's asked for.
    #[cold]
    fn debugging(&mut self) -> &mut Debugging {
        self.debugging.get_or_insert_default()
    }

    /// While debugging, keeps what the host does to the script, to replay its past (D217).
    fn remember(&mut self, action: HostAction) {
        if self.debugger.as_ref().is_some_and(|debugger| !debugger.is_quiet()) {
            self.debugging().actions.push(action);
        }
    }

    /// trace: D217. Shows the past, before the host's last call or resume: a replay of the script, from its load,
    /// with everything the host did and every door's recorded answer, run quietly to `stop`. Reaching the present
    /// comes back to it. Nothing in the replay reaches the game.
    fn look_back(&mut self, task: TaskId, debugger: &crate::debug::Debugger, stop: crate::debug::PastStop) {
        let thread = self.thread_of(task);
        let quiet = crate::debug::Debugger::quiet(debugger, self.debug_id, stop);
        quiet.begin_run();
        let replay = self.load_again(&quiet);
        let Ok(mut replay) = replay else { return self.come_back(task, debugger) };
        for action in self.debugging.iter().flat_map(|debugging| &debugging.actions) {
            if quiet.stopped_at().is_some() {
                break;
            }
            let done = match action {
                HostAction::Call { procedure, arguments } => replay.call_values(procedure, arguments).map(|_| ()),
                HostAction::Resume { task, value } => replay.resume_with_value(*task, value).map(|_| ()),
                HostAction::Cancel { task } => replay.cancel(*task),
            };
            // A call that failed on purpose was part of the past too; anything else ends the replay.
            if matches!(done, Err(Error::Stopped(_) | Error::Refused(_))) {
                break;
            }
        }
        match quiet.stopped_at() {
            Some(at) if at < quiet.present_starts(0) => {
                self.debugging().past = Some(Box::new(replay));
                debugger.set_past(thread, Some(at));
                debugger.stopped_again(thread, "step", "the past, before the game's last call: look-only (D217)");
            }
            _ => self.come_back(task, debugger),
        }
    }

    /// The script loaded again from its text, for a debugger replaying the past: with its files as they were (D277), whatever
    /// has become of them since.
    #[cold]
    fn load_again(&self, quiet: &crate::debug::Debugger) -> Result<Script, Error> {
        let source = self.source.as_str();
        let Some(first) = self.compiled.files.first() else {
            return Script::load_for_debugger(&self.name, source, &self.doors, self.limits, quiet);
        };
        let mut doors = self.doors.clone();
        let (files, text) = (Arc::clone(&self.compiled), source.to_owned());
        doors
            .open_files(move |path| super::files::from_parts(&files.files, &text, path))
            .map_err(|message| Error::Refused(Messages { list: vec![message] }))?;
        Script::load_for_debugger(&self.name, first.text(source), &doors, self.limits, quiet)
    }

    /// trace: D217. Back from the past to where the thread is paused.
    #[cold]
    fn come_back(&mut self, task: TaskId, debugger: &crate::debug::Debugger) {
        let thread = self.thread_of(task);
        self.debugging().past = None;
        debugger.set_past(thread, None);
        debugger.stopped_again(thread, "step", "back in the present");
    }

    /// Answers a request about the past from the replay showing it (D217).
    #[cold]
    fn answer_from_past(&mut self, request: &crate::json::Json, thread: u32, debugger: &crate::debug::Debugger) {
        let Script { tasks, machine, compiled, source, doors, limits, debugging, .. } = self;
        let (source, files, doors, limits) = (source.as_str(), Arc::clone(compiled), &*doors, *limits);
        let reader = |written: &str, type_text: &str| {
            read_debug_value((source, &files.files), doors, limits, written, type_text)
        };
        let paused = match debugging.as_mut().and_then(|debugging| debugging.top_pause.as_mut()) {
            Some((task, site)) => Some((task, *site)),
            None => tasks.more.iter_mut().chain(tasks.first.iter_mut()).find_map(|slot| {
                let running = slot.running.as_mut()?;
                let site = running.debug.as_ref()?.site;
                Some((&mut running.task, site))
            }),
        };
        let Some((task, site)) = paused else { return debugger.answer(request, None) };
        let mut view = crate::vm::debug::DebugView {
            site,
            stack: &mut task.stack,
            base: task.base,
            frames: &task.frames,
            globals: &mut machine.globals,
            heap: &mut machine.heap,
            compiled,
        };
        debugger.answer(request, Some(crate::debug::PausedThread { thread, view: &mut view, reader: &reader }));
    }

    /// trace: D205. Goes back to an earlier statement: puts the script back as the host last called or resumed it,
    /// and runs that again, quietly, up to the statement, where it pauses. Further back, for a host that runs the
    /// script again from its start, the script stops, and [`crate::debug::Debugger::wants_another_run`] says so.
    fn rewind(&mut self, task: TaskId, debugger: &crate::debug::Debugger) -> Result<Called<Value>, Error> {
        let snapshot = self.debugging.as_ref().and_then(|debugging| debugging.snapshot.as_ref());
        let within = match (snapshot, debugger.rewinding_to(self.debug_id)) {
            (Some(snapshot), Some(to)) => to > snapshot.events,
            _ => false,
        };
        let running = self.take_task(task)?;
        let snapshot = self.debugging.as_ref().and_then(|debugging| debugging.snapshot.as_ref());
        let Some(snapshot) = snapshot.filter(|_| within) else {
            return Err(self.stop(Stop::Rewound, running.task.pc));
        };
        drop(running);
        self.machine = snapshot.machine.clone();
        let again = snapshot.running.clone();
        debugger.run_again_from(self.debug_id, snapshot.events, snapshot.replayed);
        self.drive(again, Some(task), self.limits.steps)
    }

    /// Answers every request the editor has sent, each about the paused task it names.
    fn answer_editor(&mut self, debugger: &crate::debug::Debugger) {
        let mut theirs = Vec::new();
        for request in debugger.requests() {
            let thread = debugger.thread_of(&request);
            // trace: D202. A request about another script's paused task waits for that script to be polled.
            if let Some(about) = thread
                && crate::debug::script_of(about) != self.debug_id
                && debugger.is_paused(about)
            {
                theirs.push(request);
                continue;
            }
            if let Some(thread) = thread.filter(|thread| debugger.in_past(*thread))
                && let Some(past) = self.debugging.as_mut().and_then(|debugging| debugging.past.as_mut())
            {
                past.answer_from_past(&request, thread, debugger);
                continue;
            }
            let first = crate::debug::top_thread(self.debug_id).saturating_add(1);
            let task = thread.and_then(|thread| thread.checked_sub(first)).map(|index| index as usize);
            let Script { tasks, machine, compiled, source, doors, limits, .. } = self;
            let (source, files, doors, limits) = (source.as_str(), Arc::clone(compiled), &*doors, *limits);
            let reader = |written: &str, type_text: &str| {
                read_debug_value((source, &files.files), doors, limits, written, type_text)
            };
            let running = task.and_then(|index| tasks.get_mut(index)).and_then(|slot| slot.running.as_mut());
            match (running, thread) {
                (Some(running), Some(thread)) if running.debug.is_some() => {
                    let site = running.debug.as_ref().map_or(0, |pause| pause.site);
                    let task = &mut running.task;
                    let mut view = crate::vm::debug::DebugView {
                        site,
                        stack: &mut task.stack,
                        base: task.base,
                        frames: &task.frames,
                        globals: &mut machine.globals,
                        heap: &mut machine.heap,
                        compiled,
                    };
                    debugger.answer(
                        &request,
                        Some(crate::debug::PausedThread { thread, view: &mut view, reader: &reader }),
                    );
                }
                _ => debugger.answer(&request, None),
            }
        }
        debugger.put_back(theirs);
    }

    fn check_result<R: FromLohk>(&self, procedure: usize) -> Result<(), Error> {
        let Some(found) = self.compiled.procedures.get(procedure) else { return Ok(()) };
        if fits(&R::host_type(), &found.result) {
            return Ok(());
        }
        Err(refusal(
            &self.name,
            format!("`{}` gives {}, which isn't the type the host's call expects", found.name, describe(&found.result)),
        ))
    }

    fn typed<R: FromLohk>(&mut self, called: Called<Value>) -> Result<Called<R>, Error> {
        match called {
            Called::Paused(task) => Ok(Called::Paused(task)),
            Called::Finished(value) => match R::from_lohk(value) {
                Some(result) => Ok(Called::Finished(result)),
                None => {
                    Err(self.stop(Stop::Internal("a result that isn't the type its procedure gives".to_owned()), 0))
                }
            },
        }
    }

    /// Calls one of the script's procedures by name (D4, D48): `script.call::<()>("on_hit", (10,))`.
    ///
    /// The call is checked by name and types before anything runs, the result's type included (D5, D6). Arguments
    /// are a tuple; one with a label is written [`crate::labelled`]`("by", 5)`, and one with a default can be left
    /// out (D42).
    ///
    /// # Errors
    ///
    /// [`Error::Refused`] when the call doesn't fit the procedure, [`Error::Failed`] when the procedure fails on
    /// purpose, and [`Error::Stopped`] when the script stops.
    pub fn call<R: FromLohk>(&mut self, procedure: &str, arguments: impl Arguments) -> Result<Called<R>, Error> {
        self.check_running()?;
        let (index, found) = self.procedure(procedure)?;
        // trace: D226. A generic procedure's result type comes with the instance its arguments pick, checked as the
        // result comes back.
        if !found.generic {
            self.check_result::<R>(index)?;
        }
        let called = arguments.with_arguments(|arguments| self.call_values(procedure, arguments))?;
        self.typed(called)
    }

    /// Resumes a paused task with the value its door gives (D49): `script.resume::<()>(task, ())` for a door that
    /// gives nothing.
    ///
    /// # Errors
    ///
    /// As [`Script::resume_with_value`].
    pub fn resume<R: FromLohk>(&mut self, task: TaskId, value: impl IntoLohk) -> Result<Called<R>, Error> {
        self.check_running()?;
        let procedure = self
            .tasks
            .get(task.index as usize)
            .filter(|slot| slot.generation == task.generation)
            .and_then(|slot| slot.running.as_ref())
            .map(|running| running.procedure);
        if let Some(procedure) = procedure {
            self.check_result::<R>(procedure)?;
        }
        let called = self.resume_with_value(task, &value.into_lohk())?;
        self.typed(called)
    }

    /// Whether a procedure can pause, as worked out from its body (D52). Nothing when there's no such procedure.
    #[must_use]
    pub fn can_pause(&self, procedure: &str) -> Option<bool> {
        find_procedure(&self.compiled, procedure).map(|(_, found)| found.can_pause)
    }

    /// The names of the script's procedures, the ones a host can call (D4).
    #[must_use]
    pub fn procedures(&self) -> Vec<&str> {
        match &self.compiled.callable {
            Some(callable) => callable.iter().map(|(name, _)| name.as_str()).collect(),
            None => self.compiled.procedures.iter().map(|procedure| procedure.name.as_str()).collect(),
        }
    }

    /// How many bytes of its memory cap the script holds now, in Lohk's own sizes (D14, D50).
    #[must_use]
    pub fn memory_in_use(&self) -> usize {
        self.machine.heap.in_use()
    }

    /// Lets go of every whole number past 64 bits that nothing holds any more, which a script does by itself from time
    /// to time (D243). It's for tests and the fuzzer, which measure what a call leaves behind.
    #[doc(hidden)]
    pub fn let_go_of_unused(&mut self) {
        self.let_go_now(None);
    }

    /// Checks the script's own bookkeeping: that every heap value's count of holders is exactly who holds it
    /// (D15). It's for tests and the fuzzer; a difference is a bug in Lohk, never in a script.
    ///
    /// # Errors
    ///
    /// Says which value's count is off.
    pub fn audit(&self) -> Result<(), String> {
        if self.stopped.is_some() {
            return Ok(());
        }
        let mut roots: Vec<u64> = self.machine.texts.clone();
        roots.extend(&self.machine.numbers);
        for (slot, reference) in self.machine.globals.iter().zip(&self.compiled.global_references) {
            if *reference {
                roots.push(*slot);
            }
        }
        for task in self.tasks.iter().filter_map(|slot| slot.running.as_ref()) {
            roots.extend(task.task.held_slots(&self.compiled));
        }
        self.machine.heap.audit(&roots, &self.compiled.layouts)
    }

    /// The most bytes of its memory cap the script has held at once, in Lohk's own sizes (D14, D50).
    #[must_use]
    pub fn most_memory_used(&self) -> usize {
        self.machine.heap.most()
    }

    /// How many bytes the script's compiled instructions and constants take, for measuring (D58).
    #[doc(hidden)]
    #[must_use]
    pub fn compiled_bytes(&self) -> usize {
        (self.compiled.code.len() + self.compiled.constants.len()) * 8
    }

    /// Why the script stopped, when it has (D14).
    #[must_use]
    pub fn stopped(&self) -> Option<&Message> {
        self.stopped.as_ref()
    }

    /// The file name the script was loaded under.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}
