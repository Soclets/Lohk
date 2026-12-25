//! Lohk's language server, driven through LSP the way an editor drives it: the program is started, sent framed JSON
//! messages on its standard input, and its replies read from its standard output (D7, D52, D189 to D201, D206 to
//! D208).

use lohk_language_server::json::{Json, object};
use lohk_language_server::server::uri_of;

/// The editor's side of the tests, made only for them.
#[cfg(test)]
mod editor {
    use std::io::BufReader;
    use std::path::{Path, PathBuf};
    use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

    use lohk_language_server::json::{Json, object};
    use lohk_language_server::server::uri_of;
    use lohk_language_server::{read_message, write_message};

    /// An editor talking to the language server.
    pub struct Editor {
        child: Child,
        input: ChildStdin,
        output: BufReader<ChildStdout>,
        next_id: u32,
        /// Everything the server has sent that wasn't a reply.
        pub notifications: Vec<Json>,
        /// Edits the server asked the editor to make (`workspace/applyEdit`).
        pub edits: Vec<Json>,
    }

    impl Editor {
        pub fn start() -> Editor {
            Editor::start_in(None)
        }

        /// The language server started for a workspace folder, when one is given.
        pub fn start_in(root: Option<&Path>) -> Editor {
            let Ok(mut child) = Command::new(env!("CARGO_BIN_EXE_lohk-language-server"))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
            else {
                panic!("the language server didn't start")
            };
            let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else { panic!("no pipes") };
            let mut editor = Editor {
                child,
                input,
                output: BufReader::new(output),
                next_id: 0,
                notifications: Vec::new(),
                edits: Vec::new(),
            };
            let mut initialize = vec![("capabilities".to_owned(), object([]))];
            if let Some(root) = root {
                initialize.push(("rootUri".to_owned(), uri_of(root).into()));
            }
            let reply = editor.request("initialize", Json::Object(initialize));
            // trace: D198. Suggestions come only in the dropdown: no inline completion.
            assert!(reply.at(&["capabilities", "inlineCompletionProvider"]).is_null());
            assert!(!reply.at(&["capabilities", "completionProvider"]).is_null());
            editor.notify("initialized", object([]));
            editor
        }

        pub fn send(&mut self, message: &Json) {
            assert!(write_message(&mut self.input, message).is_ok(), "the language server stopped reading");
        }

        pub fn notify(&mut self, method: &str, params: Json) {
            self.send(&object([("jsonrpc", "2.0".into()), ("method", method.into()), ("params", params)]));
        }

        /// Sends a notification and gathers what comes back, by asking for something and waiting for its reply.
        pub fn notify_and_wait(&mut self, method: &str, params: Json) {
            self.notify(method, params);
            let _ = self.request("lohk/scriptInfo", object([("uri", "file:///nowhere.lohk".into())]));
        }

        pub fn request(&mut self, method: &str, params: Json) -> Json {
            self.next_id += 1;
            let id = self.next_id;
            self.send(&object([
                ("jsonrpc", "2.0".into()),
                ("id", id.into()),
                ("method", method.into()),
                ("params", params),
            ]));
            loop {
                let Ok(Some(message)) = read_message(&mut self.output) else { panic!("the language server stopped") };
                if message.get("id").count() == Some(id) && message.get("method").is_null() {
                    if !message.get("error").is_null() {
                        return object([("error", message.get("error").clone())]);
                    }
                    return message.get("result").clone();
                }
                if message.get("method").text() == Some("workspace/applyEdit") {
                    self.edits.push(message.get("params").clone());
                    let reply = object([
                        ("jsonrpc", "2.0".into()),
                        ("id", message.get("id").clone()),
                        ("result", object([("applied", true.into())])),
                    ]);
                    self.send(&reply);
                } else {
                    self.notifications.push(message);
                }
            }
        }

        pub fn open(&mut self, uri: &str, text: &str) {
            self.notify_and_wait(
                "textDocument/didOpen",
                object([(
                    "textDocument",
                    object([
                        ("uri", uri.into()),
                        ("languageId", "lohk".into()),
                        ("version", 1u32.into()),
                        ("text", text.into()),
                    ]),
                )]),
            );
        }

        pub fn change(&mut self, uri: &str, text: &str) {
            self.notify_and_wait(
                "textDocument/didChange",
                object([
                    ("textDocument", object([("uri", uri.into()), ("version", 2u32.into())])),
                    ("contentChanges", Json::List(vec![object([("text", text.into())])])),
                ]),
            );
        }

        pub fn cursor(&mut self, uri: &str, line: u32) {
            self.notify_and_wait("lohk/cursor", object([("uri", uri.into()), ("line", line.into())]));
        }

        /// The last notification of a kind for a script.
        pub fn last(&self, method: &str, uri: &str) -> Json {
            self.notifications
                .iter()
                .rev()
                .find(|message| {
                    message.get("method").text() == Some(method) && message.at(&["params", "uri"]).text() == Some(uri)
                })
                .map_or(Json::Null, |message| message.get("params").clone())
        }

        /// The marks shown for a script: each one's line and message.
        pub fn marks(&self, uri: &str) -> Vec<(u32, String)> {
            self.last("textDocument/publishDiagnostics", uri)
                .get("diagnostics")
                .list()
                .iter()
                .map(|mark| {
                    assert_eq!(mark.get("severity").count(), Some(1), "every mark is an error (D206)");
                    (
                        mark.at(&["range", "start", "line"]).count().unwrap_or(99),
                        mark.get("message").text().unwrap_or("").to_owned(),
                    )
                })
                .collect()
        }

        pub fn at(&mut self, method: &str, uri: &str, line: u32, character: u32) -> Json {
            self.request(
                method,
                object([
                    ("textDocument", object([("uri", uri.into())])),
                    ("position", object([("line", line.into()), ("character", character.into())])),
                ]),
            )
        }
    }

    impl Drop for Editor {
        fn drop(&mut self) {
            let _ = self.request("shutdown", Json::Null);
            self.notify("exit", Json::Null);
            let _ = self.child.wait();
        }
    }

    /// A folder of its own for a test's files.
    pub fn folder(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("lohk-lsp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        let _ = std::fs::create_dir_all(&path);
        path
    }

    pub fn write(path: &Path, text: &str) -> String {
        let _ = std::fs::write(path, text);
        uri_of(path)
    }
}

use editor::{Editor, folder, write};

const GAME: &str = "scripts {\"enemies/*.lohk\"}\n\n/// A person in the world.\nrecord Character\n    name : Text\n    hp : Int\nend\n\n/// Moves a character, stopping at walls.\nproc move(who : Character, by : Int) ! {blocked}\n    labels {by as by}\nend\n\n/// Waits for a while.\nproc wait(time : Int)\n    labels {time as secs}\n    pauses\nend\n\nproc nearest -> Character\nend\n\nkinds.proc say\n    say(text : Text)\n    end\n    say.loudly(text : Text)\n    end\nend\n";

// trace: D196, D206. A refusal is marked as you type, as an error, with its fix one click away.
#[test]
fn d196_refusals_show_as_you_type_with_their_fix_one_click_away() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/plain.lohk";
    editor.open(uri, "mut tries <- 0\ntries <- _ + 1\nshow_msg(\"{tries}\")\n");
    assert!(editor.marks(uri).is_empty(), "{:?}", editor.marks(uri));
    editor.change(uri, "mut tries <- 0\ntires <- tries + 1\nshow_msg(\"{tries}\")\n");
    let marks = editor.marks(uri);
    assert!(
        marks.iter().any(|(line, message)| *line == 1 && message.contains("there's no variable `tires` to change")),
        "{marks:?}"
    );
    // trace: D237. The fix is a code action that replaces the line.
    editor.change(uri, "mut tries <- 0\ntries = 4\nshow_msg(\"{tries}\")\n");
    let diagnostics = editor.last("textDocument/publishDiagnostics", uri).get("diagnostics").clone();
    let actions = editor.request(
        "textDocument/codeAction",
        object([
            ("textDocument", object([("uri", uri.into())])),
            (
                "range",
                object([
                    ("start", object([("line", 1u32.into()), ("character", 0u32.into())])),
                    ("end", object([("line", 1u32.into()), ("character", 0u32.into())])),
                ]),
            ),
            ("context", object([("diagnostics", diagnostics)])),
        ]),
    );
    let fixed = actions
        .list()
        .iter()
        .find(|action| {
            action.get("kind").text() == Some("quickfix") && action.get("title").text().unwrap_or("").contains("tries")
        })
        .map(|action| {
            action
                .at(&["edit", "changes"])
                .get(uri)
                .list()
                .first()
                .map_or(String::new(), |edit| edit.get("newText").text().unwrap_or("").to_owned())
        });
    assert_eq!(fixed.as_deref(), Some("tries <- 4"));
}

