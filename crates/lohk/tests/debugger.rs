//! Lohk's debugger from a host's side (D202 to D205): off unless the host turns it on; a breakpoint pauses only its own
//! script, handing control back to its host as a door that pauses does; stepping back stays within the host's last
//! call.

use std::io::{Read, Write};
use std::sync::mpsc;

use lohk::compile::bytecode::Instruction;
use lohk::json::{Json, object};
use lohk::{Called, Doors, Limits, PausedBy, Script};

const LIMITS: Limits = Limits { steps: 1_000_000, memory: 16 * 1024 * 1024 };

/// One end of an in-memory pipe, standing for the editor's connection.
struct Incoming {
    receiver: mpsc::Receiver<Vec<u8>>,
    waiting: Vec<u8>,
}

impl Read for Incoming {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.waiting.is_empty() {
            match self.receiver.recv() {
                Ok(bytes) => self.waiting = bytes,
                Err(_) => return Ok(0),
            }
        }
        let count = buffer.len().min(self.waiting.len());
        buffer[..count].copy_from_slice(&self.waiting[..count]);
        self.waiting.drain(..count);
        Ok(count)
    }
}

struct Outgoing(mpsc::Sender<Vec<u8>>);

impl Write for Outgoing {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let _ = self.0.send(bytes.to_vec());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn request(seq: u32, command: &str, arguments: Json) -> Json {
    object([("seq", seq.into()), ("type", "request".into()), ("command", command.into()), ("arguments", arguments)])
}

// trace: D202. A script loaded as usual has no debugger's marks: a game without the debugger pays nothing for it.
#[test]
fn d202_the_debugger_is_off_unless_the_host_turns_it_on() -> Result<(), Vec<lohk::Message>> {
    let tree = lohk::syntax::parser::parse("x = 1\nshow_msg(\"{x}\")\n").map_err(|message| vec![message])?;
    let mut doors = Doors::new();
    doors.add("show_msg", |_text: String| {}).map_err(|message| vec![message])?;
    let program = lohk::check::check(&tree, &doors.signatures(), &doors.types(), doors.unit_groups())?;
    let usual = lohk::compile::compiler::compile(&program, &doors.signatures()).map_err(|message| vec![message])?;
    assert!(usual.debug.is_none());
    assert!(!usual.code.iter().any(|instruction| matches!(instruction, Instruction::DebugLine { .. })));
    let debugged = lohk::compile::compiler::compile_for_debugger(&program, &doors.signatures())
        .map_err(|message| vec![message])?;
    assert_eq!(
        debugged.code.iter().filter(|instruction| matches!(instruction, Instruction::DebugLine { .. })).count(),
        2
    );
    Ok(())
}

/// The editor's side of a debugging session, made only for the tests.
#[cfg(test)]
mod editor {
    use std::io::BufReader;
    use std::sync::mpsc;
    use std::time::Duration;

    use lohk::debug::Debugger;
    use lohk::json::{Json, object, read_message, write_message};
    use lohk::{Called, Script, TaskId};

    use super::{Incoming, Outgoing, request};

    /// The editor's end of a debugger, talking DAP to it, and a game that runs scripts on one thread.
    pub struct Editor {
        to_debugger: mpsc::Sender<Vec<u8>>,
        from_debugger: mpsc::Receiver<Json>,
        seq: u32,
        /// Events read while waiting for something else.
        events: Vec<Json>,
    }

    impl Editor {
        /// A debugger and its editor, with the editor's setup sent: a breakpoint on each of `lines`.
        pub fn new(lines: &[u32]) -> (Debugger, Editor) {
            let (to_debugger, from_editor) = mpsc::channel::<Vec<u8>>();
            let (to_editor, from_debugger_bytes) = mpsc::channel::<Vec<u8>>();
            let debugger = Debugger::new(
                BufReader::new(Incoming { receiver: from_editor, waiting: Vec::new() }),
                Outgoing(to_editor),
            );
            let (sender, from_debugger) = mpsc::channel();
            std::thread::spawn(move || {
                let mut reads = BufReader::new(Incoming { receiver: from_debugger_bytes, waiting: Vec::new() });
                while let Ok(Some(message)) = read_message(&mut reads) {
                    if sender.send(message).is_err() {
                        break;
                    }
                }
            });
            let mut editor = Editor { to_debugger, from_debugger, seq: 0, events: Vec::new() };
            editor.send("initialize", object([]));
            let breakpoints = lines.iter().map(|line| object([("line", (*line).into())])).collect();
            editor.send("setBreakpoints", object([("breakpoints", Json::List(breakpoints))]));
            editor.send("launch", object([]));
            editor.send("configurationDone", object([]));
            (debugger, editor)
        }

