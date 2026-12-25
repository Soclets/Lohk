//! The language server's side of LSP: each message an editor sends, and what goes back (D7, D194 to D201, D206 to
//! D208). It's a library a host's own editor can build in and hand its doors (D199), and the program VS Code runs.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use lohk::{Concern, Message, MessageKind};

use lohk::FileProblem;

use crate::analysis::{Analysis, Doorset, Kind};
use crate::files::{Around, Found, used_files};
use crate::json::{Json, object};
use crate::text;

/// The editor settings D208 adds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TypeNotes {
    #[default]
    Off,
    WhereNotObvious,
    Every,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Settings {
    pub type_notes: TypeNotes,
    pub block_notes: bool,
    /// trace: D216. Marks Lohk's code `unio`, which an editor colours with Unio's colours under Solarized.
    pub unio_colours: bool,
}

/// A script open in the editor.
struct Document {
    text: String,
    analysis: Analysis,
    doorset: Doorset,
    /// What the editor's status line says about its doors (D192, D200).
    status: String,
    /// The line the text cursor is on, counting from 0, once the editor has said (D196, D206).
    cursor: Option<u32>,
}

/// The semantic token kinds the server colours with (D7), in the order of its legend.
pub const TOKEN_TYPES: [&str; 13] = [
    "keyword",
    "variable",
    "parameter",
    "function",
    "method",
    "narrowing",
    "door",
    "type",
    "enumMember",
    "property",
    "number",
    "string",
    "comment",
];

/// The modifiers: a `mut` name, and a name where it's made.
/// `unio` marks every piece of Lohk's code when the editor's setting for Unio's colours under Solarized is on (D216),
/// for the editor's own colour rules to pick up; Lohk's server colours nothing itself (D78).
pub const TOKEN_MODIFIERS: [&str; 3] = ["mutable", "declaration", "unio"];

/// The language server.
#[derive(Default)]
pub struct Server {
    documents: HashMap<String, Document>,
    settings: Settings,
    /// Doors a host's own editor hands over from memory, used for every script (D199).
    host_doors: Option<Doorset>,
    next_request: u32,
    /// Set once the editor has said `exit`.
    pub finished: bool,
    /// The workspace's folder, for finding a name in every script (D201).
    root: Option<PathBuf>,
}

