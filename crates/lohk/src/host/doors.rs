//! Doors: the procedures a host gives a script, the only way a script reaches outside itself (D11).
//!
//! A door is an ordinary Rust closure, and Lohk reads its types from the closure's own signature (D48):
//!
//! ```
//! # fn main() -> Result<(), lohk::Message> {
//! let mut doors = lohk::Doors::new();
//! doors.add("show_msg", |text: String| println!("{text}"))?;
//! doors.add("rand", |low: i64, _high: i64| low)?.labels(["from", "to"])?;
//! # Ok(())
//! # }
//! ```

use std::marker::PhantomData;
use std::sync::{Arc, Mutex, OnceLock};

use super::convert::{Failures, FromLohk, IntoLohk, LohkType};
use super::files::{FileDoor, FileProblem};
use super::value::Value;
use crate::compile::bytecode::Compiled;
use crate::message::{Message, MessageKind, Place};
use crate::signature::{DoorParameter, DoorSignature, HostType, HostUnitGroup};
use crate::syntax::lexer::{Keyword, check_name_spelling};
use crate::vm::machine::{DoorAnswer, DoorCaller};

/// What a pausing door gives back: the script pauses there, and the host resumes it later with an `R`
/// (D49, D52). A door whose closure returns `Pause<R>` is a door that can pause.
#[derive(Clone, Copy, Debug)]
pub struct Pause<R> {
    result: PhantomData<fn() -> R>,
}

impl<R> Pause<R> {
    #[must_use]
    pub fn new() -> Self {
        Pause { result: PhantomData }
    }
}

impl<R> Default for Pause<R> {
    fn default() -> Self {
        Pause::new()
    }
}

/// What a door's closure may return: a value, a `Result` whose error is its failures (D44), or a [`Pause`].
pub trait DoorResult {
    /// The type the script sees the door give.
    fn result_type() -> HostType;
    /// The failures the door can give.
    fn failure_names() -> Vec<String>;
    /// Whether the door pauses the script.
    fn pauses() -> bool;
    fn into_answer(self) -> DoorAnswer;
}

impl<T: IntoLohk> DoorResult for T {
    fn result_type() -> HostType {
        T::host_type()
    }

    fn failure_names() -> Vec<String> {
        Vec::new()
    }

    fn pauses() -> bool {
        false
    }

    fn into_answer(self) -> DoorAnswer {
        match self.plain_bits() {
            Some(bits) => DoorAnswer::Plain(bits),
            None => DoorAnswer::Value(self.into_lohk()),
        }
    }
}

impl<T: IntoLohk, E: Failures> DoorResult for Result<T, E> {
    fn result_type() -> HostType {
        T::host_type()
    }

    fn failure_names() -> Vec<String> {
        E::names()
    }

    fn pauses() -> bool {
        false
    }

    fn into_answer(self) -> DoorAnswer {
        match self {
            Ok(value) => match value.plain_bits() {
                Some(bits) => DoorAnswer::Plain(bits),
                None => DoorAnswer::Value(value.into_lohk()),
            },
            Err(failure) => DoorAnswer::Failure(failure.name()),
        }
    }
}

impl<R: LohkType> DoorResult for Pause<R> {
    fn result_type() -> HostType {
        R::host_type()
    }

    fn failure_names() -> Vec<String> {
        Vec::new()
    }

    fn pauses() -> bool {
        true
    }

    fn into_answer(self) -> DoorAnswer {
        DoorAnswer::Pause
    }
}

/// A door as the VM calls it: every argument's bare bits, and, for the arguments that are more than their bits,
/// their values in the same places.
type DoorFunction = Arc<dyn Fn(&[u64], &mut Vec<Value>) -> DoorAnswer + Send + Sync>;

/// A Rust closure that can be a door. `Marker` only tells closures of different shapes apart.
pub trait IntoDoor<Marker> {
    /// The types of the closure's parameters, as the script sees them.
    fn parameter_types() -> Vec<HostType>;
    fn result_type() -> HostType;
    fn failure_names() -> Vec<String>;
    fn pauses() -> bool;
    fn into_function(self) -> DoorFunction;
}

macro_rules! door_closures {
    ($($argument:ident),*) => {
        impl<Function, Output, $($argument),*> IntoDoor<(Output, $($argument,)*)> for Function
        where
            Function: Fn($($argument),*) -> Output + Send + Sync + 'static,
            Output: DoorResult,
            $($argument: FromLohk,)*
        {
            fn parameter_types() -> Vec<HostType> {
                vec![$($argument::host_type()),*]
            }

            fn result_type() -> HostType {
                Output::result_type()
            }

            fn failure_names() -> Vec<String> {
                Output::failure_names()
            }

            fn pauses() -> bool {
                Output::pauses()
            }

            fn into_function(self) -> DoorFunction {
                #[allow(unused_variables)] // a door with no parameters reads nothing
                Arc::new(move |bits: &[u64], values: &mut Vec<Value>| {
                    #[allow(unused_mut, unused_variables)] // a door with no parameters reads nothing
                    let mut place = 0usize;
                    $(
                        // A plain number or `Bool` is read straight from its bits; anything else from its value.
                        #[allow(non_snake_case)] // each argument takes its type's name, as the macro writes it
                        let Some($argument) = bits
                            .get(place)
                            .copied()
                            .and_then($argument::from_bits)
                            .or_else(|| values.get_mut(place).map(std::mem::take).and_then($argument::from_lohk))
                        else {
                            return DoorAnswer::Mistake("a door was handed a value that isn't its parameter's type".to_owned());
                        };
                        #[allow(unused_assignments)] // the last place is never read
                        {
                            place += 1;
                        }
                    )*
                    self($($argument),*).into_answer()
                })
            }
        }
    };
}