// trace: D196. Spacing is never marked on the line being typed; leaving the line puts it right.
#[test]
fn d196_spacing_is_put_right_when_the_cursor_leaves_the_line() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/spacing.lohk";
    editor.open(uri, "a = 1\nb = a+2\nshow_msg(\"{b}\")\n");
    editor.cursor(uri, 1);
    assert!(editor.marks(uri).is_empty(), "spacing is marked on the line being typed: {:?}", editor.marks(uri));
    editor.cursor(uri, 2);
    let edit = editor.edits.last().cloned().unwrap_or_default();
    let new_text = edit
        .at(&["edit", "changes"])
        .get(uri)
        .list()
        .first()
        .map_or("", |change| change.get("newText").text().unwrap_or(""));
    assert_eq!(new_text, "b = a + 2");
    // A later line's other refusals are still found while a line's spacing is wrong.
    editor.change(uri, "a = 1\nb = a+2\nc = 3\n");
    editor.cursor(uri, 1);
    let marks = editor.marks(uri);
    assert!(marks.iter().any(|(line, message)| *line == 2 && message.contains("`c` is never used")), "{marks:?}");
}

// trace: D271. The comma left out between two items is added as the line after it is typed.
#[test]
fn d271_a_comma_left_out_is_added_as_the_next_line_is_typed() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/commas.lohk";
    editor.open(uri, "loot = {\n    \"Gem\" // rare\n    \n}\nshow_msg(\"{loot}\")\n");
    editor.cursor(uri, 2);
    editor.change(uri, "loot = {\n    \"Gem\" // rare\n    k\n}\nshow_msg(\"{loot}\")\n");
    let [edit] = editor.edits.as_slice() else { panic!("one edit, not {}", editor.edits.len()) };
    let changes = edit.at(&["edit", "changes", uri]);
    let change = changes.list().first().cloned().unwrap_or(Json::Null);
    assert_eq!(change.get("newText").text(), Some(","));
    let place =
        |end: &str| (change.at(&["range", end, "line"]).count(), change.at(&["range", end, "character"]).count());
    assert_eq!((place("start"), place("end")), ((Some(1), Some(9)), (Some(1), Some(9))));
    // One left out elsewhere is only marked, with the comma as its fix.
    editor.change(uri, "loot = {\n    \"Gem\",\n    \"Key\"\n    \"Map\"\n}\nshow_msg(\"{loot}\")\n");
    assert_eq!(editor.edits.len(), 1);
    assert_eq!(editor.marks(uri).iter().map(|(line, _)| *line).collect::<Vec<_>>(), [2]);
}

// trace: D206, D207. A name not used yet is marked once the cursor leaves its block, or its line at the top level.
#[test]
fn d206_d207_an_unused_name_is_marked_once_the_cursor_leaves_its_block() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/unused.lohk";
    editor.open(
        uri,
        "proc heal(amount : Int) -> Int\n    bonus = 5\n    return amount\nend\n\nlater = heal(1)\nshow_msg(\"{later}\")\n",
    );
    editor.cursor(uri, 2);
    assert!(editor.marks(uri).iter().all(|(_, message)| !message.contains("bonus")), "{:?}", editor.marks(uri));
    editor.cursor(uri, 5);
    assert!(editor.marks(uri).iter().any(|(line, message)| *line == 1 && message.contains("`bonus` is never used")));
    // trace: D207
    editor.change(uri, "spare = 5\nshow_msg(\"hi\")\n");
    editor.cursor(uri, 0);
    assert!(editor.marks(uri).is_empty(), "{:?}", editor.marks(uri));
    editor.cursor(uri, 1);
    assert!(editor.marks(uri).iter().any(|(line, message)| *line == 0 && message.contains("`spare` is never used")));
}

// trace: D194. Suggestions: what fits first, nothing left out; members after a `.`; labels inside a call.
#[test]
fn d194_suggestions_put_what_fits_first_and_hide_nothing() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/suggest.lohk";
    let text = "hp = 10\nname = \"Mia\"\nmut total <- 0\ntotal <- \nshow_msg.\nx = rand(\n";
    editor.open(uri, text);
    let suggestions = editor.at("textDocument/completion", uri, 3, 8);
    let mut items: Vec<(String, String)> = suggestions
        .list()
        .iter()
        .map(|item| {
            (item.get("sortText").text().unwrap_or("").to_owned(), item.get("label").text().unwrap_or("").to_owned())
        })
        .collect();
    items.sort();
    let labels: Vec<&str> = items.iter().map(|(_, label)| label.as_str()).collect();
    let hp = labels.iter().position(|label| *label == "hp");
    let name = labels.iter().position(|label| *label == "name");
    assert!(hp.is_some() && name.is_some() && hp < name, "{labels:?}");
    // A value goes here: what gives one, and never what gives nothing, as `show_msg`, which a run refuses (D70).
    assert!(labels.contains(&"sqrt") && !labels.contains(&"show_msg"), "{labels:?}");
    let narrowings = editor.at("textDocument/completion", uri, 4, 9);
    assert!(
        narrowings.list().iter().any(|item| item.get("label").text() == Some("same_line")),
        "{}",
        narrowings.write()
    );
    let labels_in_call = editor.at("textDocument/completion", uri, 5, 13);
    assert!(
        labels_in_call.list().iter().any(|item| item.get("label").text() == Some("from:")),
        "{}",
        labels_in_call.write()
    );
}