/// A `file:` URI's path, with `%` escapes read.
#[must_use]
pub fn path_of(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let mut bytes = Vec::new();
    let mut characters = rest.bytes();
    while let Some(byte) = characters.next() {
        if byte == b'%' {
            let high = characters.next()?;
            let low = characters.next()?;
            let hex = [high, low];
            bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    Some(PathBuf::from(String::from_utf8(bytes).ok()?))
}

/// A path as a `file:` URI.
#[must_use]
pub fn uri_of(path: &Path) -> String {
    let mut uri = String::from("file://");
    for byte in path.to_string_lossy().bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    uri
}

/// A file by its path from a top folder.
fn file_in(top: &Path, used: &[String]) -> PathBuf {
    let mut path = top.to_path_buf();
    path.extend(used);
    path.set_extension("lohk");
    path
}

/// Whether two URIs are one file's, however an editor writes them.
fn same_place(one: &str, other: &str) -> bool {
    one == other || path_of(one).is_some_and(|path| path_of(other) == Some(path))
}

/// Where a definition is written, wherever it's used from: its file, and its line and first character there.
fn place_of(uri: &str, analysis: &Analysis, definition: usize) -> Option<(PathBuf, u32, u32)> {
    let spot = analysis.definitions.get(definition)?.spot.filter(|spot| !spot.in_description)?;
    let uri = match spot.file {
        Some(file) => analysis.files.get(file)?.uri.as_str(),
        None => uri,
    };
    Some((path_of(uri)?, spot.line, spot.start))
}

/// What's written where something is used.
fn written_at(text: &str, found: &crate::analysis::Use) -> String {
    let line = text::lines(text).get(found.line as usize).copied().unwrap_or("").to_owned();
    line.chars().skip(found.start as usize).take(found.length as usize).collect()
}

fn position(line: u32, character: u32) -> Json {
    object([("line", line.into()), ("character", character.into())])
}

/// An LSP range on a line, from character `start` for `length` characters, counted in UTF-16 as LSP counts.
fn range_on(lines: &[&str], line: u32, start: u32, length: u32) -> Json {
    let text = lines.get(line as usize).copied().unwrap_or("");
    object([
        ("start", position(line, text::utf16_of(text, start))),
        ("end", position(line, text::utf16_of(text, start + length))),
    ])
}

/// The whole of a line as an LSP range.
fn whole_line(lines: &[&str], line: u32) -> Json {
    let text = lines.get(line as usize).copied().unwrap_or("");
    object([("start", position(line, 0)), ("end", position(line, text::utf16_of(text, u32::MAX)))])
}

fn response(id: &Json, result: Json) -> Json {
    object([("jsonrpc", "2.0".into()), ("id", id.clone()), ("result", result)])
}

fn error_response(id: &Json, code: i64, text: &str) -> Json {
    object([
        ("jsonrpc", "2.0".into()),
        ("id", id.clone()),
        ("error", object([("code", code.into()), ("message", text.into())])),
    ])
}

fn notification(method: &str, params: Json) -> Json {
    object([("jsonrpc", "2.0".into()), ("method", method.into()), ("params", params)])
}

/// A message's words for the editor: what's wrong and why, or its fix when that's all it has (Unio D101).
fn message_text(message: &Message) -> String {
    let mut text = match (&message.what, &message.fix) {
        (Some(what), _) => what.clone(),
        (None, Some(fix)) => format!("written as Lohk writes it: `{fix}`"),
        (None, None) => "refused".to_owned(),
    };
    if let Some(why) = &message.why {
        text.push('\n');
        text.push_str(why);
    }
    text
}

impl Server {
    #[must_use]
    pub fn new() -> Server {
        Server::default()
    }

    /// A language server for a host's own editor, which hands it the host's doors and types directly, with no
    /// `.d.lohk` file (D199).
    #[must_use]
    pub fn with_doors(doors: &lohk::Doors) -> Server {
        Server { host_doors: Some(Doorset::from_doors(doors)), ..Server::default() }
    }

    /// The doors a script is checked against, and what the status line says about them (D192, D200).
    fn doors_for(&self, uri: &str) -> (Doorset, String) {
        if let Some(doors) = &self.host_doors {
            return (doors.clone(), "Checked against the game's own doors.".to_owned());
        }
        let Some(path) = path_of(uri) else {
            return (Doorset::command(), "Not saved yet, so checked against `lohk run`'s doors.".to_owned());
        };
        let mut covering: Vec<(PathBuf, Result<Doorset, Message>)> = Vec::new();
        let mut folder = path.parent().map(Path::to_path_buf);
        while let Some(here) = folder {
            if let Ok(entries) = std::fs::read_dir(&here) {
                let mut found: Vec<PathBuf> = entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .filter(|candidate| candidate.to_string_lossy().ends_with(".d.lohk"))
                    .collect();
                found.sort();
                for description in found {
                    let Ok(text) = std::fs::read_to_string(&description) else { continue };
                    let relative =
                        path.strip_prefix(&here).map(|relative| relative.to_string_lossy().replace('\\', "/"));
                    let Ok(relative) = relative else { continue };
                    match Doorset::read(Some(description.to_string_lossy().into_owned()), text) {
                        Ok(doors) if doors.description.covers(&relative) => covering.push((description, Ok(doors))),
                        Ok(_) => {}
                        Err(message) => covering.push((description, Err(message))),
                    }
                }
            }
            folder = here.parent().map(Path::to_path_buf);
        }
        let name =
            |found: &PathBuf| found.file_name().map_or(String::new(), |name| name.to_string_lossy().into_owned());
        let readable: Vec<&(PathBuf, Result<Doorset, Message>)> =
            covering.iter().filter(|(_, read)| read.is_ok()).collect();
        match readable.as_slice() {
            [] => {
                if let Some((broken, Err(message))) = covering.first() {
                    let what = message.what.clone().unwrap_or_default();
                    return (Doorset::command(), format!("{} can't be read: {what}", name(broken)));
                }
                (
                    Doorset::command(),
                    "No .d.lohk file describes this script's doors, so it's checked as `lohk run` runs it, with show_msg, ask, rand and wait.".to_owned(),
                )
            }
            [(found, Ok(doors))] => (doors.clone(), format!("Doors from {}.", name(found))),
            [(first, Ok(doors)), (second, _), ..] => (
                doors.clone(),
                format!(
                    "Both {} and {} describe this script's doors, which is the host's mistake (D192); checked against {}.",
                    name(first),
                    name(second),
                    name(first)
                ),
            ),
            _ => (Doorset::command(), String::new()),
        }
    }

    /// Handles one message from the editor, giving every message to send back.
    #[must_use]
    pub fn handle(&mut self, message: &Json) -> Vec<Json> {
        let method = message.get("method").text().unwrap_or("");
        let id = message.get("id");
        let params = message.get("params");
        if method.is_empty() {
            // A reply to a request of the server's own, as `workspace/applyEdit`: nothing more to do.
            return Vec::new();
        }
        let result = match method {
            "initialize" => {
                self.root = params
                    .get("workspaceFolders")
                    .list()
                    .first()
                    .and_then(|folder| folder.get("uri").text())
                    .or_else(|| params.get("rootUri").text())
                    .and_then(path_of);
                Some(Server::capabilities())
            }
            "shutdown" => Some(Json::Null),
            "exit" => {
                self.finished = true;
                return Vec::new();
            }
            "textDocument/didOpen" => {
                let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("").to_owned();
                let text = params.at(&["textDocument", "text"]).text().unwrap_or("").to_owned();
                return self.open(&uri, text);
            }
            "textDocument/didChange" => {
                let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("").to_owned();
                let Some(text) = params.get("contentChanges").list().last().map(|change| change.get("text")) else {
                    return Vec::new();
                };
                let text = text.text().unwrap_or("").to_owned();
                return self.change(&uri, text);
            }
            "textDocument/didClose" => {
                let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("").to_owned();
                self.documents.remove(&uri);
                return vec![notification(
                    "textDocument/publishDiagnostics",
                    object([("uri", uri.into()), ("diagnostics", Json::List(Vec::new()))]),
                )];
            }
            "workspace/didChangeConfiguration" => {
                let unio_colours = self.settings.unio_colours;
                self.configure(params.at(&["settings", "lohk"]));
                if self.settings.unio_colours == unio_colours {
                    return Vec::new();
                }
                // trace: D216. The editor asks for every script's colours again.
                self.next_request += 1;
                return vec![object([
                    ("jsonrpc", "2.0".into()),
                    ("id", format!("lohk-{}", self.next_request).into()),
                    ("method", "workspace/semanticTokens/refresh".into()),
                ])];
            }
            "lohk/cursor" => {
                let uri = params.get("uri").text().unwrap_or("").to_owned();
                let line = params.get("line").count();
                return self.move_cursor(&uri, line);
            }
            "lohk/scriptInfo" => Some(self.script_info(params.get("uri").text().unwrap_or(""))),
            "textDocument/hover" => Some(self.with_document(params, hover)),
            "textDocument/completion" => Some(self.completion(params)),
            "textDocument/signatureHelp" => Some(self.signature(params)),
            "textDocument/documentSymbol" => Some(self.document(params, crate::features::outline)),
            "textDocument/foldingRange" => Some(self.document(params, crate::features::folding)),
            "textDocument/formatting" => Some(self.document(params, crate::features::format)),
            "textDocument/documentHighlight" => Some(self.with_document(params, crate::features::highlights)),
            "workspace/symbol" => Some(self.workspace_symbols(params.get("query").text().unwrap_or(""))),
            "textDocument/definition" => Some(self.definition(params)),
            "textDocument/references" => Some(self.references(params)),
            "textDocument/prepareRename" => Some(self.prepare_rename(params)),
            "textDocument/rename" => match self.rename(params) {
                Ok(edit) => Some(edit),
                Err(why) => return vec![error_response(id, -32803, &why)],
            },
            "textDocument/codeAction" => Some(self.code_actions(params)),
            "textDocument/semanticTokens/full" => Some(self.semantic_tokens(params)),
            "textDocument/onTypeFormatting" => Some(self.on_type(params)),
            _ => None,
        };
        if id.is_null() {
            return Vec::new();
        }
        match result {
            Some(result) => vec![response(id, result)],
            None => vec![error_response(id, -32601, &format!("Lohk's language server doesn't handle `{method}`"))],
        }
    }

    fn capabilities() -> Json {
        let legend = object([
            ("tokenTypes", Json::List(TOKEN_TYPES.iter().map(|kind| (*kind).into()).collect())),
            ("tokenModifiers", Json::List(TOKEN_MODIFIERS.iter().map(|kind| (*kind).into()).collect())),
        ]);
        object([
            (
                "capabilities",
                object([
                    ("textDocumentSync", 1u32.into()),
                    ("hoverProvider", true.into()),
                    // trace: D194, D198. Suggestions come in the dropdown only: no inline completion provider.
                    (
                        "completionProvider",
                        object([(
                            "triggerCharacters",
                            Json::List([".", "'", "(", "[", "{", ",", " "].into_iter().map(Json::from).collect()),
                        )]),
                    ),
                    ("definitionProvider", true.into()),
                    (
                        "signatureHelpProvider",
                        object([
                            ("triggerCharacters", Json::List(vec!["(".into(), ",".into()])),
                            ("retriggerCharacters", Json::List(vec![" ".into(), ":".into()])),
                        ]),
                    ),
                    ("documentSymbolProvider", true.into()),
                    ("foldingRangeProvider", true.into()),
                    ("documentHighlightProvider", true.into()),
                    ("documentFormattingProvider", true.into()),
                    ("workspaceSymbolProvider", true.into()),
                    ("referencesProvider", true.into()),
                    ("renameProvider", object([("prepareProvider", true.into())])),
                    ("codeActionProvider", true.into()),
                    ("semanticTokensProvider", object([("legend", legend), ("full", true.into())])),
                    (
                        "documentOnTypeFormattingProvider",
                        object([
                            ("firstTriggerCharacter", "\n".into()),
                            ("moreTriggerCharacter", Json::List(vec!["/".into()])),
                        ]),
                    ),
                ]),
            ),
            (
                "serverInfo",
                object([("name", "lohk-language-server".into()), ("version", env!("CARGO_PKG_VERSION").into())]),
            ),
        ])
    }

    /// What one script's analysis gives, for a request about the whole script.
    fn document(&self, params: &Json, work: impl FnOnce(&Analysis) -> Json) -> Json {
        let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("");
        self.documents.get(uri).map_or(Json::Null, |document| work(&document.analysis))
    }

    /// trace: D41. The box showing a call's parameters while it's typed.
    fn signature(&self, params: &Json) -> Json {
        let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("");
        let Some(document) = self.documents.get(uri) else { return Json::Null };
        let line = params.at(&["position", "line"]).count().unwrap_or(0);
        let character = params.at(&["position", "character"]).count().unwrap_or(0);
        crate::features::signature(&document.text, &document.analysis, &document.doorset, line, character)
    }

    /// trace: D201. A name found in every script of the workspace, an open one as the editor holds it.
    fn workspace_symbols(&self, query: &str) -> Json {
        let mut found = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        for (uri, document) in &self.documents {
            found.extend(crate::features::symbols_matching(uri, &document.analysis, query));
            seen.push(uri.clone());
        }
        if let Some(root) = &self.root {
            for path in crate::features::scripts_under(root) {
                let uri = uri_of(&path);
                if seen.contains(&uri) {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else { continue };
                let (doorset, _) = self.doors_for(&uri);
                let analysis = self.analyse(&uri, &text, &doorset);
                found.extend(crate::features::symbols_matching(&uri, &analysis, query));
            }
        }
        Json::List(found)
    }

    /// trace: D194. The dropdown's suggestions where the cursor is.
    fn completion(&self, params: &Json) -> Json {
        let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("");
        let Some(document) = self.documents.get(uri) else { return Json::List(Vec::new()) };
        let line = params.at(&["position", "line"]).count().unwrap_or(0);
        let character = params.at(&["position", "character"]).count().unwrap_or(0);
        let written = text::lines(&document.text).get(line as usize).copied().unwrap_or("");
        let column = text::character_of(written, character);
        if let Some(at) = crate::files::in_uses(&document.text, line, column) {
            return self.completion_on_uses(uri, &document.text, &at);
        }
        crate::complete::completions(&document.text, &document.analysis, &document.doorset, line, character)
    }

    fn configure(&mut self, lohk_settings: &Json) {
        self.settings.type_notes = match lohk_settings.get("typeNotes").text() {
            Some("whereNotObvious") => TypeNotes::WhereNotObvious,
            Some("every") => TypeNotes::Every,
            _ => TypeNotes::Off,
        };
        self.settings.block_notes = lohk_settings.get("blockNotes").boolean().unwrap_or(false);
        self.settings.unio_colours = lohk_settings.get("unioColours").boolean().unwrap_or(false);
    }

    fn open(&mut self, uri: &str, text: String) -> Vec<Json> {
        let (doorset, status) = self.doors_for(uri);
        let analysis = self.analyse(uri, &text, &doorset);
        self.documents.insert(uri.to_owned(), Document { text, analysis, doorset, status, cursor: None });
        let mut out = self.publish(uri);
        out.extend(self.refresh_users(uri));
        out
    }

    fn change(&mut self, uri: &str, text: String) -> Vec<Json> {
        if !self.documents.contains_key(uri) {
            return self.open(uri, text);
        }
        let analysis = self.documents.get(uri).map(|document| self.analyse(uri, &text, &document.doorset));
        if let (Some(document), Some(analysis)) = (self.documents.get_mut(uri), analysis) {
            document.analysis = analysis;
            document.text = text;
        }
        let mut out = self.add_comma(uri);
        out.extend(self.publish(uri));
        out.extend(self.refresh_users(uri));
        out
    }

    /// trace: D277. Every other open script with this one among its files is checked again, now that it has changed.
    fn refresh_users(&mut self, uri: &str) -> Vec<Json> {
        let users: Vec<String> = self
            .documents
            .iter()
            .filter(|(known, document)| {
                known.as_str() != uri && document.analysis.files.iter().any(|file| same_place(&file.uri, uri))
            })
            .map(|(known, _)| known.clone())
            .collect();
        let mut out = Vec::new();
        for user in users {
            let analysis =
                self.documents.get(&user).map(|document| self.analyse(&user, &document.text, &document.doorset));
            if let (Some(document), Some(analysis)) = (self.documents.get_mut(&user), analysis) {
                document.analysis = analysis;
            }
            out.extend(self.publish(&user));
        }
        out
    }

    /// A script's text by its path, as the editor holds it or as it's saved, with its URI.
    fn text_at(&self, path: &Path) -> Option<(String, String)> {
        let open = self.documents.iter().find(|(uri, _)| path_of(uri).as_deref() == Some(path));
        match open {
            Some((uri, document)) => Some((uri.clone(), document.text.clone())),
            None => std::fs::read_to_string(path).ok().map(|text| (uri_of(path), text)),
        }
    }

    /// trace: D281. A file on a `uses` line, by its path from the top folder.
    fn find_file(&self, top: &Path, path: &[&str]) -> Found {
        let mut at = top.to_path_buf();
        for (index, name) in path.iter().enumerate() {
            let file = at.join(format!("{name}.lohk"));
            let found = self.text_at(&file);
            if found.is_some() && at.join(name).is_dir() {
                return Err(FileProblem::FileAndFolder((*name).to_owned()));
            }
            if index + 1 == path.len() {
                return found.ok_or(FileProblem::Missing);
            }
            at.push(name);
        }
        Err(FileProblem::Missing)
    }

    /// trace: D281. The top folder for a script, which its `uses` line counts from: the nearest one it's in that has every
    /// file on the line, or the most of them, as when one isn't written yet.
    fn top_folder(&self, path: &Path, text: &str) -> PathBuf {
        let own = path.parent().unwrap_or(Path::new("")).to_path_buf();
        let used = used_files(text);
        let mut best = (0, own.clone());
        for folder in own.ancestors().take(16) {
            let there = used
                .iter()
                .filter(|used| {
                    let used: Vec<&str> = used.iter().map(String::as_str).collect();
                    self.find_file(folder, &used).is_ok()
                })
                .count();
            if there > best.0 {
                best = (there, folder.to_path_buf());
            }
            if there == used.len() || self.root.as_deref() == Some(folder) {
                break;
            }
        }
        best.1
    }

    /// The scripts of the workspace, or of a script's own folder and the ones in it when no workspace is open.
    fn scripts_around(&self, path: &Path, top: &Path) -> Vec<PathBuf> {
        let root = self.root.as_deref().filter(|root| path.starts_with(root)).unwrap_or(top);
        let mut scripts = crate::features::scripts_under(root);
        for open in self.documents.keys().filter_map(|uri| path_of(uri)) {
            if open.starts_with(root) && !scripts.contains(&open) {
                scripts.push(open);
            }
        }
        scripts
    }

    /// The scripts that take something out of this one, by their paths, each with its text.
    fn users_of(&self, path: &Path, top: &Path) -> Vec<(PathBuf, String)> {
        let mut users = Vec::new();
        let Some(name) = path.file_stem().map(|name| name.to_string_lossy().into_owned()) else { return users };
        for script in self.scripts_around(path, top) {
            if script == path {
                continue;
            }
            let Some((_, text)) = self.text_at(&script) else { continue };
            let used = used_files(&text);
            if !used.iter().any(|used| used.last() == Some(&name)) {
                continue;
            }
            let from = self.top_folder(&script, &text);
            if used.iter().any(|used| file_in(&from, used) == path) {
                users.push((script, text));
            }
        }
        users
    }

    /// trace: D277. Reads and checks a script with the files it uses, as the editor holds them.
    fn analyse(&self, uri: &str, text: &str, doorset: &Doorset) -> Analysis {
        let Some(path) = path_of(uri) else { return Analysis::new(text, doorset) };
        let top = self.top_folder(&path, text);
        let within = path.strip_prefix(&top).unwrap_or(&path).with_extension("");
        let own = within.iter().map(|part| part.to_string_lossy().into_owned()).collect();
        let around = Around {
            path: own,
            find: &|used| self.find_file(&top, used),
            is_used: &|| !self.users_of(&path, &top).is_empty(),
        };
        Analysis::of(text, doorset, &around)
    }

    /// trace: D276, D281. The suggestions on a `uses` line: files and folders, or what a file makes.
    fn completion_on_uses(&self, uri: &str, text: &str, at: &crate::files::InUses) -> Json {
        use crate::complete::{OnUses, on_uses};
        if at.after_as {
            return Json::List(Vec::new());
        }
        let Some(path) = path_of(uri) else { return Json::List(Vec::new()) };
        let top = self.top_folder(&path, text);
        let names: Vec<&str> = at.path.iter().map(String::as_str).collect();
        if let Ok((uri, text)) = self.find_file(&top, &names) {
            let (doorset, _) = self.doors_for(&uri);
            return on_uses(&OnUses::Made(crate::features::made_by(&self.analyse(&uri, &text, &doorset))), &at.written);
        }
        let folder = names.iter().fold(top, |folder, name| folder.join(name));
        let (mut files, mut folders) = (Vec::new(), Vec::new());
        for script in crate::features::scripts_under(&folder) {
            let Ok(within) = script.strip_prefix(&folder) else { continue };
            let within = within.with_extension("");
            let Some(first) = within.iter().next().map(|name| name.to_string_lossy().into_owned()) else { continue };
            let list = if within.iter().count() == 1 { &mut files } else { &mut folders };
            // A script never uses itself.
            if script != path && !list.contains(&first) {
                list.push(first);
            }
        }
        on_uses(&OnUses::Files { files, folders }, &at.written)
    }

    /// trace: D271. The comma left out at the end of the line above the cursor's, added as the cursor's line is typed.
    fn add_comma(&mut self, uri: &str) -> Vec<Json> {
        let Some(document) = self.documents.get(uri) else { return Vec::new() };
        let Some(cursor) = document.cursor else { return Vec::new() };
        let lines = text::lines(&document.text);
        let next_after = |line: u32| {
            (line + 1..=cursor).find(|&next| {
                let written = lines.get(next as usize).map_or("", |written| written.trim());
                !written.is_empty() && !written.starts_with("//")
            })
        };
        let Some(&(line, start)) = document.analysis.commas.iter().find(|(line, _)| next_after(*line) == Some(cursor))
        else {
            return Vec::new();
        };
        let edit = object([("range", range_on(&lines, line, start, 0)), ("newText", ",".into())]);
        vec![self.apply_edit("Lohk adds the comma left out", uri, edit)]
    }

    /// Asks the editor to make one edit to a script.
    fn apply_edit(&mut self, label: &str, uri: &str, edit: Json) -> Json {
        self.next_request += 1;
        let changes = Json::Object(vec![(uri.to_owned(), Json::List(vec![edit]))]);
        object([
            ("jsonrpc", "2.0".into()),
            ("id", format!("lohk-{}", self.next_request).into()),
            ("method", "workspace/applyEdit".into()),
            ("params", object([("label", label.into()), ("edit", object([("changes", changes)]))])),
        ])
    }

    /// The refusals, the lines that can pause, and the status line, as they stand for the cursor's line.
    fn publish(&self, uri: &str) -> Vec<Json> {
        let Some(document) = self.documents.get(uri) else { return Vec::new() };
        let lines = text::lines(&document.text);
        let diagnostics: Vec<Json> = document
            .analysis
            .messages
            .iter()
            .filter(|message| document.analysis.is_marked(message, document.cursor))
            .map(|message| {
                let line = message.place.line.saturating_sub(1);
                let start = message.place.column.saturating_sub(1);
                let length = message.place.width.max(1);
                let mut members = vec![
                    ("range".to_owned(), range_on(&lines, line, start, length)),
                    // trace: D206. Every mark is a refusal, an error: no warnings, tips or hints.
                    ("severity".to_owned(), 1u32.into()),
                    ("source".to_owned(), "lohk".into()),
                    ("message".to_owned(), message_text(message).into()),
                ];
                let fix = lines.get(line as usize).and_then(|written| {
                    message.fix.clone().or_else(|| {
                        message
                            .fix_indentation
                            .map(|spaces| format!("{}{}", " ".repeat(spaces as usize), written.trim_start()))
                    })
                });
                if let Some(fix) = fix {
                    members.push(("data".to_owned(), object([("fix", fix.into()), ("line", line.into())])));
                }
                if message.kind != MessageKind::Refused {
                    members.push(("code".to_owned(), format!("{:?}", message.kind).into()));
                }
                Json::Object(members)
            })
            .collect();
        vec![
            notification(
                "textDocument/publishDiagnostics",
                object([("uri", uri.into()), ("diagnostics", Json::List(diagnostics))]),
            ),
            // trace: D52. The lines where the script can pause, for the editor to mark.
            notification(
                "lohk/pauses",
                object([
                    ("uri", uri.into()),
                    ("lines", Json::List(document.analysis.pause_lines().into_iter().map(Json::from).collect())),
                ]),
            ),
            // trace: D225. The arguments a call can change, each lent to a `mut` parameter, for the editor to mark.
            notification(
                "lohk/changes",
                object([
                    ("uri", uri.into()),
                    (
                        "spots",
                        Json::List(
                            document
                                .analysis
                                .changes
                                .iter()
                                .map(|&(line, start, length)| {
                                    let written = lines.get(line as usize).copied().unwrap_or("");
                                    object([
                                        ("line", line.into()),
                                        ("start", text::utf16_of(written, start).into()),
                                        ("end", text::utf16_of(written, start + length).into()),
                                    ])
                                })
                                .collect(),
                        ),
                    ),
                ]),
            ),
            notification(
                "lohk/status",
                object([
                    ("uri", uri.into()),
                    ("text", document.status.clone().into()),
                    ("description", document.doorset.path.clone().map_or(Json::Null, Json::from)),
                ]),
            ),
        ]
    }

    /// The cursor has moved to `line`: a line it left is put right, spacing first and then its notes when the
    /// settings say to write them (D196, D208), and the marks are shown again for where it is now (D206, D207).
    fn move_cursor(&mut self, uri: &str, line: Option<u32>) -> Vec<Json> {
        let settings = self.settings;
        let Some(document) = self.documents.get_mut(uri) else { return Vec::new() };
        let left = document.cursor;
        document.cursor = line;
        let mut out = Vec::new();
        if let Some(left) = left
            && Some(left) != line
        {
            let lines = text::lines(&document.text);
            let written = lines.get(left as usize).copied().unwrap_or("");
            let mut fixed = document
                .analysis
                .spacing
                .iter()
                .find(|(number, _)| *number == left)
                .map_or_else(|| written.to_owned(), |(_, fixed)| fixed.clone());
            let note = match settings.type_notes {
                TypeNotes::Off => None,
                TypeNotes::WhereNotObvious => document.analysis.type_note(left, true),
                TypeNotes::Every => document.analysis.type_note(left, false),
            }
            .or_else(|| if settings.block_notes { document.analysis.block_note(left) } else { None });
            if let Some(note) = note {
                fixed = format!("{} \\\\ {note}", fixed.trim_end());
            }
            if fixed != written {
                let edit = object([("range", whole_line(&lines, left)), ("newText", fixed.into())]);
                out.push(self.apply_edit("Lohk puts the line it left right", uri, edit));
            }
        }
        out.extend(self.publish(uri));
        out
    }

    fn script_info(&self, uri: &str) -> Json {
        let (doorset, status) = match self.documents.get(uri) {
            Some(document) => (document.doorset.clone(), document.status.clone()),
            None => self.doors_for(uri),
        };
        object([("description", doorset.path.map_or(Json::Null, Json::from)), ("status", status.into())])
    }

    /// Runs `work` on the document a request names, at the position it gives, counted in characters.
    fn with_document(&self, params: &Json, work: impl FnOnce(&Analysis, u32, u32) -> Json) -> Json {
        let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("");
        let Some(document) = self.documents.get(uri) else { return Json::Null };
        let line = params.at(&["position", "line"]).count().unwrap_or(0);
        let lines = text::lines(&document.text);
        let utf16 = params.at(&["position", "character"]).count().unwrap_or(0);
        let character = text::character_of(lines.get(line as usize).copied().unwrap_or(""), utf16);
        work(&document.analysis, line, character)
    }

    /// Where a definition is written, as an LSP location: in the script, or in its description (D201).
    fn location(uri: &str, document: &Document, definition: usize) -> Json {
        let Some(found) = document.analysis.definitions.get(definition) else { return Json::Null };
        let Some(spot) = found.spot else { return Json::Null };
        if spot.in_description {
            let Some(path) = &document.doorset.path else { return Json::Null };
            let lines = text::lines(&document.doorset.text);
            return object([
                ("uri", uri_of(Path::new(path)).into()),
                ("range", range_on(&lines, spot.line, spot.start, spot.length)),
            ]);
        }
        // trace: D277. In another file it uses.
        let (uri, written) = match spot.file.and_then(|file| document.analysis.files.get(file)) {
            Some(file) => (file.uri.as_str(), file.text.as_str()),
            None => (uri, document.text.as_str()),
        };
        let lines = text::lines(written);
        object([("uri", uri.into()), ("range", range_on(&lines, spot.line, spot.start, spot.length))])
    }

    fn definition(&self, params: &Json) -> Json {
        let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("");
        let Some(document) = self.documents.get(uri) else { return Json::Null };
        let found = self.with_document(params, |analysis, line, character| {
            analysis.use_at(line, character).map_or(Json::Null, |found| Json::from(found.definition))
        });
        found.count().map_or(Json::Null, |definition| Server::location(uri, document, definition as usize))
    }

    /// trace: D201, D277. Every script a definition can be named in, with what's known of each: this one, the file that makes
    /// it, and each one that uses that file, or any other, since a value takes its fields and methods with it.
    fn scripts_naming(&self, uri: &str, document: &Document, definition: usize) -> Vec<(String, Analysis)> {
        let spot = document.analysis.definitions.get(definition).and_then(|found| found.spot);
        let mut found = Vec::new();
        // Without a place it's Lohk's own or the host's, looked for in this script alone.
        let path = path_of(uri).filter(|_| spot.is_some_and(|spot| !spot.in_description));
        if let Some(path) = path {
            let top = self.top_folder(&path, &document.text);
            for script in self.scripts_around(&path, &top) {
                if script == path {
                    continue;
                }
                let Some((their_uri, text)) = self.text_at(&script) else { continue };
                let makes = spot
                    .and_then(|spot| document.analysis.files.get(spot.file?))
                    .is_some_and(|file| same_place(&file.uri, &their_uri));
                if !makes && used_files(&text).is_empty() {
                    continue;
                }
                let (doorset, _) = self.doors_for(&their_uri);
                let analysis = self.analyse(&their_uri, &text, &doorset);
                found.push((their_uri, analysis));
            }
        }
        found
    }

    fn references(&self, params: &Json) -> Json {
        let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("");
        let Some(document) = self.documents.get(uri) else { return Json::Null };
        let found = self.with_document(params, |analysis, line, character| {
            analysis.use_at(line, character).map_or(Json::Null, |found| Json::from(found.definition))
        });
        let Some(definition) = found.count() else { return Json::List(Vec::new()) };
        let definition = definition as usize;
        let mut locations = Vec::new();
        let mut add = |uri: &str, analysis: &Analysis, wanted: usize| {
            let lines = text::lines(&analysis.text);
            for found in analysis.uses.iter().filter(|found| found.definition == wanted) {
                locations.push(object([
                    ("uri", uri.into()),
                    ("range", range_on(&lines, found.line, found.start, found.length)),
                ]));
            }
        };
        add(uri, &document.analysis, definition);
        let place = place_of(uri, &document.analysis, definition);
        for (their_uri, analysis) in self.scripts_naming(uri, document, definition) {
            for index in 0..analysis.definitions.len() {
                if place.is_some() && place_of(&their_uri, &analysis, index) == place {
                    add(&their_uri, &analysis, index);
                }
            }
        }
        let written = Server::location(uri, document, definition);
        if !written.is_null() && !locations.contains(&written) {
            locations.push(written);
        }
        Json::List(locations)
    }

    /// trace: D201. What a rename would change: a name the script makes, never a door, a host's type or a built-in.
    fn renamable(&self, params: &Json) -> Result<(String, usize), String> {
        let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("");
        let document = self.documents.get(uri).ok_or("this script isn't open")?;
        let found = self.with_document(params, |analysis, line, character| {
            analysis.use_at(line, character).map_or(Json::Null, |found| Json::from(found.definition))
        });
        let definition = found.count().ok_or("there's no name here to rename")? as usize;
        let named = document.analysis.definitions.get(definition).ok_or("there's no name here to rename")?;
        match named.kind {
            Kind::Door => {
                return Err(format!("`{}` is one of the host's doors, so it isn't the script's to rename", named.name));
            }
            Kind::BuiltIn => return Err(format!("`{}` is built into Lohk, so it can't be renamed", named.name)),
            Kind::File => return Err(format!("`{}` is a file: rename it where it's kept, then here", named.name)),
            _ => {}
        }
        if named.spot.is_none_or(|spot| spot.in_description) {
            return Err(format!("`{}` comes from the host, so it isn't the script's to rename", named.name));
        }
        Ok((uri.to_owned(), definition))
    }

    fn prepare_rename(&self, params: &Json) -> Json {
        let Ok((uri, definition)) = self.renamable(params) else { return Json::Null };
        let Some(document) = self.documents.get(&uri) else { return Json::Null };
        let found = self.with_document(params, |analysis, line, character| {
            analysis.use_at(line, character).map_or(Json::Null, |found| {
                object([("line", found.line.into()), ("start", found.start.into()), ("length", found.length.into())])
            })
        });
        if found.is_null() || document.analysis.definitions.get(definition).is_none() {
            return Json::Null;
        }
        let lines = text::lines(&document.text);
        range_on(
            &lines,
            found.get("line").count().unwrap_or(0),
            found.get("start").count().unwrap_or(0),
            found.get("length").count().unwrap_or(0),
        )
    }

    /// trace: D201. Renames everywhere, checked as any new name is: Lohk's spelling (D24) and no clash (D71). A rename
    /// whose script Lohk would refuse where it didn't before isn't made.
    fn rename(&self, params: &Json) -> Result<Json, String> {
        let (uri, definition) = self.renamable(params)?;
        let document = self.documents.get(&uri).ok_or("this script isn't open")?;
        let new_name = params.get("newName").text().unwrap_or("").to_owned();
        let named = document.analysis.definitions.get(definition).ok_or("there's no name here to rename")?;
        if lohk::syntax::lexer::Keyword::is_keyword(&new_name) {
            return Err(format!("`{new_name}` is one of Lohk's keywords, so it can't be a name"));
        }
        let is_type = matches!(named.kind, Kind::Record | Kind::OneOf);
        if is_type {
            if !new_name.starts_with(|first: char| first.is_ascii_uppercase())
                || !new_name.chars().all(|character| character.is_ascii_alphanumeric())
            {
                return Err(format!(
                    "`{new_name}` isn't spelt as a type: a capital first, then letters and digits (D24)"
                ));
            }
        } else if named.kind.is_procedure() && named.name.contains('.') {
            return Err("a narrowed procedure is renamed with its word, one word at a time".to_owned());
        } else if let Err(message) = lohk::syntax::lexer::check_name_spelling(&new_name, lohk::Place::default()) {
            return Err(message.what.clone().unwrap_or_else(|| format!("`{new_name}` isn't spelt as a name")));
        }
        // trace: D276. A name taken out under another one is renamed as it's written: that one is this script's own, and the
        // one it has where it's made is everyone's.
        let written = self.with_document(params, |analysis, line, character| {
            analysis.use_at(line, character).map_or(Json::Null, |found| written_at(&analysis.text, found).into())
        });
        let old = written.text().unwrap_or("").to_owned();
        let local = named.original.is_some() && old == named.name;
        let place = place_of(&uri, &document.analysis, definition).filter(|_| !local);
        let mut scripts: Vec<(String, String, Vec<Json>)> = Vec::new();
        let mut add = |uri: &str, analysis: &Analysis, wanted: &[usize]| {
            let lines = text::lines(&analysis.text);
            let mut renamed: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
            let mut edits = Vec::new();
            for found in analysis.uses.iter().rev().filter(|found| wanted.contains(&found.definition)) {
                if written_at(&analysis.text, found) != old {
                    continue;
                }
                let Some(line) = renamed.get_mut(found.line as usize) else { continue };
                let characters: Vec<char> = line.chars().collect();
                let before: String = characters.iter().take(found.start as usize).collect();
                let after: String = characters.iter().skip((found.start + found.length) as usize).collect();
                *line = format!("{before}{new_name}{after}");
                edits.push(object([
                    ("range", range_on(&lines, found.line, found.start, found.length)),
                    ("newText", new_name.clone().into()),
                ]));
            }
            if !edits.is_empty() {
                scripts.push((uri.to_owned(), renamed.join("\n"), edits));
            }
        };
        add(&uri, &document.analysis, &[definition]);
        let mut others = Vec::new();
        if place.is_some() {
            others = self.scripts_naming(&uri, document, definition);
            for (their_uri, analysis) in &others {
                let same: Vec<usize> = (0..analysis.definitions.len())
                    .filter(|&index| place_of(their_uri, analysis, index) == place)
                    .collect();
                add(their_uri, analysis, &same);
            }
        }
        self.check_renamed(&scripts, &new_name, (&uri, document), &others)?;
        let changes = scripts.into_iter().map(|(uri, _, edits)| (uri, Json::List(edits))).collect();
        Ok(object([("changes", Json::Object(changes))]))
    }

    /// Whether every script a rename changes is still as it was: checked together with the new texts, so nothing new is
    /// refused in any of them.
    fn check_renamed(
        &self,
        scripts: &[(String, String, Vec<Json>)],
        new_name: &str,
        (uri, document): (&str, &Document),
        others: &[(String, Analysis)],
    ) -> Result<(), String> {
        let refusals = |analysis: &Analysis| -> Vec<String> {
            analysis
                .messages
                .iter()
                .filter(|message| message.concern == Concern::General)
                .filter_map(|message| message.what.clone())
                .collect()
        };
        // The editor's scripts as they'd be.
        let mut after = Server { root: self.root.clone(), host_doors: self.host_doors.clone(), ..Server::default() };
        for (known, open) in &self.documents {
            after.hold(known, open.text.clone(), &open.doorset);
        }
        for (known, text, _) in scripts {
            let (doorset, _) = self.doors_for(known);
            after.hold(known, text.clone(), &doorset);
        }
        for (known, text, _) in scripts {
            let before = if known == uri {
                refusals(&document.analysis)
            } else {
                others
                    .iter()
                    .find(|(other, _)| other == known)
                    .map_or_else(Vec::new, |(_, analysis)| refusals(analysis))
            };
            let (doorset, _) = self.doors_for(known);
            let checked = after.analyse(known, text, &doorset);
            if let Some(new) = refusals(&checked).into_iter().find(|what| !before.contains(what)) {
                return Err(format!("renaming to `{new_name}` would be refused: {new}"));
            }
        }
        Ok(())
    }

    /// Keeps a script's text as an open one's, without checking it.
    fn hold(&mut self, uri: &str, text: String, doorset: &Doorset) {
        let analysis = Analysis::default();
        let document = Document { text, analysis, doorset: doorset.clone(), status: String::new(), cursor: None };
        self.documents.insert(uri.to_owned(), document);
    }

    fn code_actions(&self, params: &Json) -> Json {
        let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("");
        let Some(document) = self.documents.get(uri) else { return Json::List(Vec::new()) };
        let lines = text::lines(&document.text);
        let mut actions = Vec::new();
        let edit_line = |line: u32, new_text: String| {
            object([(
                "changes",
                Json::Object(vec![(
                    uri.to_owned(),
                    Json::List(vec![object([("range", whole_line(&lines, line)), ("newText", new_text.into())])]),
                )]),
            )])
        };
        for diagnostic in params.at(&["context", "diagnostics"]).list() {
            let data = diagnostic.get("data");
            let (Some(fix), Some(line)) = (data.get("fix").text(), data.get("line").count()) else { continue };
            // trace: D196. A refusal's fix is one click away.
            actions.push(object([
                ("title", format!("Put it right: {}", fix.trim()).into()),
                ("kind", "quickfix".into()),
                ("diagnostics", Json::List(vec![diagnostic.clone()])),
                ("isPreferred", true.into()),
                ("edit", edit_line(line, fix.to_owned())),
            ]));
        }
        // trace: D208. Whatever the settings, a name's or an `end`'s note can be written by hand.
        let line = params.at(&["range", "start", "line"]).count().unwrap_or(0);
        let written = lines.get(line as usize).copied().unwrap_or("");
        let note = document
            .analysis
            .type_note(line, false)
            .map(|note| (note, "Write its type note"))
            .or_else(|| document.analysis.block_note(line).map(|note| (note, "Write its block note")));
        if let Some((note, title)) = note {
            actions.push(object([
                ("title", format!("{title}: \\\\ {note}").into()),
                ("kind", "refactor".into()),
                ("edit", edit_line(line, format!("{} \\\\ {note}", written.trim_end()))),
            ]));
        }
        Json::List(actions)
    }

    fn semantic_tokens(&self, params: &Json) -> Json {
        let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("");
        let Some(document) = self.documents.get(uri) else { return object([("data", Json::List(Vec::new()))]) };
        let tokens = crate::colour::tokens(&document.analysis);
        let lines = text::lines(&document.text);
        let unio = if self.settings.unio_colours { 1 << 2 } else { 0 };
        let mut data = Vec::new();
        let (mut last_line, mut last_start) = (0u32, 0u32);
        for token in tokens {
            let written = lines.get(token.line as usize).copied().unwrap_or("");
            let start = text::utf16_of(written, token.start);
            let length = text::utf16_of(written, token.start + token.length) - start;
            let delta_line = token.line - last_line;
            let delta_start = if delta_line == 0 { start - last_start } else { start };
            data.extend([delta_line, delta_start, length, token.kind, token.modifiers | unio].map(Json::from));
            last_line = token.line;
            last_start = start;
        }
        object([("data", Json::List(data))])
    }

    /// trace: D196. Spaces that are certain as you type: the indent after Enter, and the space after `//`.
    fn on_type(&self, params: &Json) -> Json {
        let uri = params.at(&["textDocument", "uri"]).text().unwrap_or("");
        let Some(document) = self.documents.get(uri) else { return Json::List(Vec::new()) };
        let lines = text::lines(&document.text);
        let line = params.at(&["position", "line"]).count().unwrap_or(0);
        let written = lines.get(line as usize).copied().unwrap_or("");
        match params.get("ch").text() {
            Some("\n") => {
                let previous = (0..line)
                    .rev()
                    .find(|&index| lines.get(index as usize).is_some_and(|text| !text.trim().is_empty()));
                let Some(previous) = previous else { return Json::List(Vec::new()) };
                let above = lines.get(previous as usize).copied().unwrap_or("");
                let wanted = text::indentation(above) + if opens_block(above) { 4 } else { 0 };
                let have = text::indentation(written);
                let mut edits = Vec::new();
                if have != wanted {
                    edits.push(object([
                        ("range", object([("start", position(line, 0)), ("end", position(line, have))])),
                        ("newText", " ".repeat(wanted as usize).into()),
                    ]));
                }
                // trace: D102, D20. A block just opened gets its `end` written under the line being typed.
                if needs_end(&lines, previous, line) {
                    let closing = format!("{}end", " ".repeat(text::indentation(above) as usize));
                    let edit = if lines.get(line as usize + 1).is_some() {
                        object([
                            ("range", object([("start", position(line + 1, 0)), ("end", position(line + 1, 0))])),
                            ("newText", format!("{closing}\n").into()),
                        ])
                    } else {
                        let end_of_line = text::utf16_of(written, u32::try_from(written.chars().count()).unwrap_or(0));
                        object([
                            (
                                "range",
                                object([("start", position(line, end_of_line)), ("end", position(line, end_of_line))]),
                            ),
                            ("newText", format!("\n{closing}").into()),
                        ])
                    };
                    edits.push(edit);
                }
                Json::List(edits)
            }
            Some("/") => {
                let at = text::character_of(written, params.at(&["position", "character"]).count().unwrap_or(0));
                let before: String = written.chars().take(at as usize).collect();
                let next = written.chars().nth(at as usize);
                if before.ends_with("//") && !before.ends_with("///") && next != Some(' ') && next != Some('/') {
                    let utf16 = text::utf16_of(written, at);
                    return Json::List(vec![object([
                        ("range", object([("start", position(line, utf16)), ("end", position(line, utf16))])),
                        ("newText", " ".into()),
                    ])]);
                }
                Json::List(Vec::new())
            }
            _ => Json::List(Vec::new()),
        }
    }
}

/// Whether the block the line `opener` opens has no `end` yet, Enter having just been pressed on `line` under it: the
/// first line after, at or left of the opener's depth, isn't the block's `end`, `elif`, `else` or `case`. Lines that
/// carry on a block, as `else`, never get one of their own.
fn needs_end(lines: &[&str], opener: u32, line: u32) -> bool {
    let Some(above) = lines.get(opener as usize) else { return false };
    let first = above.trim().split([' ', '(', '[', '{', '.']).next().unwrap_or("");
    if !opens_block(above) || matches!(first, "elif" | "else" | "case") || above.trim().starts_with("_::") {
        return false;
    }
    let depth = text::indentation(above);
    let next = lines
        .iter()
        .skip(line as usize + 1)
        .find(|written| !written.trim().is_empty() && text::indentation(written) <= depth);
    match next {
        Some(written) => {
            let word = written.trim().split([' ', '/']).next().unwrap_or("");
            !(text::indentation(written) == depth && matches!(word, "end" | "elif" | "else" | "case"))
        }
        None => true,
    }
}

/// Whether a line opens a block, so the line after it goes one level deeper (D9, D20).
fn opens_block(line: &str) -> bool {
    let trimmed = line.trim();
    // trace: D278
    let trimmed = trimmed.strip_prefix("priv ").unwrap_or(trimmed);
    let first = trimmed.split([' ', '(', '[', '{', '.']).next().unwrap_or("");
    let code = trimmed.split(" //").next().unwrap_or(trimmed);
    matches!(
        first,
        "proc"
            | "if"
            | "elif"
            | "else"
            | "while"
            | "for"
            | "for_each"
            | "match"
            | "case"
            | "record"
            | "one_of"
            | "kinds"
            | "group"
            | "comment"
            | "requirement"
    ) || code.ends_with(" otherwise")
        || code.ends_with("otherwise")
        || (trimmed.starts_with("_::") && !trimmed.contains(" = ") && !trimmed.ends_with(" base"))
}

/// What hovering over a place shows (D195): what it is and its type, its first line, and its `///` note.
fn hover(analysis: &Analysis, line: u32, character: u32) -> Json {
    let lines = text::lines(&analysis.text);
    // trace: D208. Hovering over an `end` says which block it closes, and offers to write its note.
    let written = lines.get(line as usize).copied().unwrap_or("");
    if written.trim() == "end"
        && character >= text::indentation(written)
        && let Some((_, note)) = analysis.end_notes.iter().find(|(end, _)| *end == line)
    {
        let shown =
            format!("```lohk\nend \\\\ {note}\n```\ncloses `{note}`; its note is one click away in the light bulb.");
        return object([
            ("contents", object([("kind", "markdown".into()), ("value", shown.into())])),
            ("range", range_on(&lines, line, text::indentation(written), 3)),
        ]);
    }
    let Some(found) = analysis.use_at(line, character) else { return Json::Null };
    let Some(definition) = analysis.definitions.get(found.definition) else { return Json::Null };
    let mut shown = String::new();
    let code = match (&definition.first_line, &definition.type_text) {
        (Some(first), _) if !definition.kind.is_name() && definition.kind != Kind::Field => first.clone(),
        (_, Some(type_text)) if definition.kind != Kind::Case => format!("{} : {type_text}", definition.name),
        _ => definition.name.clone(),
    };
    shown.push_str("```lohk\n");
    shown.push_str(&code);
    shown.push_str("\n```\n");
    let mut kind = definition.kind.word().to_owned();
    if let Some(owner) = &definition.owner {
        kind = format!("{kind} of `{owner}`");
    }
    if definition.can_pause {
        kind.push_str(", can pause (D52)");
    }
    shown.push_str(&kind);
    if let Some(note) = &definition.note {
        shown.push_str("\n\n");
        shown.push_str(note);
    }
    // trace: D208. Hovering over a name or an `end` offers to write its note.
    if let Some(note) = analysis
        .type_note(line, false)
        .filter(|_| analysis.makings.iter().any(|(making, index)| *making == line && *index == found.definition))
    {
        let _ = write!(shown, "\n\nIts type note, ``\\\\ {note}``, is one click away in the light bulb.");
    }
    object([
        ("contents", object([("kind", "markdown".into()), ("value", shown.into())])),
        ("range", range_on(&lines, found.line, found.start, found.length)),
    ])
}