door_closures!();
door_closures!(A);
door_closures!(A, B);
door_closures!(A, B, C);
door_closures!(A, B, C, D);
door_closures!(A, B, C, D, E);
door_closures!(A, B, C, D, E, F);
door_closures!(A, B, C, D, E, F, G);
door_closures!(A, B, C, D, E, F, G, H);

#[derive(Clone)]
struct Door {
    signature: DoorSignature,
    function: DoorFunction,
    /// The host's note on the door, written as its `///` line in a description (D195). Kept apart from the
    /// signature, so it never changes what a compiled script was compiled against.
    note: Option<String>,
    /// The names its values are given in a description's first line, where the host gives them (D190).
    names: Vec<String>,
}

/// A script's text: shared with the other scripts loaded from it, or, for one loaded from a `.lohkc` file, left in
/// the file's block, already checked as UTF-8, until a message wants it (D173).
#[derive(Clone)]
pub(crate) enum ScriptText {
    Shared(Arc<str>),
    InFile(Arc<[u8]>, std::ops::Range<usize>),
}

impl ScriptText {
    #[must_use]
    pub(crate) fn as_str(&self) -> &str {
        match self {
            ScriptText::Shared(text) => text,
            ScriptText::InFile(bytes, range) => {
                bytes.get(range.clone()).and_then(|bytes| std::str::from_utf8(bytes).ok()).unwrap_or("")
            }
        }
    }
}

/// A script's source and what it compiled to, kept so that loading the same source again skips the work.
#[derive(Clone)]
pub(crate) struct Loaded {
    pub(crate) source: ScriptText,
    pub(crate) compiled: Arc<Compiled>,
    /// The name it was last loaded under, shared with a script loaded under the same one.
    pub(crate) name: Arc<str>,
}

impl Loaded {
    /// trace: D276. Whether a script in several files is this one, going by the file its host loads: the others are read again
    /// to tell.
    #[cold]
    fn is_of(&self, name: &str, source: &str) -> bool {
        let first = self.compiled.files.first();
        first.is_some_and(|first| first.name == name && first.text(self.source.as_str()) == source)
    }
}

/// How many compiled scripts a set of doors keeps for loading again.
const KEPT_SCRIPTS: usize = 64;

/// How many scripts loaded from `.lohkc` files a set of doors keeps for loading again: a game loading one file for
/// many entities loads it again soon (D176).
const KEPT_FILES: usize = 8;

#[derive(Default)]
struct Inner {
    doors: Vec<Door>,
    /// The records and `one_of`s the host opens for its scripts beyond its doors' own (D85).
    types: Vec<HostType>,
    /// The unit groups the host declares for its scripts (D111, D123).
    unit_groups: Vec<HostUnitGroup>,
    /// Notes on the host's records and `one_of`s, by name, for its description (D195).
    type_notes: Vec<(String, String)>,
    /// What gives the files a script uses, when the host opens it (D276).
    files: Option<Arc<FileDoor>>,
    /// The scripts compiled against these doors, most recently used last.
    kept: Mutex<std::collections::VecDeque<Loaded>>,
    /// The scripts loaded from `.lohkc` files with these doors, most recently used last (D176).
    kept_files: Mutex<std::collections::VecDeque<(u64, Loaded)>>,
    /// What every load reads of the doors, worked out once until they change.
    signatures: OnceLock<Arc<[DoorSignature]>>,
    all_types: OnceLock<Arc<[HostType]>>,
    /// The key a compiled script's file is built for, worked out once until the doors change (D153).
    pub(crate) file_key: OnceLock<u64>,
    /// The public key every `.lohkc` file loaded with these doors must be signed with, when the host requires one
    /// (D169).
    pub(crate) required_key: Option<Arc<super::signing::RequiredKey>>,
}

/// The doors a host opens for a script (D11). A host chooses each script's doors when it loads it (D48).
///
/// Copying a `Doors` is cheap, and the copies share their doors. Loading the same source again with the same doors
/// reuses what it compiled to; each loaded script still has its own names and memory (D49).
#[derive(Clone, Default)]
pub struct Doors {
    inner: Arc<Inner>,
}

impl std::fmt::Debug for Doors {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_list().entries(self.inner.doors.iter().map(|door| &door.signature.name)).finish()
    }
}

