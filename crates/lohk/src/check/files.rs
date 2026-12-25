//! A script in several files (D276 to D278, D280, D281). They're one script, checked together, and each file has a table of
//! its own of the names its top level has: what it makes, and what it takes out of the files it uses. Checking something
//! goes by its own file's table, so two files can each have a `make`, and nothing is seen that wasn't taken out.

use std::collections::HashMap;

use super::names::{NameTable, Names};
use super::tree::{ProcedureId, VariableId};
use super::types::{Size, Type, TypeId};
use super::{Checker, NO_SHADOWING};
use crate::message::Place;
use crate::syntax::tree as syntax;

/// One file of a script, as it's checked: the files it uses come before it (D280).
#[derive(Debug)]
pub struct ScriptFile<'a> {
    pub tree: &'a syntax::Script<'a>,
    /// How a sentence names it, as `scores`, or `mobs/goblin` in a folder.
    pub name: String,
    /// Where each file of its `uses` line is among the script's files, in the line's order.
    pub used: Vec<usize>,
    /// Whether another file can take out what it makes, so a name of its own that it never reads isn't one nobody uses.
    pub taken_from: bool,
}

/// A top-level name made from a value written out plainly, and the file whose names that value is in (D103, D104).
#[derive(Clone, Copy, Debug)]
pub(super) struct Plain<'a> {
    pub(super) value: &'a syntax::Expression<'a>,
    pub(super) file: usize,
}

/// A handler group, and the file its handlers' cases see the names of.
#[derive(Clone, Copy, Debug)]
pub(super) struct GroupIn<'a> {
    pub(super) group: &'a syntax::HandlerGroup<'a>,
    pub(super) file: usize,
}

/// Something taken out of a file: where it comes from, and what it's called there.
#[derive(Clone, Copy, Debug)]
pub(super) struct TakenFrom<'a> {
    file: usize,
    name: &'a str,
}

/// The names one file's top level has. The checker holds the tables of the file it's in as its own, and the rest are kept
/// here.
#[derive(Clone, Default)]
pub(super) struct FileNames<'a> {
    plain_names: Names<'a, Plain<'a>>,
    changing_names: Names<'a, ()>,
    handler_groups: Names<'a, GroupIn<'a>>,
    procedure_names: NameTable<std::borrow::Cow<'a, str>, ProcedureId>,
    words: Names<'a, ()>,
    record_names: Names<'a, u32>,
    one_of_names: Names<'a, u32>,
    globals: Names<'a, VariableId>,
    taken: Names<'a, TakenFrom<'a>>,
    unit_groups: Vec<(std::borrow::Cow<'a, str>, u16)>,
    requirements: Vec<(&'a str, u32)>,
    prefixes: Vec<(&'a str, Vec<(String, Size)>)>,
}

/// What kind of thing a top level makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Made {
    Variable,
    Procedure,
    Record,
    OneOf,
    HandlerGroup,
    UnitGroup,
    PrefixGroup,
    Requirement,
}

/// What a file's top level makes, by name, each with whether it's `priv` (D278).
pub(super) type MadeNames<'a> = HashMap<&'a str, (Made, bool)>;

/// Every name a file's top level makes (D276, D278).
#[cold]
fn made_by<'a>(tree: &syntax::Script<'a>) -> MadeNames<'a> {
    let mut made = HashMap::new();
    let mut private = tree.private.iter().copied().peekable();
    for (index, item) in tree.items.iter().enumerate() {
        let is_private = private.next_if_eq(&index).is_some();
        let (name, kind) = match item {
            syntax::Item::Statement(syntax::Statement {
                kind: syntax::StatementKind::Name { marker, name, assign, .. },
                ..
            }) if *marker != syntax::Marker::None || *assign == syntax::Assign::Equals => (name.text, Made::Variable),
            syntax::Item::Statement(_) => continue,
            syntax::Item::Procedure(procedure) => match procedure.path.first() {
                Some(word) => (word.text, Made::Procedure),
                None => continue,
            },
            syntax::Item::Kinds(kinds) => (kinds.word.text, Made::Procedure),
            syntax::Item::Record(record) => (record.name.text, Made::Record),
            syntax::Item::OneOf(one_of) => (one_of.name.text, Made::OneOf),
            syntax::Item::HandlerGroup(group) => (group.name.text, Made::HandlerGroup),
            syntax::Item::UnitGroup(group) => (group.name.text, Made::UnitGroup),
            syntax::Item::PrefixGroup(group) => (group.name.text, Made::PrefixGroup),
            syntax::Item::Requirement(requirement) => (requirement.name.text, Made::Requirement),
        };
        made.entry(name).or_insert((kind, is_private));
    }
    made
}

impl<'a> Checker<'a> {
    /// Whether the script is in several files.
    pub(super) fn in_several_files(&self) -> bool {
        self.files.len() > 1
    }

    /// The file being checked.
    pub(super) fn this_file(&self) -> Option<&'a ScriptFile<'a>> {
        self.files.get(self.file)
    }

