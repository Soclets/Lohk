//! A script in several files (D276, D277, D280, D281): the door a host opens for the files on a `uses` line, and a script
//! read with everything it uses.
//!
//! The whole script is one text, the file the host loads first and the ones it uses after it, so a place in any of them is a
//! line of that text, and each [`FilePart`] says which lines are whose.

use std::collections::HashMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

use crate::check::ScriptFile;
use crate::message::{FilePart, Message, Place};
use crate::syntax::parser::{parse, parse_after};
use crate::syntax::tree::{ExpressionKind, Item, Script, Word};

/// Why a host has no text for a file on a `uses` line (D276, D281).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileProblem {
    /// There's nothing of that name.
    Missing,
    /// This name is a file's and a folder's too, as `mobs.lohk` beside `mobs/`.
    FileAndFolder(String),
    /// It's there, but it can't be read, and why.
    Unreadable(String),
}

/// What a host does when a script uses a file: given the folders it's in and its own name, counted from the top folder, as
/// `["mobs", "goblin"]`, gives its text.
pub(crate) type FileDoor = dyn Fn(&[&str]) -> Result<String, FileProblem> + Send + Sync;

/// [`FileDoor`], borrowed for reading one script: an editor's own way to its files needn't be shared between threads.
pub type FilesFrom<'f> = &'f dyn Fn(&[&str]) -> Result<String, FileProblem>;

/// How many files one script may be in. Past it, a host that makes up files could keep a script loading for ever.
const MOST_FILES: usize = 1000;

/// trace: D281. A file out of a folder on disk: `folder/mobs/goblin.lohk` for `["mobs", "goblin"]`. The names follow Lohk's
/// spelling, so none can climb out of the folder.
#[cold]
pub(crate) fn from_folder(folder: &Path, path: &[&str]) -> Result<String, FileProblem> {
    let mut at: PathBuf = folder.to_path_buf();
    let Some((name, folders)) = path.split_last() else { return Err(FileProblem::Missing) };
    let both = |at: &Path, name: &str| at.join(format!("{name}.lohk")).is_file() && at.join(name).is_dir();
    for part in folders {
        if both(&at, part) {
            return Err(FileProblem::FileAndFolder((*part).to_owned()));
        }
        at.push(part);
    }
    if both(&at, name) {
        return Err(FileProblem::FileAndFolder((*name).to_owned()));
    }
    std::fs::read_to_string(at.join(format!("{name}.lohk"))).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => FileProblem::Missing,
        _ => FileProblem::Unreadable(error.to_string()),
    })
}

/// A script's own path among its files: its name without its folder or its ending.
fn own_path(name: &str) -> Vec<String> {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    vec![file.strip_suffix(".lohk").unwrap_or(file).to_owned()]
}

/// One file as it's found.
struct Found {
    path: Vec<String>,
    text: String,
    /// The files on its `uses` line, each with where it's written.
    uses: Vec<(Vec<String>, Place)>,
    /// Where those files are among the ones found.
    used: Vec<usize>,
    /// Whether everything it uses has been found, so it's ready to run after them.
    done: bool,
}

impl Found {
    #[cold]
    fn new(path: Vec<String>, text: String) -> Result<Found, Message> {
        let uses = parse(&text)?.uses;
        let uses = uses
            .iter()
            .map(|used| {
                let place = used.path.last().map_or(Place::default(), |word| word.place);
                (used.path.iter().map(|word| word.text.to_owned()).collect(), place)
            })
            .collect();
        Ok(Found { path, text, uses, used: Vec::new(), done: false })
    }

    /// How a sentence names it.
    fn word(&self) -> String {
        self.path.join("/")
    }
}

/// A script with everything it uses, as one text.
#[derive(Clone, Debug, Default)]
pub struct WholeScript {
    pub text: String,
    /// Each file's part of the text, the one the host loads first.
    pub parts: Vec<FilePart>,
    /// The files in the order they run, by their places in `parts` (D280).
    order: Vec<usize>,
    /// For each of `parts`, the files on its `uses` line, by their places in `parts`.
    used: Vec<Vec<usize>>,
}

impl WholeScript {
    /// trace: D276, D280, D281. Reads a script with everything it uses, straight or through others, each file once, and in
    /// an order where each one comes after the ones it uses. `name` and `source` are the file the host loads.
    ///
    /// # Errors
    ///
    /// The first file that can't be read, isn't there, or uses itself through others, as a message with its file and line.
    #[cold]
    pub fn read(name: &str, source: &str, files: Option<FilesFrom>) -> Result<WholeScript, Message> {
        WholeScript::read_as(own_path(name), name, source, files)
    }