fn door_refusal(name: &str, what: impl Into<String>, why: &str) -> Message {
    let mut message = Message::new(MessageKind::Refused, Place::default(), what).with_why(why);
    message.file = format!("the host's door `{name}`");
    message
}

/// A record's or a `one_of`'s name.
fn type_name(host_type: &HostType) -> Option<&str> {
    match host_type {
        HostType::Record { name, .. } | HostType::OneOf { name, .. } => Some(name),
        _ => None,
    }
}

/// Checks a host type's names: its own is a type's, capitalised with no `_`, and its fields' and cases' are names
/// (D24, D85, D93).
fn check_type_spelling(host_type: &HostType) -> Result<(), Message> {
    let Some(name) = type_name(host_type) else { return Ok(()) };
    if !name.starts_with(|first: char| first.is_ascii_uppercase())
        || !name.chars().all(|character| character.is_ascii_alphanumeric())
    {
        return Err(door_refusal(
            name,
            format!("`{name}` isn't spelt as a type: a capital first, then letters and digits"),
            "a type's name joins its words with capitals, as `HighScore`, so a capital always means a type.",
        ));
    }
    let words: Vec<&str> = match host_type {
        HostType::Record { fields, .. } => fields.iter().map(|(field, _)| field.as_str()).collect(),
        HostType::OneOf { cases, .. } => cases
            .iter()
            .flat_map(|(case, fields)| {
                std::iter::once(case.as_str()).chain(fields.iter().map(|(field, _)| field.as_str()))
            })
            .collect(),
        _ => Vec::new(),
    };
    for word in words {
        check_spelling(name, word)?;
    }
    Ok(())
}

/// Checks a door's or a label's spelling: Lohk's own, checked when the host opens the door (D24).
fn check_spelling(door: &str, word: &str) -> Result<(), Message> {
    let why = "a door's name follows Lohk's spelling, so a script reads the same in every host.";
    if Keyword::is_keyword(word) {
        return Err(door_refusal(
            door,
            format!("`{word}` is one of Lohk's keywords, so it can't name a door or a label"),
            why,
        ));
    }
    check_name_spelling(word, Place::default())
        .map_err(|message| door_refusal(door, message.what.clone().unwrap_or_default(), why))
}

impl Doors {
    #[must_use]
    pub fn new() -> Self {
        Doors::default()
    }