// trace: D189, D192, D195, D200, D201. A game's description: its doors are checked, hovered, gone to and kept from
// renames, and the scripts it covers know it.
#[test]
fn d189_to_d201_a_description_gives_the_editor_the_game_doors() {
    let root = folder("game");
    let _ = std::fs::create_dir_all(root.join("enemies"));
    let description = root.join("game.d.lohk");
    write(&description, GAME);
    let text = "me = nearest()\nproc patrol\n    move(me, by: 3) ?? ignore\n    wait(secs: 2)\n    say.loudly(\"{me'hp}\")\nend\n";
    let uri = write(&root.join("enemies/goblin.lohk"), text);
    let mut editor = Editor::start();
    editor.open(&uri, text);
    assert!(editor.marks(&uri).is_empty(), "{:?}", editor.marks(&uri));
    let status = editor.last("lohk/status", &uri);
    assert!(status.get("text").text().unwrap_or("").contains("game.d.lohk"), "{}", status.write());
    // trace: D200
    let info = editor.request("lohk/scriptInfo", object([("uri", uri.clone().into())]));
    assert!(info.get("description").text().unwrap_or("").ends_with("game.d.lohk"));
    // trace: D195. A door's line from the description, and its note.
    let hover = editor.at("textDocument/hover", &uri, 2, 5);
    let shown = hover.at(&["contents", "value"]).text().unwrap_or("").to_owned();
    assert!(
        shown.contains("proc move(who : Character, by : Int) ! {blocked}") && shown.contains("stopping at walls"),
        "{shown}"
    );
    let on_name =
        editor.at("textDocument/hover", &uri, 0, 0).at(&["contents", "value"]).text().unwrap_or("").to_owned();
    assert!(on_name.contains("me : Character"), "{on_name}");
    let on_field =
        editor.at("textDocument/hover", &uri, 4, 20).at(&["contents", "value"]).text().unwrap_or("").to_owned();
    assert!(on_field.contains("hp : Int") && on_field.contains("Character"), "{on_field}");
    // trace: D201. Going to a door's definition lands on its line in the description.
    let definition = editor.at("textDocument/definition", &uri, 3, 5);
    assert_eq!(definition.get("uri").text(), Some(uri_of(&description).as_str()));
    assert_eq!(definition.at(&["range", "start", "line"]).count(), Some(14));
    let references = editor.request(
        "textDocument/references",
        object([
            ("textDocument", object([("uri", uri.clone().into())])),
            ("position", object([("line", 0u32.into()), ("character", 0u32.into())])),
            ("context", object([("includeDeclaration", true.into())])),
        ]),
    );
    assert_eq!(references.list().len(), 3, "{}", references.write());
    // A door isn't the script's to rename.
    let refused = editor.request(
        "textDocument/rename",
        object([
            ("textDocument", object([("uri", uri.clone().into())])),
            ("position", object([("line", 3u32.into()), ("character", 5u32.into())])),
            ("newName", "pause".into()),
        ]),
    );
    assert!(refused.get("error").get("message").text().unwrap_or("").contains("host's doors"), "{}", refused.write());
    // trace: D52. The line calling a door that can pause is marked.
    let pauses = editor.last("lohk/pauses", &uri);
    assert_eq!(pauses.get("lines").list(), [Json::from(3u32)]);
    // A script no description covers is checked as `lohk run` runs it.
    let outside = write(&root.join("tool.lohk"), "show_msg(\"hi\")\n");
    editor.open(&outside, "show_msg(\"hi\")\n");
    assert!(editor.marks(&outside).is_empty());
    assert!(editor.last("lohk/status", &outside).get("text").text().unwrap_or("").contains("lohk run"));
    let _ = std::fs::remove_dir_all(&root);
}

// trace: D192. Two descriptions covering one script are the host's mistake, and the editor says so.
#[test]
fn d192_two_descriptions_for_one_script_are_named() {
    let root = folder("twice");
    write(&root.join("a.d.lohk"), "scripts {\"*.lohk\"}\nproc hop\nend\n");
    write(&root.join("b.d.lohk"), "scripts {\"main.lohk\"}\nproc skip\nend\n");
    let uri = write(&root.join("main.lohk"), "hop()\n");
    let mut editor = Editor::start();
    editor.open(&uri, "hop()\n");
    let status = editor.last("lohk/status", &uri).get("text").text().unwrap_or("").to_owned();
    assert!(
        status.contains("a.d.lohk") && status.contains("b.d.lohk") && status.contains("host's mistake"),
        "{status}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// trace: D201. Renaming changes every use, and a rename Lohk would refuse isn't made.
#[test]
fn d201_renaming_changes_every_use_and_refuses_a_clash() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/rename.lohk";
    editor.open(uri, "hp = 10\nmaxed = hp + 1\nshow_msg(\"{hp} {maxed}\")\n");
    let rename = |editor: &mut Editor, name: &str| {
        editor.request(
            "textDocument/rename",
            object([
                ("textDocument", object([("uri", uri.into())])),
                ("position", object([("line", 0u32.into()), ("character", 0u32.into())])),
                ("newName", name.into()),
            ]),
        )
    };
    let renamed = rename(&mut editor, "health");
    assert_eq!(renamed.at(&["changes"]).get(uri).list().len(), 3, "{}", renamed.write());
    let clash = rename(&mut editor, "maxed");
    assert!(clash.get("error").get("message").text().unwrap_or("").contains("would be refused"), "{}", clash.write());
    let misspelt = rename(&mut editor, "Health");
    assert!(!misspelt.get("error").is_null(), "{}", misspelt.write());
}

// trace: D7. Variables, procedures, narrowings, methods and doors are each their own kind of code.
#[test]
fn d7_each_kind_of_name_is_its_own_kind_of_code() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/colour.lohk";
    let text = "record Spot\n    x : Int\n\n    proc nudged(spot : Spot) -> Int\n        return spot'x + 1\n    end\nend\n\nproc twice(n : Int) -> Int\n    return n * 2\nend\n\nmut here <- Spot{x: 1}\nhere <- Spot{x: twice(here |> nudged)}\nshow_msg.same_line(\"{here'x}\")\nunused roll = rand(from: 1, to: 6)\n";
    editor.open(uri, text);
    let legend = [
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
    let data: Vec<u32> = editor
        .request("textDocument/semanticTokens/full", object([("textDocument", object([("uri", uri.into())]))]))
        .get("data")
        .list()
        .iter()
        .filter_map(Json::count)
        .collect();
    let kinds: Vec<&str> = data
        .chunks(5)
        .filter_map(|token| token.get(3))
        .filter_map(|kind| legend.get(*kind as usize).copied())
        .collect();
    for kind in [
        "keyword",
        "variable",
        "parameter",
        "function",
        "method",
        "narrowing",
        "door",
        "type",
        "property",
        "number",
        "string",
    ] {
        assert!(kinds.contains(&kind), "no `{kind}` in {kinds:?}");
    }
}

// trace: D208. Type notes and block notes are written by the editor when its settings say, off by default.
#[test]
fn d208_notes_are_written_when_the_settings_say() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/notes.lohk";
    let text = "stock = {\"potion\": 3}\npotions = stock[key: \"potion\"] ?? 0\nhp = 10\nif potions > hp\n    show_msg(\"many\")\nend\nshow_msg(\"done\")\n";
    editor.open(uri, text);
    editor.cursor(uri, 1);
    editor.cursor(uri, 2);
    assert!(editor.edits.is_empty(), "notes are written with the settings off");
    editor.notify_and_wait(
        "workspace/didChangeConfiguration",
        object([(
            "settings",
            object([("lohk", object([("typeNotes", "whereNotObvious".into()), ("blockNotes", true.into())]))]),
        )]),
    );
    editor.cursor(uri, 1);
    editor.cursor(uri, 2);
    let written = |editor: &Editor| {
        editor.edits.last().map_or(String::new(), |edit| {
            edit.at(&["edit", "changes"])
                .get(uri)
                .list()
                .first()
                .map_or(String::new(), |change| change.get("newText").text().unwrap_or("").to_owned())
        })
    };
    assert_eq!(written(&editor), "potions = stock[key: \"potion\"] ?? 0 \\\\ Int");
    let count = editor.edits.len();
    editor.cursor(uri, 3);
    assert_eq!(editor.edits.len(), count, "`hp = 10` shows its type, so it gets no note");
    editor.cursor(uri, 5);
    editor.cursor(uri, 6);
    assert_eq!(written(&editor), "end \\\\ if");
    // Hovering over an `end` says what it closes.
    let on_end = editor.at("textDocument/hover", uri, 5, 1).at(&["contents", "value"]).text().unwrap_or("").to_owned();
    assert!(on_end.contains("closes `if`"), "{on_end}");
    // Whatever the settings, a note is one click away.
    let actions = editor.request(
        "textDocument/codeAction",
        object([
            ("textDocument", object([("uri", uri.into())])),
            (
                "range",
                object([
                    ("start", object([("line", 2u32.into()), ("character", 0u32.into())])),
                    ("end", object([("line", 2u32.into()), ("character", 0u32.into())])),
                ]),
            ),
            ("context", object([("diagnostics", Json::List(Vec::new()))])),
        ]),
    );
    assert!(
        actions.list().iter().any(|action| action.get("title").text().unwrap_or("").contains("\\\\ Int")),
        "{}",
        actions.write()
    );
}