    /// Which file a line of the script is in.
    pub(super) fn file_of_line(&self, line: u32) -> usize {
        let holds = |file: &ScriptFile<'_>| file.tree.lines_before < line;
        let found = self.files.iter().enumerate().filter(|(_, file)| holds(file));
        found.max_by_key(|(_, file)| file.tree.lines_before).map_or(0, |(index, _)| index)
    }

    /// Changes to another file's names, giving the file it was in, to go back to.
    pub(super) fn enter(&mut self, file: usize) -> usize {
        let from = self.file;
        if from != file {
            let names = self.file_names.get_mut(file).map(std::mem::take).unwrap_or_default();
            let left = self.swap_names(names);
            if let Some(slot) = self.file_names.get_mut(from) {
                *slot = left;
            }
            self.file = file;
        }
        from
    }

    /// Puts a file's names in place of the ones the checker has, giving those back.
    fn swap_names(&mut self, names: FileNames<'a>) -> FileNames<'a> {
        FileNames {
            plain_names: std::mem::replace(&mut self.plain_names, names.plain_names),
            changing_names: std::mem::replace(&mut self.changing_names, names.changing_names),
            handler_groups: std::mem::replace(&mut self.handler_groups, names.handler_groups),
            procedure_names: std::mem::replace(&mut self.procedure_names, names.procedure_names),
            words: std::mem::replace(&mut self.words, names.words),
            record_names: std::mem::replace(&mut self.record_names, names.record_names),
            one_of_names: std::mem::replace(&mut self.one_of_names, names.one_of_names),
            globals: std::mem::replace(&mut self.globals, names.globals),
            taken: std::mem::replace(&mut self.taken, names.taken),
            unit_groups: std::mem::replace(&mut self.unit_groups, names.unit_groups),
            requirements: std::mem::replace(&mut self.requirements, names.requirements),
            prefixes: std::mem::replace(&mut self.prefixes, names.prefixes),
        }
    }

    /// Gives every file a table of its own, each starting with what the host opened, which is all the checker has so far.
    #[cold]
    pub(super) fn open_files(&mut self) {
        let host = self.swap_names(FileNames::default());
        self.file_names = self.files.iter().map(|_| host.clone()).collect();
        self.swap_names(host);
        self.made_names = self.files.iter().map(|file| made_by(file.tree)).collect();
    }

    /// trace: D276 to D278. What the file being entered takes out of the ones it uses, each checked: the file makes it, it
    /// isn't `priv`, and nothing else here has its name.
    #[cold]
    pub(super) fn take_out(&mut self) {
        let Some(this) = self.this_file() else { return };
        for (used, &from) in this.tree.uses.iter().zip(&this.used) {
            let Some(file) = self.files.get(from) else { continue };
            for taken in &used.taken {
                let (name, here) = (&taken.name, taken.here());
                let Some(&(made, private)) = self.made_names.get(from).and_then(|made| made.get(name.text)) else {
                    let what = format!("`{}` makes nothing named `{}`", file.name, name.text);
                    self.refuse_why(
                        name.place,
                        what,
                        "a file's `{ }` on a `uses` line lists what's taken out of it, by the names its top level makes.",
                    );
                    continue;
                };
                if private {
                    // trace: D278
                    let what = format!("`{}` is `priv` in `{}`, so only that file can use it", name.text, file.name);
                    self.refuse_why(name.place, what, "`priv` keeps something in the file that makes it.");
                    continue;
                }
                if self.taken_name_is_free(here, taken.alias.is_some()) {
                    self.take(made, name.text, here.text, from);
                    self.taken.insert(here.text, TakenFrom { file: from, name: name.text });
                }
            }
        }
    }

    /// trace: D71, D276. Whether what's taken out can have its name here, refusing where something has it already.
    #[cold]
    fn taken_name_is_free(&mut self, here: &syntax::Word<'a>, renamed: bool) -> bool {
        const CLASH: &str =
            "two of the same name are told apart by giving one another name with `as`, as `items{make as make_item}`.";
        let word = here.text;
        if let Some(&TakenFrom { file, .. }) = self.taken.get(word) {
            let other = self.files.get(file).map_or("", |file| file.name.as_str());
            self.refuse_why(here.place, format!("`{word}` is already taken out of `{other}`"), CLASH);
            return false;
        }
        if self.made_names.get(self.file).is_some_and(|made| made.contains_key(word)) {
            self.refuse_why(here.place, format!("`{word}` is made in this file too"), CLASH);
            return false;
        }
        if !renamed {
            return true;
        }
        if here.text.starts_with(|first: char| first.is_ascii_uppercase()) {
            let known =
                super::BUILT_IN_TYPES.contains(&word) || self.host_type_names.contains(word) || word == "Number";
            if known {
                self.refuse_why(here.place, format!("`{word}` already names a type"), NO_SHADOWING);
            }
            return !known;
        }
        self.check_new_name(here)
    }

    /// Copies one thing a file makes into this file's tables, under the name it has here.
    #[cold]
    fn take(&mut self, made: Made, name: &'a str, here: &'a str, from: usize) {
        let Some(theirs) = self.file_names.get(from) else { return };
        match made {
            Made::Variable => {
                if let Some(&variable) = theirs.globals.get(name) {
                    self.globals.insert(here, variable);
                }
                if let Some(&plain) = theirs.plain_names.get(name) {
                    self.plain_names.insert(here, plain);
                }
                if theirs.changing_names.contains(name) {
                    self.changing_names.add(here);
                }
            }
            Made::Procedure => {
                // A word comes with all its kinds, as `spawn.boss` with `spawn`.
                for (known, &procedure) in theirs.procedure_names.iter() {
                    let kind = match known.strip_prefix(name) {
                        Some("") => here.into(),
                        Some(kind) if kind.starts_with('.') => format!("{here}{kind}").into(),
                        _ => continue,
                    };
                    self.procedure_names.insert(kind, procedure);
                }
                self.words.add(here);
            }
            Made::Record => {
                if let Some(&record) = theirs.record_names.get(name) {
                    self.record_names.insert(here, record);
                }
            }
            Made::OneOf => {
                if let Some(&one_of) = theirs.one_of_names.get(name) {
                    self.one_of_names.insert(here, one_of);
                }
            }
            Made::HandlerGroup => {
                if let Some(&group) = theirs.handler_groups.get(name) {
                    self.handler_groups.insert(here, group);
                }
            }
            Made::UnitGroup => {
                if let Some((_, group)) = theirs.unit_groups.iter().find(|(known, _)| known == name) {
                    self.unit_groups.push((here.into(), *group));
                }
            }
            Made::PrefixGroup => {
                if let Some((_, prefixes)) = theirs.prefixes.iter().find(|(known, _)| *known == name) {
                    self.prefixes.push((here, prefixes.clone()));
                }
            }
            Made::Requirement => {
                if let Some(&(_, requirement)) = theirs.requirements.iter().find(|(known, _)| *known == name) {
                    self.requirements.push((here, requirement));
                }
            }
        }
    }

    /// trace: D277. Whether a name is another file's variable, which only that file can change, refusing the change here.
    pub(super) fn refuse_changing_taken(&mut self, name: &str, variable: VariableId, place: Place) -> bool {
        let Some(&TakenFrom { file, name: theirs }) = self.taken.get(name) else { return false };
        if self.globals.get(name) != Some(&variable) {
            return false;
        }
        let owner = self.files.get(file).map_or("", |file| file.name.as_str());
        let what = if theirs == name {
            format!("`{name}` belongs to `{owner}`, so only that file can change it")
        } else {
            format!("`{name}` is `{owner}`'s `{theirs}`, so only that file can change it")
        };
        self.refuse_why(
            place,
            what,
            "a file sees what it takes out of another as it is now, and changes it by calling a procedure of the file that made it.",
        );
        true
    }

    /// The top-level names a file takes out of others, which are there before its first line runs.
    #[cold]
    pub(super) fn taken_variables(&self) -> Names<'a, VariableId> {
        let mut names = Names::default();
        for name in self.taken.keys() {
            if let Some(&variable) = self.globals.get(name) {
                names.insert(*name, variable);
            }
        }
        names
    }