    /// Opens a door: `name` is what scripts call it, with narrowings after dots, as `show_msg.same_line` (D13).
    /// Its types are read from the closure (D48).
    ///
    /// # Errors
    ///
    /// Refuses a name that doesn't follow Lohk's spelling (D24), one of Lohk's own words, or a name opened twice.
    pub fn add<Marker>(&mut self, name: &str, door: impl IntoDoor<Marker>) -> Result<DoorOptions<'_>, Message> {
        fn parts<Marker, Closure: IntoDoor<Marker>>(_: &Closure) -> (Vec<HostType>, HostType, Vec<String>, bool) {
            (Closure::parameter_types(), Closure::result_type(), Closure::failure_names(), Closure::pauses())
        }
        for word in name.split('.') {
            check_spelling(name, word)?;
        }
        let first = name.split('.').next().unwrap_or(name);
        if ["fmt", "range", "sqrt"].contains(&first) {
            return Err(door_refusal(
                name,
                format!("`{first}` is one of Lohk's own words, so it can't name a door"),
                "each word has one meaning.",
            ));
        }
        // Doors shared with loaded scripts are left as they are; this set gets a list of its own to add to.
        let inner = self.inner_mut()?;
        if inner.doors.iter().any(|door| door.signature.name == name) {
            return Err(door_refusal(name, format!("the door `{name}` is opened twice"), "each door is opened once."));
        }
        let (parameters, result, failures, can_pause) = parts(&door);
        for failure in &failures {
            check_spelling(name, failure)?;
        }
        let signature = DoorSignature {
            name: name.to_owned(),
            parameters: parameters.into_iter().map(|host_type| DoorParameter { label: None, host_type }).collect(),
            result,
            failures,
            can_pause,
        };
        inner.doors.push(Door { signature, function: door.into_function(), note: None, names: Vec::new() });
        match inner.doors.last_mut() {
            Some(door) => Ok(DoorOptions { door }),
            None => Err(Message::internal("a door went missing as it was opened")),
        }
    }

    /// trace: D136, D152. Opens a door whose shape the host gives while it runs, as the C API's doors are: what it
    /// takes and gives as [`HostType`]s, its failures, and whether it pauses. `function` is called with every
    /// argument's bare bits, a plain number or `Bool` being only that, and, for each argument that's more than its
    /// bits, its value in the same place, to take; it answers as the VM takes an answer.
    ///
    /// # Errors
    ///
    /// As [`Doors::add`].
    pub fn add_raw(
        &mut self,
        name: &str,
        shape: (Vec<HostType>, HostType, Vec<String>, bool),
        function: impl Fn(&[u64], &mut Vec<Value>) -> DoorAnswer + Send + Sync + 'static,
    ) -> Result<DoorOptions<'_>, Message> {
        for word in name.split('.') {
            check_spelling(name, word)?;
        }
        let first = name.split('.').next().unwrap_or(name);
        if ["fmt", "range", "sqrt"].contains(&first) {
            return Err(door_refusal(
                name,
                format!("`{first}` is one of Lohk's own words, so it can't name a door"),
                "each word has one meaning.",
            ));
        }
        let (parameters, result, failures, can_pause) = shape;
        for failure in &failures {
            check_spelling(name, failure)?;
        }
        let inner = self.inner_mut()?;
        if inner.doors.iter().any(|door| door.signature.name == name) {
            return Err(door_refusal(name, format!("the door `{name}` is opened twice"), "each door is opened once."));
        }
        let signature = DoorSignature {
            name: name.to_owned(),
            parameters: parameters.into_iter().map(|host_type| DoorParameter { label: None, host_type }).collect(),
            result,
            failures,
            can_pause,
        };
        inner.doors.push(Door { signature, function: Arc::new(function), note: None, names: Vec::new() });
        match inner.doors.last_mut() {
            Some(door) => Ok(DoorOptions { door }),
            None => Err(Message::internal("a door went missing as it was opened")),
        }
    }

    /// trace: D169. Requires every `.lohkc` file loaded with these doors to be signed with the secret key matching
    /// `public_key`, an ML-DSA-44 public key as `lohk keygen` makes one. A file that isn't, or that was changed after
    /// it was signed, is refused. Each file is checked once, however many scripts are loaded from it.
    ///
    /// # Errors
    ///
    /// When the bytes aren't an ML-DSA-44 public key.
    pub fn require_signature(&mut self, public_key: &[u8]) -> Result<(), Message> {
        let key = super::signing::RequiredKey::new(public_key)?;
        self.inner_mut()?.required_key = Some(Arc::new(key));
        Ok(())
    }

    /// The key files must be signed with, when the host requires one (D169).
    pub(crate) fn required_key(&self) -> Option<&super::signing::RequiredKey> {
        self.inner.required_key.as_deref()
    }

    /// The options of a door already opened, to give it labels or units later (D136).
    pub fn options_of(&mut self, name: &str) -> Option<DoorOptions<'_>> {
        let inner = self.inner_mut().ok()?;
        inner.doors.iter_mut().find(|door| door.signature.name == name).map(|door| DoorOptions { door })
    }

    /// What a script sees of each door.
    #[must_use]
    pub fn signatures(&self) -> Vec<DoorSignature> {
        self.inner.doors.iter().map(|door| door.signature.clone()).collect()
    }

    /// trace: D153, D154. What a compiled script was compiled against: every door, type and unit group the host
    /// opens, worked out once until the doors change. A file built for other doors is refused.
    pub(crate) fn file_key(&self) -> u64 {
        *self.inner.file_key.get_or_init(|| {
            let described = format!("{:?}{:?}{:?}", self.shared_signatures(), self.shared_types(), self.unit_groups());
            crate::compile::file::hash(described.as_bytes())
        })
    }

    /// What a script sees of each door, shared, worked out once until the doors change.
    pub(crate) fn shared_signatures(&self) -> Arc<[DoorSignature]> {
        Arc::clone(self.inner.signatures.get_or_init(|| self.signatures().into()))
    }

    /// The records and `one_of`s the host opens, shared, worked out once until the doors change.
    pub(crate) fn shared_types(&self) -> Arc<[HostType]> {
        Arc::clone(self.inner.all_types.get_or_init(|| self.types().into()))
    }

    /// Opens one of the host's records or `one_of`s for its scripts, made with `#[derive(Lohk)]` (D48). A script
    /// uses it by name with nothing declared, as it uses a door (D85). A type a door takes or gives is opened with
    /// the door, so this is for the ones only the host's calls into the script use.
    ///
    /// # Errors
    ///
    /// Refuses a type that isn't a record or a `one_of`, or whose names don't follow Lohk's spelling (D24, D85).
    pub fn add_type<T: crate::host::LohkType>(&mut self) -> Result<(), Message> {
        let host_type = T::host_type();
        let name = match &host_type {
            HostType::Record { name, .. } | HostType::OneOf { name, .. } => name.clone(),
            _ => {
                return Err(door_refusal(
                    "?",
                    "only a record or a `one_of` is opened as a type",
                    "a host opens its own records and `one_of`s for a script; Lohk's own types are there already.",
                ));
            }
        };
        check_type_spelling(&host_type)?;
        let inner = self.inner_mut()?;
        if let Some(note) = T::note() {
            inner.type_notes.retain(|(known, _)| *known != name);
            inner.type_notes.push((name.clone(), note.to_owned()));
        }
        if !inner.types.iter().any(|known| matches!(known, HostType::Record { name: known, .. } | HostType::OneOf { name: known, .. } if *known == name)) {
            inner.types.push(host_type);
        }
        Ok(())
    }

    /// Gives one of the host's records or `one_of`s a note, written above it in a description and shown on hover
    /// (D195), for a type opened with a door rather than with [`Doors::add_type`], which takes its `///` comments.
    ///
    /// # Errors
    ///
    /// Only if the doors are being used by a script while they're changed.
    pub fn note_type(&mut self, name: &str, note: &str) -> Result<(), Message> {
        let inner = self.inner_mut()?;
        inner.type_notes.retain(|(known, _)| known != name);
        inner.type_notes.push((name.to_owned(), note.to_owned()));
        Ok(())
    }

    /// Declares a unit group for the host's scripts, as a script's `group.unit` does (D111, D123): each unit is
    /// `base`, for exactly one, or so many of a unit listed before it, as `("dollars", "100 cents")`, with `~` before
    /// an inexact amount; or nothing, as `("kilograms", "")` after `grams`, when its name is one of Lohk's prefixes in
    /// front of an earlier unit (D274).
    ///
    /// ```
    /// # fn main() -> Result<(), lohk::Message> {
    /// let mut doors = lohk::Doors::new();
    /// doors.add_unit_group("money", &[("cents", "base"), ("dollars", "100 cents")])?;
    /// doors.add("pay", |_cents: i64| ())?.units([Some("cents")])?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Refuses names that don't follow Lohk's spelling, a group declared twice or named as one of Lohk's own, and
    /// sizes that aren't `base` or an amount and an earlier unit.
    pub fn add_unit_group(&mut self, name: &str, units: &[(&str, &str)]) -> Result<(), Message> {
        check_spelling(name, name)?;
        let why = "a unit is `base`, for exactly one, or so many of a unit listed before it, as `100 cents`.";
        if ["time", "angle", "distance"].contains(&name)
            || self.inner.unit_groups.iter().any(|group| group.name == name)
        {
            return Err(door_refusal(
                name,
                format!("the unit group `{name}` is declared twice, or is one of Lohk's own"),
                "each unit group is declared once; `time`, `angle` and `distance` are Lohk's own.",
            ));
        }
        let mut members: Vec<(String, String)> = Vec::new();
        for (unit, size) in units {
            check_spelling(name, unit)?;
            if members.iter().any(|(known, _)| known == unit) {
                return Err(door_refusal(name, format!("the unit `{unit}` is listed twice in `{name}`"), why));
            }
            if size.is_empty() {
                // trace: D274. Its name says it: a prefix and an earlier unit.
                let earlier: Vec<&str> = members.iter().map(|(known, _)| known.as_str()).collect();
                if crate::check::units::prefixed(unit, &earlier, &[]).is_none() {
                    return Err(door_refusal(
                        name,
                        format!(
                            "nothing says how many `{unit}` is, and its name isn't a prefix in front of a unit before it"
                        ),
                        why,
                    ));
                }
            } else if *size != "base" {
                let fits = size.rsplit_once(' ').is_some_and(|(amount, earlier)| {
                    crate::check::types::Size::written(amount).is_some()
                        && members.iter().any(|(known, _)| known == earlier)
                });
                if !fits {
                    return Err(door_refusal(
                        name,
                        format!("`{unit}`'s size, `{size}`, isn't an integer above 0"),
                        why,
                    ));
                }
            }
            members.push(((*unit).to_owned(), (*size).to_owned()));
        }
        if members.iter().filter(|(_, size)| size == "base").count() != 1 {
            return Err(door_refusal(name, format!("`{name}` needs exactly one unit marked `base`"), why));
        }
        let inner = self.inner_mut()?;
        inner.unit_groups.push(HostUnitGroup { name: name.to_owned(), members });
        Ok(())
    }

    /// trace: D11, D276, D281. Opens the door for the files on a script's `uses` line: given the folders a file is in and its
    /// own name, counted from the top folder, as `["mobs", "goblin"]`, `files` gives its text. Lohk never opens a file
    /// itself, so with no such door, a script that uses another is refused. It's asked every time a script that uses files
    /// is loaded, once for each file.
    ///
    /// ```
    /// use lohk::{Doors, FileProblem, Limits, Script};
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut doors = Doors::new();
    /// doors.open_files(|path| match path {
    ///     ["scores"] => Ok("best = 40\n".to_owned()),
    ///     _ => Err(FileProblem::Missing),
    /// })?;
    /// let source = "uses {scores{best}}\n\nproc beats(score : Int) -> Bool\n    return score > best\nend\n";
    /// let mut script = Script::load("main.lohk", source, &doors, Limits { steps: 1000, memory: 1 << 16 })?;
    /// assert_eq!(script.call::<bool>("beats", (41,))?, lohk::Called::Finished(true));
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Only when Lohk itself goes wrong.
    pub fn open_files<F>(&mut self, files: F) -> Result<(), Message>
    where
        F: Fn(&[&str]) -> Result<String, FileProblem> + Send + Sync + 'static,
    {
        self.inner_mut()?.files = Some(Arc::new(files));
        Ok(())
    }

    /// trace: D276, D281. Opens the door for files with a ready-made one that reads them from a folder on disk, the top one:
    /// `mobs{goblin{…}}` is `mobs/goblin.lohk` in it. Nothing outside the folder can be named.
    ///
    /// # Errors
    ///
    /// As [`Doors::open_files`].
    pub fn open_folder(&mut self, folder: impl Into<std::path::PathBuf>) -> Result<(), Message> {
        let folder = folder.into();
        self.open_files(move |path| super::files::from_folder(&folder, path))
    }

    /// What gives the files a script uses.
    pub(crate) fn files(&self) -> Option<&Arc<FileDoor>> {
        self.inner.files.as_ref()
    }

    /// The unit groups the host declares (D111, D123).
    #[must_use]
    pub fn unit_groups(&self) -> &[HostUnitGroup] {
        &self.inner.unit_groups
    }

    /// Each door with its note and its values' names, for a description (D190, D195).
    pub(crate) fn described_doors(&self) -> impl Iterator<Item = (&DoorSignature, Option<&str>, &[String])> {
        self.inner.doors.iter().map(|door| (&door.signature, door.note.as_deref(), door.names.as_slice()))
    }

    /// The notes on the host's types, by name (D195).
    pub(crate) fn type_notes(&self) -> &[(String, String)] {
        &self.inner.type_notes
    }

    /// The doors' own list, to change: copied first when a loaded script shares it, and with what was compiled
    /// against it forgotten.
    fn inner_mut(&mut self) -> Result<&mut Inner, Message> {
        if Arc::get_mut(&mut self.inner).is_none() {
            self.inner = Arc::new(Inner {
                doors: self.inner.doors.clone(),
                types: self.inner.types.clone(),
                unit_groups: self.inner.unit_groups.clone(),
                type_notes: self.inner.type_notes.clone(),
                files: self.inner.files.clone(),
                kept: Mutex::default(),
                kept_files: Mutex::default(),
                signatures: OnceLock::new(),
                all_types: OnceLock::new(),
                file_key: OnceLock::new(),
                required_key: self.inner.required_key.clone(),
            });
        }
        let Some(inner) = Arc::get_mut(&mut self.inner) else {
            return Err(Message::internal("a set of doors couldn't be changed"));
        };
        // What was compiled against the doors as they were may not fit them any more, and what was worked out
        // from them is worked out again.
        if let Ok(kept) = inner.kept.get_mut() {
            kept.clear();
        }
        if let Ok(kept) = inner.kept_files.get_mut() {
            kept.clear();
        }
        inner.signatures = OnceLock::new();
        inner.all_types = OnceLock::new();
        inner.file_key = OnceLock::new();
        Ok(inner)
    }

    /// The records and `one_of`s the host opens, its doors' included, each once, inner ones too (D85).
    #[must_use]
    pub fn types(&self) -> Vec<HostType> {
        let mut found: Vec<HostType> = Vec::new();
        let mut waiting: Vec<HostType> = self.inner.types.clone();
        for door in &self.inner.doors {
            waiting.extend(door.signature.parameters.iter().map(|parameter| parameter.host_type.clone()));
            waiting.push(door.signature.result.clone());
        }
        while let Some(host_type) = waiting.pop() {
            match &host_type {
                HostType::List(inner) | HostType::Maybe(inner) | HostType::Measured { base: inner, .. } => {
                    waiting.push((**inner).clone());
                }
                HostType::Dict(key, value) => {
                    waiting.push((**key).clone());
                    waiting.push((**value).clone());
                }
                HostType::Record { name, fields }
                    if !found.iter().any(|known| type_name(known) == Some(name.as_str())) =>
                {
                    waiting.extend(fields.iter().map(|(_, field)| field.clone()));
                    found.push(host_type);
                }
                HostType::OneOf { name, cases }
                    if !found.iter().any(|known| type_name(known) == Some(name.as_str())) =>
                {
                    waiting.extend(cases.iter().flat_map(|(_, fields)| fields.iter().map(|(_, field)| field.clone())));
                    found.push(host_type);
                }
                _ => {}
            }
        }
        found.reverse();
        found
    }

    /// What a source compiled to the last time it was loaded with these doors, when that's still kept.
    pub(crate) fn kept(&self, name: &str, source: &str) -> Option<Loaded> {
        let loaded = {
            let mut kept = self.inner.kept.lock().ok()?;
            // Looked for from the most recently used, which is the likeliest to be loaded again.
            let position = kept.iter().rposition(|loaded| {
                if loaded.compiled.files.is_empty() {
                    loaded.source.as_str() == source
                } else {
                    loaded.is_of(name, source)
                }
            })?;
            // Moved to the end, as the most recently used, unless it's there already.
            if position + 1 != kept.len()
                && let Some(loaded) = kept.remove(position)
            {
                kept.push_back(loaded);
            }
            kept.back().cloned()?
        };
        // The host's own door is asked with nothing locked, since it may load a script itself.
        (loaded.compiled.files.is_empty() || self.files_are_the_same(&loaded)).then_some(loaded)
    }

    /// Whether every file a kept script uses still gives the same text.
    #[cold]
    #[inline(never)]
    fn files_are_the_same(&self, loaded: &Loaded) -> bool {
        loaded.compiled.files.iter().skip(1).all(|part| {
            let path: Vec<&str> = part.path.iter().map(String::as_str).collect();
            let now = self.inner.files.as_ref().and_then(|files| files(&path).ok());
            now.as_deref() == Some(part.text(loaded.source.as_str()))
        })
    }

    /// trace: D176. What a script's block in a `.lohkc` file was read to, when exactly the same block, byte for byte,
    /// was loaded with these doors before and is still kept.
    pub(crate) fn kept_file(&self, checksum: u64, block: &[u8]) -> Option<Loaded> {
        let mut kept = self.inner.kept_files.lock().ok()?;
        let position = kept.iter().rposition(|(known, loaded)| {
            *known == checksum
                && match &loaded.source {
                    ScriptText::InFile(bytes, _) => **bytes == *block,
                    ScriptText::Shared(_) => false,
                }
        })?;
        if position + 1 != kept.len()
            && let Some(entry) = kept.remove(position)
        {
            kept.push_back(entry);
        }
        kept.back().map(|(_, loaded)| loaded.clone())
    }

    /// Keeps what a script's block was read to, for the next time the same one is loaded with these doors.
    pub(crate) fn keep_file(&self, checksum: u64, loaded: Loaded) {
        if let Ok(mut kept) = self.inner.kept_files.lock() {
            if kept.len() >= KEPT_FILES {
                kept.pop_front();
            }
            kept.push_back((checksum, loaded));
        }
    }

    /// Keeps what a source compiled to, for the next time it's loaded with these doors.
    pub(crate) fn keep(&self, loaded: Loaded) {
        if let Ok(mut kept) = self.inner.kept.lock() {
            if kept.len() >= KEPT_SCRIPTS {
                kept.pop_front();
            }
            kept.push_back(loaded);
        }
    }
}