// trace: D196. The indent after Enter and the space after `//` are put in as they're typed.
#[test]
fn d196_certain_spaces_go_in_as_you_type() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/typing.lohk";
    editor.open(uri, "if true\n\nx = 1 //\n");
    let indent = editor.request(
        "textDocument/onTypeFormatting",
        object([
            ("textDocument", object([("uri", uri.into())])),
            ("position", object([("line", 1u32.into()), ("character", 0u32.into())])),
            ("ch", "\n".into()),
            ("options", object([])),
        ]),
    );
    assert_eq!(
        indent.list().first().map(|edit| edit.get("newText").text().unwrap_or("").to_owned()),
        Some("    ".to_owned())
    );
    let comment = editor.request(
        "textDocument/onTypeFormatting",
        object([
            ("textDocument", object([("uri", uri.into())])),
            ("position", object([("line", 2u32.into()), ("character", 12u32.into())])),
            ("ch", "/".into()),
            ("options", object([])),
        ]),
    );
    assert_eq!(
        comment.list().first().map(|edit| edit.get("newText").text().unwrap_or("").to_owned()),
        Some(" ".to_owned())
    );
}

// trace: D199. A host's own editor builds the server in and hands it its doors, with no `.d.lohk` file.
#[test]
fn d199_a_host_hands_its_doors_to_the_server_directly() -> Result<(), lohk::Message> {
    let mut doors = lohk::Doors::new();
    doors.add("jump", |_height: i64| {})?.labels(["height"])?.note("Jumps.")?;
    let mut server = lohk_language_server::Server::with_doors(&doors);
    let opened = object([
        ("jsonrpc", "2.0".into()),
        ("method", "textDocument/didOpen".into()),
        (
            "params",
            object([(
                "textDocument",
                object([("uri", "file:///game/a.lohk".into()), ("text", "jump(height: 2)\nshow_msg(\"x\")\n".into())]),
            )]),
        ),
    ]);
    let replies = server.handle(&opened);
    let marks = replies
        .iter()
        .find(|reply| reply.get("method").text() == Some("textDocument/publishDiagnostics"))
        .map(|reply| reply.at(&["params", "diagnostics"]).list().to_vec())
        .unwrap_or_default();
    assert_eq!(marks.len(), 1, "{marks:?}");
    assert!(marks.first().and_then(|mark| mark.get("message").text()).unwrap_or("").contains("show_msg"));
    Ok(())
}

// trace: D216. With the editor's setting for Unio's colours under Solarized on, every piece of Lohk's code is marked
// `unio`, which the extension's defaults for those two themes colour, and the editor is asked to colour again when it
// changes; off, nothing is marked, and Solarized's own colours stay.
#[test]
fn d216_unio_colours_under_solarized_follow_the_setting() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/solarized.lohk";
    editor.open(uri, "proc twice(n : Int) -> Int\n    return n * 2\nend\n\nshow_msg(\"{twice(4)}\")\n");
    let unio = 1 << 2;
    let marked = |editor: &mut Editor| -> Vec<bool> {
        let data: Vec<u32> = editor
            .request("textDocument/semanticTokens/full", object([("textDocument", object([("uri", uri.into())]))]))
            .get("data")
            .list()
            .iter()
            .filter_map(Json::count)
            .collect();
        data.chunks(5).filter_map(|token| token.get(4)).map(|modifiers| modifiers & unio != 0).collect()
    };
    let setting = |on: bool| object([("settings", object([("lohk", object([("unioColours", on.into())]))]))]);
    let before = marked(&mut editor);
    assert!(!before.is_empty() && before.iter().all(|marked| !marked), "off unless the editor says");
    editor.notify_and_wait("workspace/didChangeConfiguration", setting(true));
    assert!(
        editor
            .notifications
            .iter()
            .any(|message| message.get("method").text() == Some("workspace/semanticTokens/refresh")),
        "the editor is asked to colour again"
    );
    assert!(marked(&mut editor).iter().all(|marked| *marked));
    editor.notify_and_wait("workspace/didChangeConfiguration", setting(false));
    assert!(marked(&mut editor).iter().all(|marked| !marked));
}

// trace: D7, D262. A type is coloured as a type, and a name as a name.
#[test]
fn d262_a_type_is_coloured_as_a_type() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/coloured.lohk";
    editor.open(uri, "proc heal(hp : Int, names : List<Text>) -> Int\n    return hp + names'len\nend\nmut hp_now <- 1\nhp_now <- _ + 1\nshow_msg(\"{hp_now}\")\n");
    let data: Vec<u32> = editor
        .request("textDocument/semanticTokens/full", object([("textDocument", object([("uri", uri.into())]))]))
        .get("data")
        .list()
        .iter()
        .filter_map(Json::count)
        .collect();
    let (mut line, mut start) = (0, 0);
    let mut kinds = Vec::new();
    for token in data.chunks(5) {
        let [delta_line, delta_start, length, kind, _] = token else { continue };
        if *delta_line > 0 {
            start = 0;
        }
        line += delta_line;
        start += delta_start;
        kinds.push(((line, start), *length, *kind));
    }
    let at = |place: (u32, u32)| kinds.iter().find(|(at, _, _)| *at == place).map(|(_, length, kind)| (*length, *kind));
    // `proc heal(hp : Int, names : List<Text>) -> Int`
    let (variable, type_kind) = (1, 7);
    for (start, length) in [(15, 3), (28, 4), (33, 4), (43, 3)] {
        assert_eq!(at((0, start)), Some((length, type_kind)), "{kinds:?}");
    }
    assert_eq!(at((4, 10)), Some((1, variable)), "{kinds:?}");
}

// trace: D194, D262. Where a type is written, the dropdown has types, not values: after a parameter's ` : `, inside
// `< >` and after `as`; a comparison's `<` and a record's values stay values.
#[test]
fn d194_a_type_place_suggests_types() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/types.lohk";
    let text = "record Enemy\n    hp : Int\nend\n\nproc greet(name : Text) \nproc hurt(by : )\nproc swap(who : Maybe<>)\nunused n = 3 as \nif 3 < \ngoblin = Enemy{hp: \n";
    editor.open(uri, text);
    let labels = |editor: &mut Editor, line: u32, character: u32| -> Vec<String> {
        editor
            .at("textDocument/completion", uri, line, character)
            .list()
            .iter()
            .filter_map(|item| item.get("label").text().map(str::to_owned))
            .collect()
    };
    // After a parameter's ` : `, inside `< >`, and after `as`.
    for (line, character) in [(5, 15), (6, 22), (7, 16)] {
        let found = labels(&mut editor, line, character);
        assert!(found.contains(&"Int".to_owned()) && found.contains(&"Enemy".to_owned()), "{line}: {found:?}");
        assert!(!found.contains(&"acos".to_owned()), "values where a type goes, line {line}: {found:?}");
    }
    for (line, character) in [(8, 7), (9, 19)] {
        let found = labels(&mut editor, line, character);
        assert!(found.contains(&"acos".to_owned()), "a value's place, line {line}: {found:?}");
    }
}