        pub fn send(&mut self, command: &str, arguments: Json) -> u32 {
            self.seq += 1;
            let mut bytes = Vec::new();
            let _ = write_message(&mut bytes, &request(self.seq, command, arguments));
            let _ = self.to_debugger.send(bytes);
            self.seq
        }

        /// The next message, waiting at most a few seconds.
        fn next(&mut self) -> Option<Json> {
            self.from_debugger.recv_timeout(Duration::from_secs(10)).ok()
        }

        /// The `stopped` event the debugger sends next, skipping what comes before it.
        pub fn stopped(&mut self) -> Json {
            if let Some(at) = self.events.iter().position(|event| event.get("event").text() == Some("stopped")) {
                return self.events.remove(at);
            }
            loop {
                let Some(message) = self.next() else { return Json::Null };
                if message.get("event").text() == Some("stopped") {
                    return message;
                }
            }
        }

        /// Asks the paused script something: the game polls it, as it would each frame, until the answer comes.
        pub fn ask(
            &mut self,
            script: &mut Script,
            task: TaskId,
            command: &str,
            arguments: Json,
        ) -> (Json, Called<i64>) {
            let seq = self.send(command, arguments);
            let mut called = Called::Paused(task);
            for _ in 0..1000 {
                if let Called::Paused(task) = called {
                    called = match script.resume_debugged::<i64>(task) {
                        Ok(called) => called,
                        Err(error) => panic!("{error}"),
                    };
                }
                while let Ok(message) = self.from_debugger.try_recv() {
                    if message.get("request_seq").count() == Some(seq) {
                        return (message, called);
                    }
                    self.events.push(message);
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            panic!("no answer to `{command}`");
        }

        /// The paused thread's innermost names and their values, as the editor shows them.
        pub fn names(&mut self, script: &mut Script, task: TaskId, thread: u32) -> Vec<(String, String)> {
            let frame = (thread - 1) << 16;
            let (scopes, _) = self.ask(script, task, "scopes", object([("frameId", frame.into())]));
            let reference = scopes
                .at(&["body", "scopes"])
                .list()
                .first()
                .map_or(0, |scope| scope.get("variablesReference").count().unwrap_or(0));
            let (names, _) = self.ask(script, task, "variables", object([("variablesReference", reference.into())]));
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

        pub fn line(&mut self, script: &mut Script, task: TaskId, thread: u32) -> u32 {
            let (trace, _) = self.ask(script, task, "stackTrace", object([("threadId", thread.into())]));
            trace.at(&["body", "stackFrames"]).list().first().and_then(|frame| frame.get("line").count()).unwrap_or(0)
        }
    }
}

use editor::Editor;

const TICKING: &str = "mut total <- 0\n\nproc tick(amount : Int) -> Int\n    before = total\n    total <- _ + amount\n    return before * 100 + total\nend\n";

const COUNTING: &str = "proc count(to : Int) -> Int\n    mut sum <- 0\n    for number from 1 to to\n        sum <- _ + number\n    end\n    return sum\nend\n";

fn value_of(names: &[(String, String)], wanted: &str) -> String {
    names.iter().find(|(name, _)| name == wanted).map(|(_, value)| value.clone()).unwrap_or_default()
}

// trace: D203. A game runs two scripts on one thread. While one is paused at a breakpoint, its call has come back
// paused, as a door's pause would, and the other runs to its end; the paused one goes on from the same place, with the
// same values, once the editor continues it.
#[test]
fn d203_a_breakpoint_hands_control_back_to_its_host() -> Result<(), lohk::Error> {
    let (debugger, mut editor) = Editor::new(&[5]);
    assert!(debugger.start().is_ok());
    debugger.begin_run();
    let doors = Doors::new();
    let mut ticking = Script::load_for_debugger("ticking.lohk", TICKING, &doors, LIMITS, &debugger)?;
    let mut counting = Script::load("counting.lohk", COUNTING, &doors, LIMITS)?;
    let Called::Paused(task) = ticking.call::<i64>("tick", (5,))? else { panic!("the breakpoint didn't pause") };
    assert_eq!(ticking.paused_by(task), Some(PausedBy::Debugger));
    let stopped = editor.stopped();
    assert_eq!(stopped.at(&["body", "reason"]).text(), Some("breakpoint"));
    let thread = stopped.at(&["body", "threadId"]).count().unwrap_or(0);
    assert_eq!(thread, 2);
    // The other script runs on the same thread meanwhile, again and again.
    for _ in 0..3 {
        assert_eq!(counting.call::<i64>("count", (1000,))?, Called::Finished(500_500));
    }
    // Polling before the editor says anything leaves it paused.
    assert_eq!(ticking.resume_debugged::<i64>(task)?, Called::Paused(task));
    assert_eq!(editor.line(&mut ticking, task, thread), 5);
    let names = editor.names(&mut ticking, task, thread);
    assert_eq!(value_of(&names, "amount"), "5");
    assert_eq!(value_of(&names, "before"), "0");
    // A step pauses it again at the next line.
    let (_, called) = editor.ask(&mut ticking, task, "next", object([("threadId", thread.into())]));
    assert_eq!(called, Called::Paused(task));
    assert_eq!(editor.stopped().at(&["body", "reason"]).text(), Some("step"));
    assert_eq!(editor.line(&mut ticking, task, thread), 6);
    assert_eq!(value_of(&editor.names(&mut ticking, task, thread), "total"), "5");
    // trace: D205. Back a step, `total` is as it was before the line that changed it.
    let (_, called) = editor.ask(&mut ticking, task, "stepBack", object([("threadId", thread.into())]));
    assert_eq!(called, Called::Paused(task));
    editor.stopped();
    assert_eq!(editor.line(&mut ticking, task, thread), 5);
    assert_eq!(value_of(&editor.names(&mut ticking, task, thread), "total"), "0");
    // Going on finishes the call, with the values it had.
    let (_, called) = editor.ask(&mut ticking, task, "continue", object([("threadId", thread.into())]));
    assert_eq!(called, Called::Finished(5));
    // The script's names kept what the first call left them.
    let Called::Paused(task) = ticking.call::<i64>("tick", (7,))? else { panic!("the breakpoint didn't pause") };
    editor.stopped();
    assert_eq!(value_of(&editor.names(&mut ticking, task, thread), "total"), "5");
    // Back to this call's first line, and past it into the first call, which is look-only (D217); going on comes back.
    let (back, _) = editor.ask(&mut ticking, task, "stepBack", object([("threadId", thread.into())]));
    assert_eq!(back.get("success"), &Json::Bool(true));
    editor.stopped();
    assert_eq!(editor.line(&mut ticking, task, thread), 4);
    let (back, _) = editor.ask(&mut ticking, task, "stepBack", object([("threadId", thread.into())]));
    assert_eq!(back.get("success"), &Json::Bool(true));
    editor.stopped();
    let (_, called) = editor.ask(&mut ticking, task, "continue", object([("threadId", thread.into())]));
    assert_eq!(called, Called::Paused(task));
    editor.stopped();
    assert_eq!(editor.line(&mut ticking, task, thread), 4);
    // Going on from line 4 meets the breakpoint on line 5 again.
    let (_, called) = editor.ask(&mut ticking, task, "continue", object([("threadId", thread.into())]));
    assert_eq!(called, Called::Paused(task));
    assert_eq!(editor.stopped().at(&["body", "reason"]).text(), Some("breakpoint"));
    let (_, called) = editor.ask(&mut ticking, task, "continue", object([("threadId", thread.into())]));
    assert_eq!(called, Called::Finished(512));
    ticking.audit().map_err(|why| lohk::Error::Stopped(lohk::Message::internal(why)))?;
    Ok(())
}

// trace: D203, D54. A task the debugger paused can be cancelled like any paused task, freeing what it held.
#[test]
fn d203_a_task_paused_by_the_debugger_can_be_cancelled() -> Result<(), lohk::Error> {
    let (debugger, mut editor) = Editor::new(&[5]);
    assert!(debugger.start().is_ok());
    debugger.begin_run();
    let doors = Doors::new();
    let source = "mut names <- {\"a\"}\n\nproc add(name : Text) -> Int\n    longer = \"{name}!\"\n    names |> add(longer)\n    return names'len\nend\n";
    let mut script = Script::load_for_debugger("names.lohk", source, &doors, LIMITS, &debugger)?;
    let Called::Paused(task) = script.call::<i64>("add", ("b".to_owned(),))? else { panic!("no pause") };
    editor.stopped();
    script.cancel(task)?;
    assert_eq!(script.paused_by(task), None);
    script.audit().map_err(|why| lohk::Error::Stopped(lohk::Message::internal(why)))?;
    Ok(())
}

// trace: D217. In a game, stepping back reaches before the host's last call into the script: that past can be looked
// at, every line and value as it was, but not changed, and going on comes back to where the script is paused.
#[test]
fn d217_the_past_before_the_hosts_last_call_is_look_only() -> Result<(), lohk::Error> {
    let (debugger, mut editor) = Editor::new(&[6]);
    assert!(debugger.start().is_ok());
    debugger.begin_run();
    let doors = Doors::new();
    let mut ticking = Script::load_for_debugger("ticking.lohk", TICKING, &doors, LIMITS, &debugger)?;
    let Called::Paused(first) = ticking.call::<i64>("tick", (5,))? else { panic!("the breakpoint didn't pause") };
    editor.stopped();
    let (_, called) = editor.ask(&mut ticking, first, "continue", object([("threadId", 2u32.into())]));
    assert_eq!(called, Called::Finished(5));
    let Called::Paused(task) = ticking.call::<i64>("tick", (7,))? else { panic!("the breakpoint didn't pause") };
    let thread = editor.stopped().at(&["body", "threadId"]).count().unwrap_or(0);
    assert_eq!(value_of(&editor.names(&mut ticking, task, thread), "total"), "12");
    // Back three statements: line 5 and 4 of this call, then line 6 of the first, before the host's last call.
    for line in [5, 4, 6] {
        let (back, _) = editor.ask(&mut ticking, task, "stepBack", object([("threadId", thread.into())]));
        assert_eq!(back.get("success"), &Json::Bool(true), "{}", back.write());
        editor.stopped();
        assert_eq!(editor.line(&mut ticking, task, thread), line);
    }
    let names = editor.names(&mut ticking, task, thread);
    assert_eq!((value_of(&names, "amount"), value_of(&names, "total")), ("5".to_owned(), "5".to_owned()));
    // The past can't be changed.
    let (scopes, _) = editor.ask(&mut ticking, task, "scopes", object([("frameId", ((thread - 1) << 16).into())]));
    let reference = scopes
        .at(&["body", "scopes"])
        .list()
        .first()
        .map_or(0, |scope| scope.get("variablesReference").count().unwrap_or(0));
    let (changed, _) = editor.ask(
        &mut ticking,
        task,
        "setVariable",
        object([("variablesReference", reference.into()), ("name", "total".into()), ("value", "100".into())]),
    );
    assert_eq!(changed.get("success"), &Json::Bool(false), "{}", changed.write());
    // Further back, into the first call's start; then a step forward within the past.
    let (_, _) = editor.ask(&mut ticking, task, "stepBack", object([("threadId", thread.into())]));
    editor.stopped();
    assert_eq!(editor.line(&mut ticking, task, thread), 5);
    let (_, _) = editor.ask(&mut ticking, task, "next", object([("threadId", thread.into())]));
    editor.stopped();
    assert_eq!(editor.line(&mut ticking, task, thread), 6);
    // Going on returns to the present, paused where it was before looking back: this call's first line, before
    // `total` changed; then the call finishes as it would have.
    let (_, called) = editor.ask(&mut ticking, task, "continue", object([("threadId", thread.into())]));
    assert_eq!(called, Called::Paused(task));
    editor.stopped();
    assert_eq!(editor.line(&mut ticking, task, thread), 4);
    assert_eq!(value_of(&editor.names(&mut ticking, task, thread), "total"), "5");
    let (_, called) = editor.ask(&mut ticking, task, "continue", object([("threadId", thread.into())]));
    assert_eq!(called, Called::Paused(task), "the breakpoint on line 6 again");
    editor.stopped();
    let (_, called) = editor.ask(&mut ticking, task, "continue", object([("threadId", thread.into())]));
    assert_eq!(called, Called::Finished(512));
    ticking.audit().map_err(|why| lohk::Error::Stopped(lohk::Message::internal(why)))?;
    Ok(())
}

const ORCS: &str = "mut rage <- 0\n\nproc roar(loud : Int) -> Int\n    rage <- _ + loud\n    return rage\nend\n";

// trace: D202, D203, D51. One editor follows every script a game loads for it: each script's top level and tasks are
// threads of their own, breakpoints are kept by file, and each script pauses and goes on by itself.
#[test]
fn d202_one_debugger_follows_a_games_many_scripts() -> Result<(), lohk::Error> {
    let (debugger, mut editor) = Editor::new(&[]);
    // Breakpoints set file by file, as an editor sets them.
    for (file, line) in [("/game/scripts/ticking.lohk", 5u32), ("/game/scripts/orcs.lohk", 4)] {
        let breakpoints = Json::List(vec![object([("line", line.into())])]);
        editor.send(
            "setBreakpoints",
            object([("source", object([("path", file.into())])), ("breakpoints", breakpoints)]),
        );
    }
    assert!(debugger.start().is_ok());
    debugger.begin_run();
    let doors = Doors::new();
    let mut ticking = Script::load_for_debugger("ticking.lohk", TICKING, &doors, LIMITS, &debugger)?;
    let mut orcs = Script::load_for_debugger("orcs.lohk", ORCS, &doors, LIMITS, &debugger)?;
    let Called::Paused(tick) = ticking.call::<i64>("tick", (5,))? else { panic!("ticking.lohk didn't pause") };
    let first = editor.stopped().at(&["body", "threadId"]).count().unwrap_or(0);
    let Called::Paused(roar) = orcs.call::<i64>("roar", (3,))? else { panic!("orcs.lohk didn't pause") };
    let second = editor.stopped().at(&["body", "threadId"]).count().unwrap_or(0);
    assert_ne!(first, second, "each script's task is a thread of its own");
    // Each thread shows its own script's line, and its own names.
    assert_eq!(editor.line(&mut ticking, tick, first), 5);
    assert_eq!(editor.line(&mut orcs, roar, second), 4);
    assert_eq!(value_of(&editor.names(&mut orcs, roar, second), "loud"), "3");
    let (threads, _) = editor.ask(&mut orcs, roar, "threads", object([]));
    let shown: Vec<u32> =
        threads.at(&["body", "threads"]).list().iter().filter_map(|thread| thread.get("id").count()).collect();
    assert!(shown.contains(&first) && shown.contains(&second) && shown.len() >= 4, "{}", threads.write());
    // Going on: every paused task goes on, each when its own script is polled.
    let (_, called) = editor.ask(&mut ticking, tick, "continue", object([("threadId", first.into())]));
    assert_eq!(called, Called::Finished(5));
    assert_eq!(orcs.resume_debugged::<i64>(roar)?, Called::Finished(3));
    // A breakpoint in one file never stops another script.
    let Called::Paused(again) = orcs.call::<i64>("roar", (2,))? else { panic!("orcs.lohk's own breakpoint") };
    editor.stopped();
    let (_, called) = editor.ask(&mut orcs, again, "continue", object([("threadId", second.into())]));
    assert_eq!(called, Called::Finished(5));
    Ok(())
}

// trace: D277, D202, D204, D217. In a script in several files, a breakpoint is set in any of them, each frame shows its own
// file and line, a new value can be of a type another file makes, and the past is looked at with the files as they were.
#[test]
fn d277_the_debugger_follows_a_script_into_the_files_it_uses() -> Result<(), lohk::Error> {
    const MAIN: &str =
        "uses {mobs{goblin{Goblin, hurt}}}\n\nproc hit(by : Int) -> Int\n    left = hurt(by)\n    return left\nend\n";
    const GOBLIN: &str = "uses {base{bonus}}\n\nmut gob <- Goblin{hp: 30}\nproc hurt(by : Int) -> Int\n    real = by + bonus\n    gob'hp <- _ - real\n    return gob'hp\nend\n\nrecord Goblin\n    hp : Int\n\n    proc heal(mut goblin : Goblin)\n        goblin'hp <- _ + bonus\n    end\nend\n";
    let (debugger, mut editor) = Editor::new(&[]);
    editor.send(
        "setBreakpoints",
        object([
            ("source", object([("path", "/game/mobs/goblin.lohk".into())])),
            ("breakpoints", Json::List(vec![object([("line", 6u32.into())])])),
        ]),
    );
    debugger.set_script("main.lohk", Some("/game/main.lohk"));
    assert!(debugger.start().is_ok());
    debugger.begin_run();
    let mut doors = Doors::new();
    let given = std::sync::atomic::AtomicUsize::new(0);
    let opened = doors.open_files(move |path| {
        given.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        match path {
            // The files are gone once the script is loaded, as when a game's files change while it runs.
            _ if given.load(std::sync::atomic::Ordering::Relaxed) > 2 => Err(lohk::FileProblem::Missing),
            ["mobs", "goblin"] => Ok(GOBLIN.to_owned()),
            ["base"] => Ok("bonus = 2\n".to_owned()),
            _ => Err(lohk::FileProblem::Missing),
        }
    });
    assert!(opened.is_ok());
    let mut script = Script::load_for_debugger("main.lohk", MAIN, &doors, LIMITS, &debugger)?;
    let Called::Paused(task) = script.call::<i64>("hit", (5,))? else { panic!("the breakpoint didn't pause") };
    let stopped = editor.stopped();
    assert_eq!(stopped.at(&["body", "reason"]).text(), Some("breakpoint"));
    let thread = stopped.at(&["body", "threadId"]).count().unwrap_or(0);
    let (trace, _) = editor.ask(&mut script, task, "stackTrace", object([("threadId", thread.into())]));
    let frames: Vec<(u32, String)> = trace
        .at(&["body", "stackFrames"])
        .list()
        .iter()
        .map(|frame| {
            let path = frame.at(&["source", "path"]).text().unwrap_or("").to_owned();
            (frame.get("line").count().unwrap_or(0), path)
        })
        .collect();
    assert_eq!(frames, [(6, "/game/mobs/goblin.lohk".to_owned()), (4, "/game/main.lohk".to_owned())]);
    let names = editor.names(&mut script, task, thread);
    assert_eq!(value_of(&names, "real"), "7");
    // A new value of a type the file makes, which goes in with none of the script running.
    let (scopes, _) = editor.ask(&mut script, task, "scopes", object([("frameId", ((thread - 1) << 16).into())]));
    let reference =
        scopes.at(&["body", "scopes"]).list().last().and_then(|scope| scope.get("variablesReference").count());
    let change = object([
        ("variablesReference", reference.unwrap_or(0).into()),
        ("name", "gob".into()),
        ("value", "Goblin{hp: 50}".into()),
    ]);
    let (changed, _) = editor.ask(&mut script, task, "setVariable", change);
    assert_eq!(changed.get("success"), &Json::Bool(true), "{changed:?}");
    let (_, called) = editor.ask(&mut script, task, "continue", object([("threadId", thread.into())]));
    assert_eq!(called, Called::Finished(43));
    // The next call, and back into the last one: the past, from the files as they were.
    let Called::Paused(task) = script.call::<i64>("hit", (5,))? else { panic!("the breakpoint didn't pause") };
    editor.stopped();
    for _ in 0..3 {
        let (back, _) = editor.ask(&mut script, task, "stepBack", object([("threadId", thread.into())]));
        assert_eq!(back.get("success"), &Json::Bool(true));
        editor.stopped();
    }
    let (trace, _) = editor.ask(&mut script, task, "stackTrace", object([("threadId", thread.into())]));
    let past = trace
        .at(&["body", "stackFrames"])
        .list()
        .first()
        .map(|frame| (frame.get("name").text().unwrap_or("").to_owned(), frame.get("line").count().unwrap_or(0)));
    assert_eq!(past, Some(("hit (the past, look-only)".to_owned(), 5)));
    Ok(())
}