    /// [`WholeScript::read`] for a file that isn't in the top folder, as an editor has open: `path` is the folders it's in and
    /// its own name (D281).
    ///
    /// # Errors
    ///
    /// As [`WholeScript::read`].
    #[cold]
    pub fn read_as(
        path: Vec<String>,
        name: &str,
        source: &str,
        files: Option<FilesFrom>,
    ) -> Result<WholeScript, Message> {
        // Another file is shown by its place in the top folder, which the one the host loads is in.
        let own = format!("{}.lohk", path.join("/"));
        let beside = name
            .strip_suffix(own.as_str())
            .unwrap_or_else(|| name.rfind(['/', '\\']).map_or("", |at| name.get(..=at).unwrap_or("")));
        let shown = |path: &[String]| format!("{beside}{}.lohk", path.join("/"));
        let located = |found: &Found, first: bool, mut message: Message| {
            message.locate(if first { name } else { "" }, &found.text);
            if !first {
                message.file = shown(&found.path);
            }
            message
        };
        let main = Found::new(path, source.to_owned()).map_err(|mut message| {
            message.locate(name, source);
            message
        })?;
        let mut places: HashMap<Vec<String>, usize> = HashMap::from([(main.path.clone(), 0)]);
        let mut found = vec![main];
        let mut order = Vec::new();
        // The files being gone through, each used by the one before it, and which of its files is next.
        let mut open: Vec<(usize, usize)> = vec![(0, 0)];
        while let Some((current, next)) = open.last_mut() {
            let current = *current;
            let Some(file) = found.get(current) else { break };
            let Some((path, place)) = file.uses.get(*next).cloned() else {
                order.push(current);
                if let Some(file) = found.get_mut(current) {
                    file.done = true;
                }
                open.pop();
                continue;
            };
            *next += 1;
            if let Some(&known) = places.get(&path) {
                if !found.get(known).is_some_and(|known| known.done) {
                    return Err(circle(&found, &open, known, located));
                }
                if let Some(file) = found.get_mut(current) {
                    file.used.push(known);
                }
                continue;
            }
            let refuse =
                |what: String, why: &str| located(file, current == 0, Message::refused(place, what).with_why(why));
            let Some(files) = files else {
                return Err(refuse(
                    "this game hands over no other files, so nothing can be used".to_owned(),
                    "the game decides what each name on a `uses` line gives, and this one opens no way to other files.",
                ));
            };
            if found.len() == MOST_FILES {
                let message = Message::not_built_yet(place, format!("a script in more than {MOST_FILES} files isn't"));
                return Err(located(file, current == 0, message));
            }
            let asked: Vec<&str> = path.iter().map(String::as_str).collect();
            let text = files(&asked).map_err(|problem| match problem {
                FileProblem::Missing => refuse(
                    format!("the game has no file `{}`", path.join("/")),
                    "names on a `uses` line count from the top folder, the one with the script the game loads, and a file in a folder goes in the folder's `{ }`, as `mobs{goblin{Goblin}}`.",
                ),
                FileProblem::FileAndFolder(name) => refuse(
                    format!("`{name}` is a file and a folder here, so nothing says which is meant"),
                    "a file and a folder never have the same name, as `mobs.lohk` beside `mobs/`.",
                ),
                FileProblem::Unreadable(why) => refuse(
                    format!("the file `{}` can't be read: {why}", path.join("/")),
                    "a script runs only with every file it uses.",
                ),
            })?;
            let used = Found::new(path.clone(), text.clone()).map_err(|mut message| {
                message.locate(&shown(&path), &text);
                message
            })?;
            let at = found.len();
            if let Some(file) = found.get_mut(current) {
                file.used.push(at);
            }
            places.insert(path, at);
            found.push(used);
            open.push((at, 0));
        }
        Ok(WholeScript::joined(name, found, order, shown))
    }

    /// A script's files read again out of its whole text, for the debugger (D202).
    ///
    /// # Errors
    ///
    /// As [`WholeScript::read`], which has read them once already.
    #[cold]
    pub(crate) fn again(parts: &[FilePart], text: &str) -> Result<WholeScript, Message> {
        let Some(first) = parts.first() else { return Err(Message::internal("a script in several files has none")) };
        WholeScript::read(&first.name, first.text(text), Some(&|path| from_parts(parts, text, path)))
    }