// trace: D102, D20. Enter after a line that opens a block writes the block's `end` under it, unless it has one.
#[test]
fn d102_an_opened_block_gets_its_end() {
    let mut editor = Editor::start();
    let enter = |editor: &mut Editor, uri: &str, line: u32| -> String {
        let edits = editor.request(
            "textDocument/onTypeFormatting",
            object([
                ("textDocument", object([("uri", uri.into())])),
                ("position", object([("line", line.into()), ("character", 0u32.into())])),
                ("ch", "\n".into()),
                ("options", object([])),
            ]),
        );
        edits.list().iter().filter_map(|edit| edit.get("newText").text()).collect()
    };
    let cases = [
        ("open.lohk", "proc greet(name : Text)\n\nshow_msg(\"hi\")\n", 1, true),
        ("at_end.lohk", "if true\n", 1, true),
        ("closed.lohk", "proc greet(name : Text)\n\n    show_msg(name)\nend\n", 1, false),
        ("with_else.lohk", "if true\n\nelse\n    show_msg(\"no\")\nend\n", 1, false),
        ("nested.lohk", "proc go\n    while true\n\nend\n", 2, true),
        ("carry_on.lohk", "if true\n    show_msg(\"yes\")\nelse\n\nend\n", 3, false),
    ];
    for (name, text, line, wanted) in cases {
        let uri = format!("file:///tmp/lohk-lsp-unsaved/{name}");
        editor.open(&uri, text);
        let written = enter(&mut editor, &uri, line);
        assert_eq!(written.contains("end"), wanted, "{name}: {written:?}");
    }
}

// trace: D60. A procedure, door or built-in picked from the dropdown comes with its `()`, the cursor inside when it
// takes values; `len`, which is read, comes without.
#[test]
fn d60_a_call_picked_from_the_dropdown_has_its_brackets() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/brackets.lohk";
    editor.open(uri, "proc tick\n    show_msg(\"tick\")\nend\n\nbag = {\"a\"}\nsho\nbag'\ntic\nbag |> \n");
    let insert = |editor: &mut Editor, line: u32, character: u32, label: &str| -> String {
        editor
            .at("textDocument/completion", uri, line, character)
            .list()
            .iter()
            .find(|item| item.get("label").text() == Some(label))
            .map(|item| item.get("insertText").text().unwrap_or("").to_owned())
            .unwrap_or_default()
    };
    assert_eq!(insert(&mut editor, 5, 3, "show_msg"), "show_msg($0)");
    assert_eq!(insert(&mut editor, 7, 3, "tick"), "tick()$0");
    // trace: D233. A method comes after `|>`, with its `( )` for what it takes beyond the value on the left.
    assert_eq!(insert(&mut editor, 8, 7, "add"), "add($0)");
    assert_eq!(insert(&mut editor, 6, 4, "len"), "");
}

/// The script every place below is typed into: a record with a method, a `one_of`, names, and a procedure with a label.
const PLACES: &str = "record Enemy\n    name : Text\n    hp : Int\n\n    proc is_alive(enemy : Enemy) -> Bool\n        return enemy'hp > 0\n    end\nend\n\none_of Mood\n    calm\n    angry{level : Int}\nend\n\nmut gold <- 10\nbag = {\"sword\"}\ngoblin = Enemy{name: \"Goblin\", hp: 30}\n\nproc heal(target : Enemy, amount : Int) -> Int\n    labels {amount as by}\n    return target'hp + amount\nend\n\n";

/// The suggestions where the last `|` on its line is in `typed`, typed after [`PLACES`] as a person types it, each label in the order
/// shown: what fits first.
fn suggested(editor: &mut Editor, typed: &str) -> Vec<String> {
    let text = format!("{PLACES}{typed}\n");
    // The last `|` on its line, so a `|>` before it isn't taken for the cursor.
    let (line, character) = text
        .lines()
        .enumerate()
        .find_map(|(line, written)| written.rfind('|').map(|at| (line, at)))
        .unwrap_or_default();
    let uri = "file:///tmp/lohk-lsp-unsaved/places.lohk";
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    if let Some(written) = lines.get_mut(line) {
        written.remove(character);
    }
    editor.open(uri, &lines.join("\n"));
    let found = editor.at(
        "textDocument/completion",
        uri,
        u32::try_from(line).unwrap_or(0),
        u32::try_from(character).unwrap_or(0),
    );
    let mut items: Vec<(String, String)> = found
        .list()
        .iter()
        .map(|item| {
            (item.get("sortText").text().unwrap_or("").to_owned(), item.get("label").text().unwrap_or("").to_owned())
        })
        .collect();
    items.sort();
    items.into_iter().map(|(_, label)| label).collect()
}

fn has(found: &[String], wanted: &[&str], not: &[&str], place: &str) {
    for label in wanted {
        assert!(found.iter().any(|found| found == label), "{place}: no `{label}` in {found:?}");
    }
    for label in not {
        assert!(!found.iter().any(|found| found == label), "{place}: `{label}` offered in {found:?}");
    }
}

fn before(found: &[String], first: &str, then: &str, place: &str) {
    let at = |label: &str| found.iter().position(|found| found == label);
    assert!(at(first).is_some() && at(first) < at(then), "{place}: `{first}` isn't before `{then}` in {found:?}");
}