    /// trace: D4, D277, D278. What the host can call, by name, once everything is checked: what the file it loads makes,
    /// `priv` ones left out, and what that file takes out, under the names they have in it. A type's methods go with the
    /// type.
    pub(super) fn callable(&mut self) -> Option<Vec<(String, u32)>> {
        let tree = self.this_file()?.tree;
        if !self.in_several_files() && tree.private.is_empty() {
            return None;
        }
        Some(self.callable_of(tree))
    }

    /// [`Checker::callable`] for a script in several files, or with something `priv`.
    #[cold]
    #[inline(never)]
    fn callable_of(&mut self, tree: &syntax::Script<'a>) -> Vec<(String, u32)> {
        let made = made_by(tree);
        let private = |name: &str| made.get(name).is_some_and(|(_, private)| *private);
        let mut callable: Vec<(String, u32)> = self
            .procedure_names
            .iter()
            .filter(|(name, _)| !private(super::first_word(name)))
            .map(|(name, id)| (name.clone().into_owned(), id.0))
            .collect();
        let types: Vec<(&str, TypeId)> = self
            .record_names
            .iter()
            .map(|(name, &index)| (*name, Type::Record(index)))
            .chain(self.one_of_names.iter().map(|(name, &index)| (*name, Type::OneOf(index))))
            .filter(|(name, _)| !private(name))
            .map(|(name, found)| (name, self.program.types.intern(found)))
            .collect();
        for ((owner, method), id) in &self.methods {
            for (name, _) in types.iter().filter(|(_, type_id)| type_id == owner) {
                callable.push((format!("{name}.{method}"), id.0));
            }
        }
        callable.sort_by_key(|&(_, id)| id);
        callable
    }
}