    /// trace: D204. Gives `work` the script's types alone, with a file after them that takes every one out and has the
    /// procedure `procedure`, whose result is a value written for the debugger.
    #[cold]
    pub(crate) fn with_value<T>(&self, procedure: &str, work: impl FnOnce(&[ScriptFile]) -> T) -> Result<T, Message> {
        let mut trees = Vec::with_capacity(self.order.len() + 1);
        let mut first_id = 0;
        let mut lines = 0;
        let mut first_line = String::new();
        let mut taken = std::collections::HashSet::new();
        let mut made: Vec<Vec<String>> = Vec::new();
        let place_in_order = |index: usize| self.order.iter().position(|&known| known == index).unwrap_or(0);
        for &index in &self.order {
            let Some(part) = self.parts.get(index) else { continue };
            let mut tree = parse_after(part.text(&self.text), part.lines_before, first_id)?;
            first_id = tree.expression_count;
            lines = lines.max(part.lines_before.saturating_add(tree.source.lines().count().try_into().unwrap_or(0)));
            only_types(&mut tree);
            // What a line takes out can be something that isn't left, and that's no longer there to take.
            for (used, &from) in tree.uses.iter_mut().zip(self.used.get(index).into_iter().flatten()) {
                let left = made.get(place_in_order(from));
                used.taken.retain(|taken| {
                    left.is_some_and(|left: &Vec<String>| left.iter().any(|name| name == taken.name.text))
                });
            }
            let own: Vec<String> = tree.items.iter().filter_map(type_name).map(str::to_owned).collect();
            let names: Vec<&str> =
                own.iter().map(String::as_str).filter(|name| taken.insert((*name).to_owned())).collect();
            // A file is written in the braces of its folders, and one that makes no types isn't used.
            if !names.is_empty() {
                let _ = write!(
                    first_line,
                    "{}{}{{{}}}{}",
                    if first_line.is_empty() { "" } else { ", " },
                    part.path.join("{"),
                    names.join(", "),
                    "}".repeat(part.path.len().saturating_sub(1))
                );
            }
            trees.push((tree, !names.is_empty(), part.path.join("/")));
            made.push(own);
        }
        let text =
            if first_line.is_empty() { procedure.to_owned() } else { format!("uses {{{first_line}}}\n\n{procedure}") };
        let last = parse_after(&text, lines, first_id)?;
        let mut files: Vec<ScriptFile> = self
            .order
            .iter()
            .zip(&trees)
            .map(|(&index, (tree, _, name))| ScriptFile {
                tree,
                name: name.clone(),
                used: self.used.get(index).into_iter().flatten().map(|&used| place_in_order(used)).collect(),
                taken_from: true,
            })
            .collect();
        let used = trees.iter().enumerate().filter(|(_, (_, used, _))| *used).map(|(index, _)| index).collect();
        files.push(ScriptFile { tree: &last, name: String::new(), used, taken_from: false });
        Ok(work(&files))
    }

    /// The files joined into one text, each starting on a line of its own.
    #[cold]
    fn joined(name: &str, found: Vec<Found>, order: Vec<usize>, shown: impl Fn(&[String]) -> String) -> WholeScript {
        let mut whole = WholeScript { text: String::new(), parts: Vec::new(), order, used: Vec::new() };
        let mut lines = 0u32;
        for (index, file) in found.into_iter().enumerate() {
            let start = whole.text.len();
            whole.text.push_str(&file.text);
            let end = whole.text.len();
            if !file.text.ends_with('\n') {
                whole.text.push('\n');
            }
            let count = whole.text.get(start..).map_or(0, |part| part.bytes().filter(|&byte| byte == b'\n').count());
            whole.parts.push(FilePart {
                name: if index == 0 { name.to_owned() } else { shown(&file.path) },
                path: file.path,
                lines_before: lines,
                start,
                end,
            });
            whole.used.push(file.used);
            lines = lines.saturating_add(u32::try_from(count).unwrap_or(u32::MAX));
        }
        whole
    }

    /// Gives `work` the script's files as they're checked, in the order they run (D280). `main_taken_from` is whether other
    /// files can take out what the first one makes, as an editor knows of a file it has open.
    ///
    /// # Errors
    ///
    /// A file that doesn't read, which [`WholeScript::read`] has already refused.
    pub fn checked<T>(&self, main_taken_from: bool, work: impl FnOnce(&[ScriptFile]) -> T) -> Result<T, Message> {
        let main = self.parts.first().map_or("", |part| part.text(&self.text));
        self.checked_with(main_taken_from, |first_id| parse_after(main, 0, first_id), work)
    }