// trace: D194, D209, D12, D28, D37, D41, D70. Every place a script is typed, half written as a person types it,
// suggests what a run accepts there, worked out by the parser and checker, and nothing it would refuse.
#[test]
fn d194_suggestions_know_where_the_cursor_is() {
    let mut editor = Editor::start();
    let places = &mut editor;
    // After a value's `'`: its fields and facts, and nothing of another type; never a method (D233).
    has(
        &suggested(places, "unused alive = goblin'|"),
        &["name", "hp"],
        &["len", "add", "gold", "is_alive"],
        "record's part",
    );
    has(&suggested(places, "unused n = bag'|"), &["len"], &["name", "hp", "has", "add"], "list's part");
    // trace: D233. After a value and `|>`: its methods first, Lohk's own included.
    let piped = suggested(places, "unused alive = goblin |> |");
    has(&piped, &["is_alive"], &["name", "hp", "len"], "record's |>");
    before(&piped, "is_alive", "show_msg", "a method before what isn't one");
    has(&suggested(places, "bag |> |"), &["add", "remove"], &["has", "len", "name"], "list's |>");
    // After a door's or a built-in's word and `.`: its narrowings.
    has(&suggested(places, "show_msg.|"), &["same_line"], &["gold", "len"], "door's .");
    // Inside a call: values of the type that argument wants first; after a label, values for that label.
    let call = suggested(places, "unused healed = heal(|");
    before(&call, "goblin", "gold", "first argument, an Enemy");
    has(&call, &["goblin", "Enemy"], &["show_msg", "true"], "first argument");
    let label = suggested(places, "unused healed = heal(goblin, by: |");
    before(&label, "gold", "goblin", "after `by:`, an Int");
    has(&label, &["gold", "sqrt"], &["show_msg", "true", "by:"], "after a label");
    has(&suggested(places, "unused healed = heal(goblin, |"), &["by:"], &["show_msg"], "the next argument");
    // Half typed: the word being typed narrows nothing here; the editor narrows the list by it.
    has(&suggested(places, "unused healed = heal(gob|"), &["goblin"], &["show_msg"], "half a name");
    // After `case`: the cases not handled yet.
    has(
        &suggested(places, "mood = Mood.calm\nmatch mood\n    case calm\n    case |"),
        &["angry"],
        &["calm", "gold"],
        "after `case`",
    );
    has(&suggested(places, "unused m = Mood.|"), &["calm", "angry"], &["gold"], "a one_of's cases");
    // Inside a record's brackets: its fields not given yet.
    has(&suggested(places, "unused orc = Enemy{name: \"Orc\", |"), &["hp:"], &["name:", "gold"], "a record's fields");
    // Where a type goes: types only (D262).
    has(
        &suggested(places, "proc tally(count : |"),
        &["Int", "Enemy", "Mood"],
        &["gold", "show_msg"],
        "a parameter's type",
    );
    has(&suggested(places, "proc tally(who : Maybe<|"), &["Int", "Enemy"], &["gold"], "inside a type's < >");
    has(
        &suggested(places, "unused n = goblin'name'len.|"),
        &["bytes", "ucp", "egc"],
        &["gold", "hp"],
        "a text's length",
    );
    has(&suggested(places, "unused n = goblin.|"), &[], &["name", "hp"], "a value's dot, which reads nothing");
    has(&suggested(places, "unused n = gold as |"), &["Text", "BinRat"], &["gold"], "after `as`");
    // At a line's start: what can start a line in that block, keywords only where they're allowed.
    has(
        &suggested(places, "|"),
        &["proc", "record", "if", "mut", "gold", "show_msg"],
        &["return", "break", "end", "bag", "sqrt", "instead"],
        "the top level's start",
    );
    has(
        &suggested(places, "proc loop_forever\n    while true\n        |\n    end\nend"),
        &["break", "return", "if", "gold"],
        &["proc", "record", "end"],
        "a loop's start, in a procedure",
    );
    has(
        &suggested(places, "if gold > 3\n    show_msg(\"rich\")\n|"),
        &["end", "elif", "else"],
        &["gold", "mut"],
        "an `if`'s depth",
    );
    // Inside text: only within its braces, and only names, with their fields and facts.
    has(&suggested(places, "show_msg(\"{gol|"), &["gold", "goblin", "newln"], &["show_msg", "sqrt", "true"], "braces");
    has(&suggested(places, "show_msg(\"{goblin'|"), &["name", "hp"], &["is_alive"], "a name's fields in braces");
    has(&suggested(places, "show_msg(\"hello |"), &[], &["gold", "show_msg"], "plain text");
    // Inside a comment: nothing.
    assert!(suggested(places, "// a note about gol|").is_empty(), "a comment");
    // Where an `Int` goes, a `Bool` written out never is.
    has(&suggested(places, "gold <- |"), &["gold", "sqrt"], &["true", "false", "show_msg"], "an Int's place");
}

fn request_for(editor: &mut Editor, method: &str, uri: &str) -> Json {
    editor.request(
        method,
        object([
            ("textDocument", object([("uri", uri.into())])),
            ("options", object([("tabSize", 4u32.into()), ("insertSpaces", true.into())])),
        ]),
    )
}

// trace: D7. The outline: procedures, records and `one_of`s with their fields, methods and cases inside, and the top
// level's names, each running from its first line to its `end`.
#[test]
fn d7_the_outline_shows_what_a_script_declares() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/outline.lohk";
    editor.open(uri, PLACES);
    let symbols = request_for(&mut editor, "textDocument/documentSymbol", uri);
    let named = |name: &str| symbols.list().iter().find(|symbol| symbol.get("name").text() == Some(name)).cloned();
    let children = |symbol: &Json| -> Vec<String> {
        symbol.get("children").list().iter().filter_map(|child| child.get("name").text().map(str::to_owned)).collect()
    };
    let enemy = named("Enemy").unwrap_or(Json::Null);
    assert_eq!(children(&enemy), ["name", "hp", "is_alive"], "{}", symbols.write());
    assert_eq!(enemy.at(&["range", "start", "line"]).count(), Some(0));
    assert_eq!(enemy.at(&["range", "end", "line"]).count(), Some(7), "the record's `end`");
    assert_eq!(children(&named("Mood").unwrap_or(Json::Null)), ["calm", "angry"]);
    let heal = named("heal").unwrap_or(Json::Null);
    assert_eq!(
        (heal.at(&["range", "start", "line"]).count(), heal.at(&["range", "end", "line"]).count()),
        (Some(18), Some(21))
    );
    assert!(named("gold").is_some() && named("goblin").is_some(), "{}", symbols.write());
    assert!(named("target").is_none(), "a parameter isn't the script's own declaration");
}

// trace: D20. Folding: each block from its first line to the line before its `end`, and a run of comment lines.
#[test]
fn d20_blocks_and_comment_runs_fold() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/folding.lohk";
    editor.open(
        uri,
        "// one\n// two\nproc tally(n : Int) -> Int\n    if n > 2\n        return n\n    end\n    return 0\nend\n",
    );
    let folds: Vec<(u32, u32)> = request_for(&mut editor, "textDocument/foldingRange", uri)
        .list()
        .iter()
        .map(|fold| (fold.get("startLine").count().unwrap_or(99), fold.get("endLine").count().unwrap_or(99)))
        .collect();
    for wanted in [(0, 1), (2, 6), (3, 4)] {
        assert!(folds.contains(&wanted), "no fold {wanted:?} in {folds:?}");
    }
}

// trace: D201. Every use of the name under the cursor is picked out, where it's made marked as written.
#[test]
fn d201_every_use_of_a_name_is_picked_out() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/uses.lohk";
    editor.open(uri, "mut gold <- 10\ngold <- gold + 5\nshow_msg(\"{gold}\")\n");
    let marks = editor.at("textDocument/documentHighlight", uri, 1, 9);
    let lines: Vec<u32> = marks.list().iter().filter_map(|mark| mark.at(&["range", "start", "line"]).count()).collect();
    assert!(lines.iter().filter(|line| **line == 1).count() == 2 && lines.contains(&0), "{}", marks.write());
    assert!(
        marks
            .list()
            .iter()
            .any(|mark| mark.at(&["range", "start", "line"]).count() == Some(0) && mark.get("kind").count() == Some(3)),
        "where it's made: {}",
        marks.write()
    );
}

// trace: D196. Formatting a whole file puts every line's spacing right at once.
#[test]
fn d196_formatting_puts_the_whole_file_right() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/format.lohk";
    // trace: D228, D262. A `:` before a type has a space on each side, and a `:` giving a value has no space before it.
    editor.open(uri, "total = 1+2\nshow_msg(\"{total}\" )\nproc heal(hp: Int, by : Int) -> Int\n    return hp + by\nend\nhealed = heal(total, by : 2)\nshow_msg(\"{healed}\")\n");
    let edits = request_for(&mut editor, "textDocument/formatting", uri);
    let fixed: Vec<(u32, String)> = edits
        .list()
        .iter()
        .map(|edit| {
            (
                edit.at(&["range", "start", "line"]).count().unwrap_or(99),
                edit.get("newText").text().unwrap_or("").to_owned(),
            )
        })
        .collect();
    assert!(fixed.contains(&(0, "total = 1 + 2".to_owned())), "{fixed:?}");
    assert!(fixed.contains(&(1, "show_msg(\"{total}\")".to_owned())), "{fixed:?}");
    assert!(fixed.contains(&(2, "proc heal(hp : Int, by : Int) -> Int".to_owned())), "{fixed:?}");
    assert!(fixed.contains(&(5, "healed = heal(total, by: 2)".to_owned())), "{fixed:?}");
}

