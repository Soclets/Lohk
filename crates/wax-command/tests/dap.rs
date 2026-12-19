//! Wax's debugger, driven through DAP the way an editor drives it: `wax debug` is started, sent framed JSON requests on
//! its standard input, and its responses and events read from its standard output (D202 to D205).

use std::path::{Path, PathBuf};

use wax::json::{Json, object};

/// An editor's side of a debugging session, made only for the tests.
#[cfg(test)]
mod editor {
    use std::io::BufReader;
    use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

    use wax::json::{Json, object, read_message, write_message};

    pub struct Editor {
        child: Child,
        input: ChildStdin,
        output: BufReader<ChildStdout>,
        seq: u32,
        /// Every event the debugger has sent, in order.
        pub events: Vec<Json>,
        /// The thread that paused last: 1 for the top level, more for a host's call (D203).
        pub thread: u32,
    }

    impl Editor {
        /// Starts `wax debug` on a script, with breakpoints on the lines given, and runs it to its first pause or end.
        pub fn launch(program: &str, breakpoints: &[u32]) -> Editor {
            let Ok(mut child) = Command::new(env!("CARGO_BIN_EXE_wax"))
                .arg("debug")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
            else {
                panic!("`wax debug` didn't start")
            };
            let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else { panic!("no pipes") };
            // A test that waits for something that never comes fails after a minute, rather than hanging.
            let id = child.id().to_string();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_mins(1));
                let _ = Command::new("kill").args(["-9", &id]).status();
            });
            let mut editor =
                Editor { child, input, output: BufReader::new(output), seq: 0, events: Vec::new(), thread: 1 };
            let capabilities = editor.request("initialize", object([("adapterID", "wax".into())]));
            assert_eq!(capabilities.at(&["body", "supportsStepBack"]).boolean(), Some(true), "D205");
            editor.wait_for("initialized");
            let lines: Vec<Json> = breakpoints.iter().map(|line| object([("line", (*line).into())])).collect();
            let set = editor.request(
                "setBreakpoints",
                object([("source", object([("path", program.into())])), ("breakpoints", Json::List(lines))]),
            );
            assert_eq!(set.at(&["body", "breakpoints"]).list().len(), breakpoints.len());
            editor.request("launch", object([("program", program.into())]));
            editor.request("configurationDone", object([]));
            editor
        }

        fn read(&mut self) -> Json {
            match read_message(&mut self.output) {
                Ok(Some(message)) => message,
                _ => panic!("`wax debug` stopped talking; events so far: {:?}", self.events),
            }
        }

        /// Sends a request and gives its response, keeping the events that come first.
        pub fn request(&mut self, command: &str, arguments: Json) -> Json {
            self.seq += 1;
            let seq = self.seq;
            let message = object([
                ("seq", seq.into()),
                ("type", "request".into()),
                ("command", command.into()),
                ("arguments", arguments),
            ]);
            assert!(write_message(&mut self.input, &message).is_ok(), "`wax debug` stopped reading");
            loop {
                let message = self.read();
                if message.get("type").text() == Some("response") && message.get("request_seq").count() == Some(seq) {
                    return message;
                }
                self.events.push(message);
            }
        }

        /// Reads until an event of the kind given, giving it.
        pub fn wait_for(&mut self, event: &str) -> Json {
            let found = if let Some(at) = self.events.iter().position(|known| known.get("event").text() == Some(event))
            {
                self.events.remove(at)
            } else {
                loop {
                    let message = self.read();
                    if message.get("event").text() == Some(event) {
                        break message;
                    }
                    self.events.push(message);
                }
            };
            if event == "stopped" {
                self.thread = found.at(&["body", "threadId"]).count().unwrap_or(1);
            }
            found
        }

        /// The paused thread's innermost frame, by the number the debugger gives it.
        fn frame(&self) -> u32 {
            (self.thread - 1) << 16
        }

        /// Everything shown in the debug console so far, in order.
        pub fn shown(&self) -> String {
            self.events
                .iter()
                .filter(|event| {
                    event.get("event").text() == Some("output")
                        && event.at(&["body", "category"]).text() == Some("stdout")
                })
                .filter_map(|event| event.at(&["body", "output"]).text())
                .collect()
        }

        /// The innermost frame's line, and each frame's name, innermost first.
        pub fn where_paused(&mut self) -> (u32, Vec<String>) {
            let trace = self.request("stackTrace", object([("threadId", self.thread.into())]));
            let frames = trace.at(&["body", "stackFrames"]).list().to_vec();
            let line = frames.first().and_then(|frame| frame.get("line").count()).unwrap_or(0);
            (line, frames.iter().map(|frame| frame.get("name").text().unwrap_or("").to_owned()).collect())
        }

        /// The innermost frame's names, each with its value.
        pub fn names(&mut self) -> Vec<(String, String)> {
            let scopes = self.request("scopes", object([("frameId", self.frame().into())]));
            let reference = scopes
                .at(&["body", "scopes"])
                .list()
                .first()
                .map_or(Json::Null, |scope| scope.get("variablesReference").clone());
            let names = self.request("variables", object([("variablesReference", reference)]));
            names
                .at(&["body", "variables"])
                .list()
                .iter()
                .map(|name| {
                    (
                        name.get("name").text().unwrap_or("").to_owned(),
                        name.get("value").text().unwrap_or("").to_owned(),
                    )
                })
                .collect()
        }

        /// Changes a name in the innermost frame, giving the response.
        pub fn set(&mut self, name: &str, value: &str) -> Json {
            let scopes = self.request("scopes", object([("frameId", self.frame().into())]));
            let reference = scopes
                .at(&["body", "scopes"])
                .list()
                .first()
                .map_or(Json::Null, |scope| scope.get("variablesReference").clone());
            self.request(
                "setVariable",
                object([("variablesReference", reference), ("name", name.into()), ("value", value.into())]),
            )
        }

        /// Moves the script on with `command`, and waits for it to pause again.
        pub fn step(&mut self, command: &str) -> Json {
            let response = self.request(command, object([("threadId", self.thread.into())]));
            assert_eq!(response.get("success").boolean(), Some(true), "{}", response.write());
            self.wait_for("stopped")
        }

        /// Lets the script run to its end, giving its exit status.
        pub fn finish(&mut self) -> Option<u32> {
            self.request("continue", object([("threadId", self.thread.into())]));
            let exited = self.wait_for("exited");
            self.wait_for("terminated");
            self.request("disconnect", object([]));
            let _ = self.child.wait();
            exited.at(&["body", "exitCode"]).count()
        }
    }
}