    /// [`WholeScript::checked`] with the file the host loads read by `main`, given how many expressions come before it, as
    /// when it has an editor's cursor in it (D194).
    ///
    /// # Errors
    ///
    /// When a file doesn't read.
    #[cold]
    pub fn checked_with<'m, T>(
        &self,
        main_taken_from: bool,
        main: impl FnOnce(u32) -> Result<Script<'m>, Message>,
        work: impl FnOnce(&[ScriptFile]) -> T,
    ) -> Result<T, Message> {
        let mut trees: Vec<Script> = Vec::with_capacity(self.order.len());
        let mut first_id = 0;
        let used_first = self.order.iter().filter(|&&index| index != 0);
        for &index in used_first {
            let Some(part) = self.parts.get(index) else { continue };
            let tree = parse_after(part.text(&self.text), part.lines_before, first_id)?;
            first_id = tree.expression_count;
            trees.push(tree);
        }
        let mut main = main(first_id)?;
        // The file the host loads runs last, and its line can have changed since the others were found.
        let known = |path: &[Word]| {
            self.parts
                .iter()
                .position(|part| part.path.iter().map(String::as_str).eq(path.iter().map(|word| word.text)))
        };
        main.uses.retain(|used| known(&used.path).is_some_and(|index| index != 0));
        let main_used: Vec<usize> = main.uses.iter().filter_map(|used| known(&used.path)).collect();
        trees.push(main);
        let place_in_order = |index: usize| self.order.iter().position(|&known| known == index).unwrap_or(0);
        let files: Vec<ScriptFile> = self
            .order
            .iter()
            .zip(&trees)
            .map(|(&index, tree)| {
                let used = if index == 0 { Some(&main_used) } else { self.used.get(index) };
                ScriptFile {
                    tree,
                    name: self.parts.get(index).map_or_else(String::new, |part| part.path.join("/")),
                    used: used.into_iter().flatten().map(|&used| place_in_order(used)).collect(),
                    taken_from: index != 0 || main_taken_from,
                }
            })
            .collect();
        Ok(work(&files))
    }

    /// The files on a part's `uses` line, by their places in [`WholeScript::parts`], in the line's order.
    #[must_use]
    pub fn used_by(&self, part: usize) -> &[usize] {
        self.used.get(part).map_or(&[], Vec::as_slice)
    }
}

/// One of a script's files out of its whole text, as a door for files gives it.
#[cold]
pub(crate) fn from_parts(parts: &[FilePart], text: &str, path: &[&str]) -> Result<String, FileProblem> {
    let part = parts.iter().find(|part| part.path == path).ok_or(FileProblem::Missing)?;
    Ok(part.text(text).to_owned())
}

/// The name of a type, or of something types are written with; nothing for anything that runs.
fn type_name<'a>(item: &Item<'a>) -> Option<&'a str> {
    match item {
        Item::Record(record) => Some(record.name.text),
        Item::OneOf(one_of) => Some(one_of.name.text),
        Item::UnitGroup(group) => Some(group.name.text),
        Item::PrefixGroup(group) => Some(group.name.text),
        Item::Requirement(requirement) => Some(requirement.name.text),
        _ => None,
    }
}

/// Leaves only a script's types: what a value is written with, and nothing that runs (D204). A method runs, so one is left
/// only where its type says it meets a requirement, and a default that's a name's value is left out with the name.
#[cold]
pub(crate) fn only_types(tree: &mut Script) {
    tree.private.clear();
    tree.items.retain(|item| type_name(item).is_some());
    for item in &mut tree.items {
        match item {
            Item::Record(record) => {
                if record.meets.is_empty() {
                    record.methods.clear();
                }
                record.defaults.retain(|default| !matches!(default.value.kind, ExpressionKind::Name(_)));
            }
            Item::OneOf(one_of) if one_of.meets.is_empty() => one_of.methods.clear(),
            _ => {}
        }
    }
}

/// trace: D280. Files that use each other, refused at the first of them, with the circle shown.
#[cold]
fn circle(
    found: &[Found],
    open: &[(usize, usize)],
    again: usize,
    located: impl Fn(&Found, bool, Message) -> Message,
) -> Message {
    let from = open.iter().position(|&(file, _)| file == again).unwrap_or(0);
    let round = open.get(from..).unwrap_or(&[]);
    let word = |index: usize| found.get(index).map_or_else(String::new, Found::word);
    let first = word(again);
    let what = if round.len() == 1 {
        format!("`{first}` uses itself")
    } else {
        let others: Vec<String> =
            round.iter().skip(1).map(|&(file, _)| format!("`{}`, which uses ", word(file))).collect();
        format!("`{first}` uses {}`{first}` again", others.concat())
    };
    let Some((file, next)) = round.first().and_then(|&(file, next)| Some((found.get(file)?, next))) else {
        return Message::internal("a circle of files with no first one");
    };
    let place = next.checked_sub(1).and_then(|used| file.uses.get(used)).map_or(Place::default(), |&(_, place)| place);
    let message = Message::refused(place, what)
        .with_why("a file runs after the files it uses, so one of them has to come first.");
    located(file, again == 0, message)
}