// trace: D41, D195. While a call is typed, its first line shows with the parameter the cursor is at picked out.
#[test]
fn d41_a_calls_parameters_show_while_its_typed() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/signature.lohk";
    let mut shown = |typed: &str| -> (String, Option<u32>, String) {
        let text = format!("{PLACES}{typed}\n");
        let line = u32::try_from(text.lines().count() - 1).unwrap_or(0);
        let character = u32::try_from(typed.chars().count()).unwrap_or(0);
        editor.open(uri, &text);
        let help = editor.at("textDocument/signatureHelp", uri, line, character);
        let signature = help.get("signatures").list().first().cloned().unwrap_or(Json::Null);
        let active = help.get("activeParameter").count();
        let picked = active
            .and_then(|active| signature.get("parameters").list().get(active as usize).cloned())
            .map(|parameter| {
                let label = signature.get("label").text().unwrap_or("").to_owned();
                let range = parameter.get("label").list().iter().filter_map(Json::count).collect::<Vec<u32>>();
                let utf16: Vec<u16> = label.encode_utf16().collect();
                match range.as_slice() {
                    [start, end] => String::from_utf16_lossy(utf16.get(*start as usize..*end as usize).unwrap_or(&[])),
                    _ => String::new(),
                }
            })
            .unwrap_or_default();
        (signature.get("label").text().unwrap_or("").to_owned(), active, picked)
    };
    let (label, active, picked) = shown("unused h = heal(");
    assert_eq!(
        (label.as_str(), active, picked.as_str()),
        ("proc heal(target : Enemy, amount : Int) -> Int", Some(0), "target : Enemy")
    );
    let (_, active, picked) = shown("unused h = heal(goblin, by: ");
    assert_eq!((active, picked.as_str()), (Some(1), "amount : Int"));
    let (label, active, _) = shown("show_msg(");
    assert!(label.contains("show_msg") && active == Some(0), "{label} {active:?}");
}

// trace: D201. A name is found in every script of the workspace, a description aside.
#[test]
fn d201_a_name_is_found_in_every_script() {
    let root = folder("workspace-symbols");
    let _ = std::fs::create_dir_all(root.join("guards"));
    write(&root.join("guards").join("patrol.lohk"), "proc patrol(steps : Int)\n    show_msg(\"{steps}\")\nend\n");
    write(&root.join("records.lohk"), "record Guard\n    name : Text\nend\n");
    let mut editor = Editor::start_in(Some(&root));
    let found = |editor: &mut Editor, query: &str| -> Vec<(String, String)> {
        editor
            .request("workspace/symbol", object([("query", query.into())]))
            .list()
            .iter()
            .map(|symbol| {
                (
                    symbol.get("name").text().unwrap_or("").to_owned(),
                    symbol.at(&["location", "uri"]).text().unwrap_or("").rsplit('/').next().unwrap_or("").to_owned(),
                )
            })
            .collect()
    };
    assert!(found(&mut editor, "patr").contains(&("patrol".to_owned(), "patrol.lohk".to_owned())));
    let guards = found(&mut editor, "Guard");
    assert!(guards.contains(&("Guard".to_owned(), "records.lohk".to_owned())), "{guards:?}");
    assert!(!found(&mut editor, "zzz").iter().any(|(name, _)| name == "patrol"));
}

// trace: D225. Each argument lent to a `mut` parameter is sent for the editor to mark: a variable, a method's value
// before `|>`, and a part of a variable.
#[test]
fn d225_the_editor_marks_what_a_call_can_change() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/changes.lohk";
    let text = "record Enemy\n    hp : Int\n\n    proc take_damage(mut enemy : Enemy, amount : Int)\n        enemy'hp <- _ - amount\n    end\nend\n\nproc heal(mut target : Enemy, potion : Int)\n    labels {potion as with}\n    target'hp <- _ + potion\nend\n\nmut goblin <- Enemy{hp: 3}\nmut party <- {Enemy{hp: 4}}\nheal(goblin, with: 5)\ngoblin |> take_damage(1)\nparty[pos: 1] |> take_damage(2)\n";
    editor.open(uri, text);
    let changes = editor.last("lohk/changes", uri);
    let spots: Vec<(u32, u32, u32)> = changes
        .get("spots")
        .list()
        .iter()
        .map(|spot| {
            (
                spot.get("line").count().unwrap_or(99),
                spot.get("start").count().unwrap_or(99),
                spot.get("end").count().unwrap_or(99),
            )
        })
        .collect();
    assert_eq!(spots, [(15, 5, 11), (16, 0, 6), (17, 0, 13)], "{}", changes.write());
}

/// A game's scripts, in a folder and a folder in it, for the tests of a script in several files.
fn game(name: &str) -> (Editor, std::path::PathBuf) {
    let root = folder(name);
    let _ = std::fs::create_dir_all(root.join("mobs"));
    write(
        &root.join("mobs").join("goblin.lohk"),
        "uses {base{bonus}}\n\n/// A small green one.\nrecord Goblin\n    hp : Int\n\n    proc heal(mut goblin : Goblin)\n        goblin'hp <- _ + bonus\n    end\nend\n\nproc make(hp : Int) -> Goblin\n    return Goblin{hp: hp}\nend\n\npriv secret = 3\nmut total <- secret\n\nproc count\n    total <- _ + 1\nend\n",
    );
    write(&root.join("base.lohk"), "bonus = 2\n");
    (Editor::start_in(Some(&root)), root)
}

const PLAY: &str = "uses {mobs{goblin{Goblin, make as make_goblin, total}}}\n\nmut gob <- make_goblin(30)\ngob |> heal()\nspare = Goblin{hp: total}\nshow_msg(\"{gob'hp} {spare'hp}\")\n";

/// Where an LSP location is: its file's name, and its line and first character.
fn placed(location: &Json) -> (String, u32, u32) {
    let uri = location.get("uri").text().unwrap_or("");
    (
        uri.rsplit('/').next().unwrap_or("").to_owned(),
        location.at(&["range", "start", "line"]).count().unwrap_or(99),
        location.at(&["range", "start", "character"]).count().unwrap_or(99),
    )
}

// trace: D276, D277, D281, D201. What a script takes out of others is known in it: checked, gone to, and shown on hover.
#[test]
fn d277_the_editor_follows_a_name_into_the_file_that_makes_it() {
    let (mut editor, root) = game("files-go");
    let play = write(&root.join("play.lohk"), PLAY);
    editor.open(&play, PLAY);
    assert_eq!(editor.marks(&play), []);
    let mut go = |line, character| placed(&editor.at("textDocument/definition", &play, line, character));
    // The file itself, a type, what's taken out under another name, where it's used, a method and a field.
    assert_eq!(go(0, 12), ("goblin.lohk".to_owned(), 0, 0));
    assert_eq!(go(0, 19), ("goblin.lohk".to_owned(), 3, 7));
    assert_eq!(go(0, 28), ("goblin.lohk".to_owned(), 11, 5));
    assert_eq!(go(2, 14), ("goblin.lohk".to_owned(), 11, 5));
    assert_eq!(go(3, 8), ("goblin.lohk".to_owned(), 6, 9));
    assert_eq!(go(4, 20), ("goblin.lohk".to_owned(), 16, 4));
    assert_eq!(go(5, 16), ("goblin.lohk".to_owned(), 4, 4));
    let shown = editor.at("textDocument/hover", &play, 0, 19);
    assert!(shown.at(&["contents", "value"]).text().unwrap_or("").contains("A small green one."), "{}", shown.write());
}