impl DoorCaller for Doors {
    fn call_door(&self, door: u32, bits: &[u64], values: &mut Vec<Value>) -> DoorAnswer {
        match self.inner.doors.get(door as usize) {
            Some(door) => (door.function)(bits, values),
            None => DoorAnswer::Mistake("a door that was never opened was called".to_owned()),
        }
    }
}

/// What more a host says about a door it just opened: its labels (D51, D55), units (D111), note (D195) and its
/// values' names (D190).
pub struct DoorOptions<'doors> {
    door: &'doors mut Door,
}

impl std::fmt::Debug for DoorOptions<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("DoorOptions").field("signature", &self.door.signature).finish()
    }
}

impl DoorOptions<'_> {
    fn set_labels(self, skip: usize, labels: &[&str]) -> Result<Self, Message> {
        let name = self.door.signature.name.clone();
        if labels.len() + skip != self.door.signature.parameters.len() {
            return Err(door_refusal(
                &name,
                format!(
                    "`{name}` takes {} values, but {} labels are given",
                    self.door.signature.parameters.len(),
                    labels.len() + skip
                ),
                "each of a door's values has one label, or none.",
            ));
        }
        for (position, label) in labels.iter().enumerate() {
            check_spelling(&name, label)?;
            if labels.iter().take(position).any(|earlier| earlier == label) {
                return Err(door_refusal(
                    &name,
                    format!("two of `{name}`'s values have the label `{label}`"),
                    "each label names one argument.",
                ));
            }
        }
        for (parameter, label) in self.door.signature.parameters.iter_mut().skip(skip).zip(labels) {
            parameter.label = Some((*label).to_owned());
        }
        Ok(self)
    }

    /// Gives every value of the door a label, in order, as `["from", "to"]` for `rand(from: 1, to: 6)`.
    ///
    /// # Errors
    ///
    /// Refuses labels that don't follow Lohk's spelling (D24), or that don't match the door's values in number.
    pub fn labels<const COUNT: usize>(self, labels: [&str; COUNT]) -> Result<Self, Message> {
        self.set_labels(0, &labels)
    }

    /// Gives the door's values their units, in order, `None` for a value with none, as `[Some("secs")]` for
    /// `wait(2 secs)` (D111). A script then passes a value in that unit, or another of its group that converts
    /// to it exactly, and a plain number is refused.
    ///
    /// # Errors
    ///
    /// Refuses units that don't match the door's values in number, a unit on a value that isn't an `i64` or an
    /// `f64`, and a unit that isn't written as a script writes one.
    pub fn units<const COUNT: usize>(self, units: [Option<&str>; COUNT]) -> Result<Self, Message> {
        self.units_of(&units)
    }

    /// The labels of [`DoorOptions::labels`], from a list as long as the door's values, for a host whose doors are
    /// known only while it runs, as the C API's are (D136).
    ///
    /// # Errors
    ///
    /// As [`DoorOptions::labels`].
    pub fn labels_of(self, labels: &[&str]) -> Result<Self, Message> {
        self.set_labels(0, labels)
    }

    /// The units of [`DoorOptions::units`], from a list as long as the door's values (D136).
    ///
    /// # Errors
    ///
    /// As [`DoorOptions::units`].
    pub fn units_of(self, units: &[Option<&str>]) -> Result<Self, Message> {
        let name = self.door.signature.name.clone();
        if units.len() != self.door.signature.parameters.len() {
            return Err(door_refusal(
                &name,
                format!(
                    "`{name}` takes {} values, but {} units are given",
                    self.door.signature.parameters.len(),
                    units.len()
                ),
                "each of a door's values has one unit, or `None`.",
            ));
        }
        for (parameter, unit) in self.door.signature.parameters.iter_mut().zip(units) {
            if let Some(unit) = *unit {
                parameter.host_type = measured(&name, parameter.host_type.clone(), unit)?;
            }
        }
        Ok(self)
    }

    /// Gives the value the door gives back a unit, as `"secs"` for a `now()` that gives a time (D111).
    ///
    /// # Errors
    ///
    /// Refuses a unit on a value that isn't an `i64` or an `f64`, and one that isn't written as a script writes it.
    pub fn result_unit(self, unit: &str) -> Result<Self, Message> {
        let name = self.door.signature.name.clone();
        self.door.signature.result = measured(&name, self.door.signature.result.clone(), unit)?;
        Ok(self)
    }

    /// Gives the door a note, which a description writes as the `///` line above it and an editor shows on hover,
    /// as `"Moves a character, stopping at walls."` (D195). It changes nothing a script does.
    ///
    /// # Errors
    ///
    /// Refuses a note holding a control character other than a line break, which its `///` lines can't hold.
    pub fn note(self, note: &str) -> Result<Self, Message> {
        if note.chars().any(|character| character.is_control() && character != '\n') {
            let door = self.door.signature.name.clone();
            return Err(door_refusal(
                &door,
                format!("`{door}`'s note holds a control character"),
                "a door's note is written as `///` lines, which hold text and line breaks only.",
            ));
        }
        self.door.note = Some(note.to_owned());
        Ok(self)
    }

    /// Names the door's values, in order, for its first line in a description, as `["who", "by"]` for
    /// `proc move(who : Character, by : BinRat[unit: px])` (D190). A value with no name given is named after its label,
    /// or `value`, `value_2` and so on. Names change nothing a script does: a call writes only labels.
    ///
    /// # Errors
    ///
    /// Refuses names that don't follow Lohk's spelling (D24), repeat, or don't match the door's values in number.
    pub fn names<const COUNT: usize>(self, names: [&str; COUNT]) -> Result<Self, Message> {
        let door = self.door.signature.name.clone();
        if names.len() != self.door.signature.parameters.len() {
            return Err(door_refusal(
                &door,
                format!(
                    "`{door}` takes {} values, but {} names are given",
                    self.door.signature.parameters.len(),
                    names.len()
                ),
                "each of a door's values has one name in its description.",
            ));
        }
        for (position, name) in names.iter().enumerate() {
            check_spelling(&door, name)?;
            if names.iter().take(position).any(|earlier| earlier == name) {
                return Err(door_refusal(
                    &door,
                    format!("two of `{door}`'s values are named `{name}`"),
                    "each name names one value.",
                ));
            }
        }
        self.door.names = names.iter().map(|name| (*name).to_owned()).collect();
        Ok(self)
    }

    /// Labels every value after the first, which by convention has none, as `["by"]` for `heal(goblin, by: 5)`.
    ///
    /// # Errors
    ///
    /// Refuses labels that don't follow Lohk's spelling (D24), or that don't match the door's values in number.
    pub fn labels_after_first<const COUNT: usize>(self, labels: [&str; COUNT]) -> Result<Self, Message> {
        self.set_labels(1, &labels)
    }
}

/// A door's number with a unit (D111, D244), the unit's spelling checked here and its name when a script loads.
fn measured(door: &str, base: HostType, unit: &str) -> Result<HostType, Message> {
    // trace: D111, D244. Every kind of number can have a unit.
    if !matches!(base, HostType::Int | HostType::BinRat | HostType::Decimal) {
        return Err(door_refusal(
            door,
            format!("only a number has a unit, but `{door}` is given `{unit}` for another type"),
            "a unit says what a number measures, as `secs` or `px per secs`.",
        ));
    }
    if crate::check::unit_from_text(unit, 0, 0).is_none() {
        return Err(door_refusal(
            door,
            format!("`{unit}` isn't written as a unit"),
            "a unit is written as a script writes it: `secs`, `px.point`, `px per secs`, `px times px`, or `time::secs`.",
        ));
    }
    Ok(HostType::Measured { base: Box::new(base), unit: unit.to_owned() })
}