use editor::Editor;

/// A folder of its own for a test's script.
fn script(name: &str, text: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("wax-dap-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let _ = std::fs::create_dir_all(&folder);
    let path = folder.join("program.wax");
    let _ = std::fs::write(&path, text);
    path
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

const COUNTING: &str = "mut tries : _ = 0\nfor round from 1 to 3\n    tries = _ + round\n    show_msg(\"round {round}: {tries}\")\nend\nbest : _ = tries * 2\nshow_msg(\"best {best}\")\n";

// trace: D202, D203. A breakpoint pauses the script at its line, where its names and values can be looked at.
#[test]
fn d202_a_breakpoint_pauses_at_its_line_with_the_names_in_reach() {
    let path = script("breakpoint", COUNTING);
    let mut editor = Editor::launch(&path_text(&path), &[4]);
    let stopped = editor.wait_for("stopped");
    assert_eq!(stopped.at(&["body", "reason"]).text(), Some("breakpoint"));
    assert_eq!(editor.where_paused(), (4, vec!["top level".to_owned()]));
    let names = editor.names();
    assert!(names.contains(&("tries".to_owned(), "1".to_owned())), "{names:?}");
    assert!(names.contains(&("round".to_owned(), "1".to_owned())), "{names:?}");
    assert!(!names.iter().any(|(name, _)| name == "best"), "`best` isn't made yet: {names:?}");
    // The breakpoint pauses again on the next round, and the script finishes as `wax run` runs it.
    editor.step("continue");
    assert_eq!(editor.where_paused().0, 4);
    assert_eq!(editor.shown(), "round 1: 1\n");
    let status = {
        editor.request(
            "setBreakpoints",
            object([("source", object([("path", path_text(&path).into())])), ("breakpoints", Json::List(Vec::new()))]),
        );
        editor.finish()
    };
    assert_eq!(status, Some(0));
    assert_eq!(editor.shown(), "round 1: 1\nround 2: 3\nround 3: 6\nbest 12\n");
}

// trace: D202. Stepping in, over and out of a procedure.
#[test]
fn d202_stepping_goes_into_over_and_out_of_procedures() {
    let text = "proc doubled(n : Int) -> Int\n    twice : _ = n * 2\n    return twice\nend\n\na : _ = doubled(4)\nb : _ = doubled(a)\nshow_msg(\"{a} {b}\")\n";
    let path = script("stepping", text);
    let mut editor = Editor::launch(&path_text(&path), &[6]);
    editor.wait_for("stopped");
    editor.step("stepIn");
    let (line, frames) = editor.where_paused();
    assert_eq!((line, frames), (2, vec!["doubled".to_owned(), "top level".to_owned()]));
    assert!(editor.names().contains(&("n".to_owned(), "4".to_owned())));
    editor.step("next");
    assert_eq!(editor.where_paused().0, 3);
    editor.step("stepOut");
    assert_eq!(editor.where_paused(), (7, vec!["top level".to_owned()]));
    editor.step("next");
    assert_eq!(editor.where_paused().0, 8, "`next` steps over the call");
    assert_eq!(editor.finish(), Some(0));
    assert_eq!(editor.shown(), "8 16\n");
}

// trace: D204. Only `mut` names change, to values an `=` there would accept.
#[test]
fn d204_a_paused_script_mut_names_change_as_an_equals_would() {
    let text = "mut hp : Int[min: 0, max: 100] = 10\nmut speed : Float[unit: px] = 1.5 px\nlevel : _ = 3\nshow_msg(\"{hp} {speed} {level}\")\nhp = _ - 1\nspeed = _ + 0.5 px\nshow_msg(\"{hp} {speed}\")\n";
    let path = script("changing", text);
    let mut editor = Editor::launch(&path_text(&path), &[4]);
    editor.wait_for("stopped");
    let changed = editor.set("hp", "50");
    assert_eq!(changed.at(&["body", "value"]).text(), Some("50"), "{}", changed.write());
    let fixed = editor.set("level", "4");
    assert_eq!(fixed.get("success").boolean(), Some(false));
    assert!(fixed.get("message").text().unwrap_or("").contains("isn't `mut`"), "{}", fixed.write());
    let wrong_type = editor.set("hp", "5.5");
    assert!(wrong_type.get("message").text().unwrap_or("").contains("is `Int`"), "{}", wrong_type.write());
    let past_max = editor.set("hp", "101");
    assert!(past_max.get("message").text().unwrap_or("").contains("max: 100"), "{}", past_max.write());
    let no_unit = editor.set("speed", "2.5");
    assert!(no_unit.get("message").text().unwrap_or("").contains("px"), "{}", no_unit.write());
    let with_unit = editor.set("speed", "2.5 px");
    assert_eq!(with_unit.get("success").boolean(), Some(true), "{}", with_unit.write());
    assert_eq!(editor.finish(), Some(0));
    assert_eq!(editor.shown(), "50 2.5 px 3\n49 3.0 px\n");
}

// trace: D205. Stepping back runs the script again, quietly, to the statement before, with the same values.
#[test]
fn d205_stepping_back_goes_to_the_statement_before() {
    let path = script("back", COUNTING);
    let mut editor = Editor::launch(&path_text(&path), &[6]);
    editor.wait_for("stopped");
    assert_eq!(editor.where_paused().0, 6);
    assert_eq!(editor.shown(), "round 1: 1\nround 2: 3\nround 3: 6\n");
    let back = editor.step("stepBack");
    assert_eq!(back.at(&["body", "reason"]).text(), Some("step"));
    assert_eq!(editor.where_paused().0, 4);
    let names = editor.names();
    assert!(
        names.contains(&("tries".to_owned(), "6".to_owned())) && names.contains(&("round".to_owned(), "3".to_owned())),
        "{names:?}"
    );
    editor.step("stepBack");
    assert_eq!(editor.where_paused().0, 3);
    assert!(editor.names().contains(&("tries".to_owned(), "3".to_owned())));
    // Nothing is shown twice: going back re-runs quietly, with what came from outside recorded.
    assert_eq!(editor.shown(), "round 1: 1\nround 2: 3\nround 3: 6\n");
    editor.step("next");
    assert_eq!(editor.where_paused().0, 4);
    editor.request(
        "setBreakpoints",
        object([("source", object([("path", path_text(&path).into())])), ("breakpoints", Json::List(Vec::new()))]),
    );
    assert_eq!(editor.finish(), Some(0));
    assert_eq!(editor.shown(), "round 1: 1\nround 2: 3\nround 3: 6\nbest 12\n");
}

// trace: D205. What came from outside is replayed exactly: `ask` gets the same answers going back as it did first.
#[test]
fn d205_going_back_replays_what_came_from_outside() {
    let text = "name : _ = ask(\"Who? \")\nother : _ = ask(\"And? \")\nshow_msg(\"{name} and {other}\")\n";
    let path = script("replay", text);
    let _ = std::fs::write(path.with_file_name("input.txt"), "Mia\nZoe\n");
    let mut editor = Editor::launch(&path_text(&path), &[3]);
    editor.wait_for("stopped");
    editor.step("stepBack");
    assert_eq!(editor.where_paused().0, 2);
    assert!(editor.names().contains(&("name".to_owned(), "\"Mia\"".to_owned())), "{:?}", editor.names());
    editor.step("next");
    assert!(editor.names().contains(&("other".to_owned(), "\"Zoe\"".to_owned())), "{:?}", editor.names());
    editor.request(
        "setBreakpoints",
        object([("source", object([("path", path_text(&path).into())])), ("breakpoints", Json::List(Vec::new()))]),
    );
    assert_eq!(editor.finish(), Some(0));
    assert_eq!(editor.shown(), "Who? And? Mia and Zoe\n");
}

// trace: D203, D205. A breakpoint in a procedure the host calls pauses that call, on a thread of its own; going back
// before the call, `wax debug` runs the whole script again, as it can, and nothing is shown twice.
#[test]
fn d203_a_breakpoint_in_a_hosts_call_pauses_that_call() {
    let text =
        "mut total : _ = 0\n\nproc add(amount : Int)\n    total = _ + amount\n    show_msg(\"total {total}\")\nend\n";
    let path = script("calls", text);
    let _ = std::fs::write(path.with_file_name("calls.txt"), "add(2)\nadd(3)\n");
    let mut editor = Editor::launch(&path_text(&path), &[5]);
    let stopped = editor.wait_for("stopped");
    assert_eq!(stopped.at(&["body", "reason"]).text(), Some("breakpoint"));
    assert!(editor.thread > 1, "a host's call is a thread of its own: {}", stopped.write());
    assert_eq!(editor.where_paused(), (5, vec!["add".to_owned()]));
    assert!(editor.names().contains(&("total".to_owned(), "2".to_owned())), "{:?}", editor.names());
    editor.step("continue");
    assert_eq!(editor.where_paused().0, 5);
    assert!(editor.names().contains(&("total".to_owned(), "5".to_owned())), "{:?}", editor.names());
    // Back within this call, then back past its start, into the first call.
    editor.step("stepBack");
    assert_eq!(editor.where_paused().0, 4);
    assert!(editor.names().contains(&("total".to_owned(), "2".to_owned())), "{:?}", editor.names());
    editor.step("stepBack");
    assert_eq!(editor.where_paused().0, 5);
    assert!(editor.names().contains(&("amount".to_owned(), "2".to_owned())), "{:?}", editor.names());
    editor.request(
        "setBreakpoints",
        object([("source", object([("path", path_text(&path).into())])), ("breakpoints", Json::List(Vec::new()))]),
    );
    assert_eq!(editor.finish(), Some(0));
    assert_eq!(editor.shown(), "total 2\ntotal 5\n");
}

// trace: D204. Every type can be changed while paused, records, `one_of`s, lists, `Dict`s, `Maybe`s and units
// included, each new value checked as an `=` would check it; a refused one changes nothing and says why.
#[test]
fn d204_every_type_can_be_changed_while_paused() {
    let text = "record Enemy\n    name : Text\n    hp : Int\nend\n\none_of Mood\n    calm\n    angry{level : Int}\nend\n\nmut goblin : _ = Enemy{name: \"Goblin\", hp: 30}\nmut mood : Mood = Mood.calm\nmut bag : List<Text> = {\"sword\"}\nmut stock : Dict<key: Text, value: Int> = {\"potion\": 1}\nmut found : Maybe<Int> = Maybe.none\nmut pause : Float[unit: secs] = 1.5 secs\nshow_msg(\"start\")\nshow_msg(\"{goblin.name} {goblin.hp}\")\nmatch mood\n    case calm\n        show_msg(\"calm\")\n    case angry{level}\n        show_msg(\"angry {level}\")\nend\npotions : _ = stock[key: \"potion\"] ?? 0\nshow_msg(\"{bag.len} {potions}\")\nmatch found\n    case some{value}\n        show_msg(\"found {value}\")\n    case none\n        show_msg(\"none\")\nend\nshow_msg(\"{pause}\")\ngoblin.hp = _ - 1\nmood = Mood.calm\nbag |> add(\"shield\")\nstock[key: \"potion\"] = 5\nfound = Maybe.none\npause = 0.5 secs\n";
    let path = script("every_type", text);
    let mut editor = Editor::launch(&path_text(&path), &[17]);
    editor.wait_for("stopped");
    for (name, value) in [
        ("goblin", "Enemy{name: \"Orc\", hp: 50}"),
        ("mood", "Mood.angry{level: 3}"),
        ("bag", "{\"axe\", \"bow\"}"),
        ("stock", "{\"potion\": 7}"),
        ("found", "Maybe.some{value: 4}"),
        ("pause", "2.5 secs"),
    ] {
        let changed = editor.set(name, value);
        assert_eq!(changed.get("success").boolean(), Some(true), "{name}: {}", changed.write());
    }
    for (name, value) in [
        ("goblin", "Enemy{name: \"Orc\"}"),
        ("mood", "Mood.sleepy"),
        ("bag", "{1, 2}"),
        ("stock", "{\"potion\": \"many\"}"),
        ("found", "potions"),
        ("pause", "2.5"),
        ("pause", "wait(2.5 secs)"),
    ] {
        let refused = editor.set(name, value);
        assert_eq!(refused.get("success").boolean(), Some(false), "{name} = {value}: {}", refused.write());
        let why = refused.get("message").text().unwrap_or("");
        assert!(why.starts_with(&format!("`{name}` is `")), "{why}");
    }
    assert_eq!(editor.finish(), Some(0));
    assert_eq!(editor.shown(), "start\nOrc 50\nangry 3\n2 7\nfound 4\n2.5 secs\n");
}