// trace: D277, D206. A mistake in a file that's used shows in it, and on the `uses` line of the scripts that use it, as each
// is typed.
#[test]
fn d277_a_mistake_in_a_used_file_is_marked_where_its_used() {
    let (mut editor, root) = game("files-marks");
    let play = write(&root.join("play.lohk"), PLAY);
    let base = uri_of(&root.join("base.lohk"));
    editor.open(&play, PLAY);
    editor.open(&base, "bonus = 2\n");
    // Used by another file, so never reading it here is no mistake (D276).
    assert_eq!(editor.marks(&base), []);
    editor.change(&base, "bonus = \"two\"\n");
    assert_eq!(editor.marks(&base), []);
    let marks = editor.marks(&play);
    assert_eq!(marks.len(), 1, "{marks:?}");
    assert!(marks[0].1.contains("`mobs/goblin` is refused, so nothing that uses it runs"), "{marks:?}");
    assert!(marks[0].1.contains("line 8"), "{marks:?}");
    // One that doesn't read, and one that's gone.
    editor.change(&base, "bonus = \n");
    let marks = editor.marks(&play);
    assert!(marks.len() == 1 && marks[0].1.contains("`mobs/goblin` is refused"), "{marks:?}");
    editor.change(&base, "bonus = 2\nspare = 3\n");
    assert_eq!(editor.marks(&play), []);
    // Nothing takes `spare` out, but another file could.
    assert_eq!(editor.marks(&base), []);
    editor.change(&play, "uses {mobs{orc{shout}}}\n\nshout()\n");
    let marks = editor.marks(&play);
    assert!(marks.len() == 1 && marks[0].1.contains("the game has no file `mobs/orc`"), "{marks:?}");
    editor.change(&play, "uses {mobs{goblin{secret}}}\n\nshow_msg(\"{secret}\")\n");
    let marks = editor.marks(&play);
    assert!(
        marks.iter().any(|(line, mark)| *line == 0 && mark.contains("`secret` is `priv` in `mobs/goblin`")),
        "{marks:?}"
    );
}

// trace: D201, D276. Every use of a name is found, and renamed, in every file, one taken out under another name left as it is
// there.
#[test]
fn d276_finding_and_renaming_go_across_files() {
    let (mut editor, root) = game("files-rename");
    let play = write(&root.join("play.lohk"), PLAY);
    let goblin = uri_of(&root.join("mobs").join("goblin.lohk"));
    editor.open(&play, PLAY);
    let text = std::fs::read_to_string(root.join("mobs").join("goblin.lohk")).unwrap_or_default();
    editor.open(&goblin, &text);
    let mut found: Vec<(String, u32, u32)> =
        editor.at("textDocument/references", &goblin, 16, 5).list().iter().map(placed).collect();
    found.sort();
    let at = |file: &str, line, start| (file.to_owned(), line, start);
    assert_eq!(
        found,
        [at("goblin.lohk", 16, 4), at("goblin.lohk", 19, 4), at("play.lohk", 0, 47), at("play.lohk", 4, 19)]
    );
    let mut rename = |uri: &str, line: u32, character: u32, name: &str| {
        editor.request(
            "textDocument/rename",
            object([
                ("textDocument", object([("uri", uri.into())])),
                ("position", object([("line", line.into()), ("character", character.into())])),
                ("newName", name.into()),
            ]),
        )
    };
    let count = |edit: &Json, uri: &str| edit.get("changes").get(uri).list().len();
    let edit = rename(&play, 4, 20, "score");
    assert_eq!((count(&edit, &play), count(&edit, &goblin)), (2, 2), "{}", edit.write());
    // Its name where it's made, from there: the one it has here stays.
    let edit = rename(&goblin, 11, 6, "build");
    assert_eq!((count(&edit, &play), count(&edit, &goblin)), (1, 1), "{}", edit.write());
    // The one it has here is this file's own.
    let edit = rename(&play, 2, 14, "new_goblin");
    assert_eq!((count(&edit, &play), count(&edit, &goblin)), (2, 0), "{}", edit.write());
    // A type, everywhere it's written.
    let edit = rename(&goblin, 3, 8, "Gremlin");
    assert_eq!((count(&edit, &play), count(&edit, &goblin)), (2, 4), "{}", edit.write());
    // A name the other file has already.
    let clash = rename(&goblin, 16, 5, "gob");
    assert!(clash.at(&["error", "message"]).text().unwrap_or("").contains("would be refused"), "{}", clash.write());
}

// trace: D194, D276, D281. On a `uses` line, the files and folders, then what a file makes; after it, what was taken out by its
// name here.
#[test]
fn d276_a_uses_line_suggests_files_and_what_they_make() {
    let (mut editor, root) = game("files-suggest");
    let play = uri_of(&root.join("play.lohk"));
    let mut labels = |text: &str, line: u32, character: u32| -> Vec<String> {
        editor.open(&play, text);
        let mut labels: Vec<String> = editor
            .at("textDocument/completion", &play, line, character)
            .list()
            .iter()
            .filter_map(|item| item.get("label").text().map(str::to_owned))
            .collect();
        labels.sort();
        labels
    };
    assert_eq!(labels("uses {}\n", 0, 6), ["base", "mobs"]);
    assert_eq!(labels("uses {mobs{}}\n", 0, 11), ["goblin"]);
    assert_eq!(labels("uses {mobs{goblin{make, }}}\n", 0, 24), ["Goblin", "count", "total"]);
    let names = labels(&PLAY.replace("spare = Goblin{hp: total}\n", "spare = \n"), 4, 8);
    for wanted in ["total", "make_goblin", "gob"] {
        assert!(names.iter().any(|name| name == wanted), "{wanted}: {names:?}");
    }
    assert!(!names.iter().any(|name| matches!(name.as_str(), "make" | "secret" | "count" | "bonus")), "{names:?}");
    let methods = labels(&PLAY.replace("gob |> heal()", "gob |> "), 3, 7);
    assert!(methods.iter().any(|name| name == "heal"), "{methods:?}");
}

// trace: D201, D233. A method after `|>` is its value's type's, where two types have one of the same name.
#[test]
fn d233_a_method_after_a_pipe_is_its_values_types_own() {
    let mut editor = Editor::start();
    let uri = "file:///tmp/lohk-lsp-unsaved/pipes.lohk";
    let text = "record Cat\n    age : Int\n\n    proc old(cat : Cat) -> Bool\n        return cat'age > 10\n    end\nend\n\nrecord Tree\n    age : Int\n\n    proc old(tree : Tree) -> Bool\n        return tree'age > 100\n    end\nend\n\ntom = Cat{age: 3}\noak = Tree{age: 300}\na = tom |> old()\nb = oak |> old()\nshow_msg(\"{a} {b}\")\n";
    editor.open(uri, text);
    assert_eq!(editor.marks(uri), []);
    assert_eq!(placed(&editor.at("textDocument/definition", uri, 18, 12)).1, 3);
    assert_eq!(placed(&editor.at("textDocument/definition", uri, 19, 12)).1, 11);
}
