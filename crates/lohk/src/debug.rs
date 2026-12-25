//! Lohk's debugger (D202 to D205): it speaks DAP (the Debug Adapter Protocol, LSP's counterpart for debugging), so
//! VS Code and most other editors can drive it, and it's part of Lohk's library, off unless a host turns it on.
//!
//! A host turns it on by making a [`Debugger`] on a connection to the editor, standard input and output as `lohk
//! debug` does, or a TCP port as a game does ([`Debugger::listen`]), and loading the script with
//! [`crate::Script::load_for_debugger`]. That script is compiled with a mark at each statement's start, where the
//! debugger decides whether it pauses; a script loaded otherwise has none and pays nothing.
//!
//! - **A breakpoint pauses only its own script** (D203). In a host's call into the script, it pauses the task as a
//!   door that pauses does (D49): the call comes back [`crate::Called::Paused`], [`crate::Script::paused_by`] says
//!   the debugger paused it, and the host carries on with everything else, calling
//!   [`crate::Script::resume_debugged`] whenever it likes, as each frame, which answers the editor and goes on once
//!   the editor says so. Only a breakpoint in the top level holds up its host, since it pauses the loading (D215).
//!   A paused script spends no steps, since its budget counts work, not time (D14).
//! - **Only `mut` names can be changed** while paused, to values an `=` there would accept (D204).
//! - **Stepping back** (D205): while debugging, every door's answer is recorded, and the script's memory is kept as
//!   it was when the host last called or resumed it. Going back puts it back that way and runs the script again from
//!   there, with the doors' recorded answers in place of the doors, quietly, up to the earlier statement, where it
//!   pauses. D50 makes the run the same. It goes no further back than the host's last call or resume, whose result
//!   the host has acted on, unless the host runs the whole script again from its start, as `lohk debug` does
//!   ([`Debugger::can_run_again`]).
//!
//! Each of the script's tasks is a DAP thread (D51): its top level is thread 1, and a host's call is its task's place
//! plus 2.

use std::collections::VecDeque;
use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex, mpsc};

use crate::check::types::{LimitKind, Type};
use crate::compile::bytecode::{DebugName, DebugPlace, DebugSite};
use crate::host::Value;
use crate::json::{Json, object, read_message, write_message};
use crate::message::FilePart;
use crate::vm::debug::{DebugAction, DebugView};
use crate::vm::machine::{DoorAnswer, DoorCaller};

/// The thread a script's top level runs on.
pub(crate) const TOP_LEVEL: u32 = 1;

/// How a script moves on from a statement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    #[default]
    Run,
    StepIn,
    /// Pauses at the next statement with at most this many calls running.
    StepOver(usize),
    /// Pauses at the next statement with fewer than this many calls running.
    StepOut(usize),
}

/// What the editor told a paused thread to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Order {
    /// Go on, in the mode the editor asked for.
    Go,
    /// Go back to an earlier statement (D205).
    Rewind,
    /// trace: D217. Look at the past, before the host's last call or resume: the statement with this count.
    Past(u64),
    /// trace: D217. In the past, step forward in this mode, back to the present once it's reached.
    PastStep(Mode),
    /// trace: D217. Back from the past to where the thread is paused.
    Present,
}

/// trace: D217. Where a look-only replay of the past stops: at a statement's count, or past one in a mode.
#[derive(Clone, Copy, Debug)]
pub(crate) enum PastStop {
    At(u64),
    After(u64, Mode),
}

/// How a run of a task ended, for the debugger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RunEnd {
    Finished,
    /// Paused at a door (D49).
    Door,
    /// Paused by the debugger (D203).
    Debugger,
}

/// What a variables reference names.
#[derive(Clone, Copy, Debug)]
enum Reference {
    /// A frame's own names, counting frames from the innermost.
    Frame(usize),
    /// The top-level names shared with procedures.
    TopLevel,
}

/// trace: D217. A quiet replay of the past: where it stops, the count of the first statement past the host's last
/// call, where the present starts, and whether it has stopped.
#[derive(Clone, Copy, Debug)]
struct Quiet {
    stop: PastStop,
    present: u64,
    stopped: bool,
}

/// A thread the debugger has paused.
#[derive(Clone, Debug)]
struct Paused {
    thread: u32,
    name: String,
    /// The statement it paused at, counting from the run's start.
    event: u64,
}

/// What the debugger keeps for each script it follows (D202): one game has many.
#[derive(Default)]
struct ScriptState {
    /// The script's name, and the file it's in, for the editor.
    name: String,
    path: Option<String>,
    /// Loaded since the last [`Debugger::begin_run`], so a script loaded again after it gets a number of its own.
    claimed: bool,
    /// How its running task moves on.
    mode: Mode,
    /// The mode for the host's next call, when a step went past the end of the last one.
    after_finish: Option<Mode>,
    /// Why its last pause was asked for, for its `stopped` event.
    reason: &'static str,
    /// How many statements this run has started.
    events: u64,
    /// When running again after stepping back: the statement to pause at.
    target: Option<u64>,
    /// Set by stepping back: the statement to run again up to.
    rewind_to: Option<u64>,
    /// The statements this run paused at for a breakpoint, for going back to the last one.
    breakpoint_events: Vec<u64>,
    /// Every door's answer while debugging, in order (D205, D217).
    record: Vec<DoorAnswer>,
    /// How many of `record` this run has used in place of the doors.
    replayed: usize,
    /// The statement count when the host last called or resumed the script: going back past it looks at the past.
    earliest: u64,
}

#[derive(Default)]
struct State {
    /// The next number for a message the debugger sends.
    seq: u64,
    /// The lines with breakpoints, counting from 1, by the file the editor set them in; `None` for every script.
    breakpoints: Vec<(Option<String>, Vec<u32>)>,
    /// Paused threads' modes for when they go on.
    thread_modes: Vec<(u32, Mode)>,
    /// The editor asked to pause: the next statement pauses.
    pause_asked: bool,
    /// The host runs the whole script again from its start to go back further (D205).
    runs_again: bool,
    /// The threads paused now.
    paused: Vec<Paused>,
    /// What the editor told paused threads to do, waiting for them.
    orders: Vec<(u32, Order)>,
    /// The editor has disconnected.
    ended: bool,
    references: Vec<(u32, Reference)>,
    /// trace: D217. The thread looking at the past, and the statement count it's at there.
    past: Option<(u32, u64)>,
    /// trace: D217. A debugger with no editor, replaying the past for one that has one.
    quiet: Option<Quiet>,
    /// Each script it follows, by its number.
    scripts: std::collections::BTreeMap<u32, ScriptState>,
}

impl State {
    fn script(&mut self, script: u32) -> &mut ScriptState {
        self.scripts.entry(script).or_default()
    }

    /// A script's name and path, or, given one of its other files, that one's: beside the script's own, in the folders its
    /// path says (D281).
    fn file_in(&self, script: u32, part: Option<&FilePart>) -> (String, Option<String>) {
        let Some(known) = self.scripts.get(&script) else { return (String::new(), None) };
        let Some(part) = part.filter(|part| part.lines_before > 0) else {
            return (known.name.clone(), known.path.clone());
        };
        let path = known.path.as_deref().map(|path| {
            let folder = path.rfind(['/', '\\']).map_or("", |at| path.get(..=at).unwrap_or(""));
            format!("{folder}{}.lohk", part.path.join("/"))
        });
        (part.name.clone(), path)
    }

    /// The breakpoints' lines in a script's file: those set in it, and those set for every script.
    fn breakpoints_in(&self, script: u32, part: Option<&FilePart>) -> Vec<u32> {
        let (name, path) = self.file_in(script, part);
        self.breakpoints
            .iter()
            .filter(|(file, _)| file.as_deref().is_none_or(|file| same_file(file, &name, path.as_deref())))
            .flat_map(|(_, lines)| lines.iter().copied())
            .collect()
    }
}

/// A line of a script's whole text as its file has it, and that file in a script in several (D277).
fn line_in_file(files: &[FilePart], line: u32) -> (Option<&FilePart>, u32) {
    let part = FilePart::holding(files, line);
    (part, line.saturating_sub(part.map_or(0, |part| part.lines_before)))
}

/// Whether a file an editor names is a script's: its own path, or a path ending in the name its host gave it.
fn same_file(file: &str, name: &str, path: Option<&str>) -> bool {
    let file = file.replace('\\', "/");
    path.is_some_and(|path| path.replace('\\', "/") == file)
        || (!name.is_empty() && (file == name || file.ends_with(&format!("/{}", name.trim_start_matches("./")))))
}

/// How many threads each script has room for: its top level, then its tasks (D51, D203).
pub(crate) const STRIDE: u32 = 1024;

/// A script's top level's thread.
pub(crate) fn top_thread(script: u32) -> u32 {
    script.saturating_mul(STRIDE).saturating_add(TOP_LEVEL)
}

/// The script a thread belongs to.
pub(crate) fn script_of(thread: u32) -> u32 {
    thread.saturating_sub(1) / STRIDE
}

struct Shared {
    incoming: Mutex<mpsc::Receiver<Json>>,
    /// Requests read from the editor and not answered yet.
    pending: Mutex<VecDeque<Json>>,
    outgoing: Mutex<Box<dyn Write + Send>>,
    state: Mutex<State>,
}

/// What an editor asked to run, once it has said everything before running (DAP's `launch` or `attach`).
#[derive(Clone, Debug, Default)]
pub struct Launch {
    /// `launch`'s `program`: the script's file, for `lohk debug`.
    pub program: Option<String>,
    /// The request's arguments, as the editor sent them.
    pub arguments: Json,
}

/// Lohk's debugger, connected to one editor, following every script its host loads for it (D202).
#[derive(Clone)]
pub struct Debugger {
    shared: Arc<Shared>,
}

impl std::fmt::Debug for Debugger {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Debugger").finish_non_exhaustive()
    }
}

/// Works out a value written for a name of the type written, as the paused script would (D204).
pub(crate) type Reader<'r> = &'r dyn Fn(&str, &str) -> Result<Value, String>;

/// A paused thread the editor is asking about, with what the debugger sees of it.
pub(crate) struct PausedThread<'v, 'a> {
    pub thread: u32,
    pub view: &'v mut DebugView<'a>,
    pub reader: Reader<'v>,
}

/// A DAP response's body when nothing more is said.
fn empty() -> Json {
    object([])
}

/// The requests that need a paused thread to answer.
fn needs_a_pause(command: &str) -> bool {
    matches!(
        command,
        "stackTrace"
            | "scopes"
            | "variables"
            | "setVariable"
            | "evaluate"
            | "next"
            | "stepIn"
            | "stepOut"
            | "stepBack"
            | "reverseContinue"
    )
}

/// A frame's number for the editor: its thread's in the high bits, its place from the innermost in the low ones.
fn frame_id(thread: u32, index: usize) -> u32 {
    (thread.saturating_sub(1) << 16) | u32::try_from(index).unwrap_or(0xFFFF).min(0xFFFF)
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

impl Debugger {
    /// A debugger reading the editor's DAP messages from `input` and writing to `output`, as `lohk debug` does with its
    /// standard input and output.
    pub fn new(input: impl BufRead + Send + 'static, output: impl Write + Send + 'static) -> Debugger {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let mut input = input;
            while let Ok(Some(message)) = read_message(&mut input) {
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        Debugger {
            shared: Arc::new(Shared {
                incoming: Mutex::new(receiver),
                pending: Mutex::new(VecDeque::new()),
                outgoing: Mutex::new(Box::new(output)),
                state: Mutex::new(State::default()),
            }),
        }
    }

    /// trace: D217. A debugger with no editor, replaying a script's past quietly from what `of` recorded, to stop at
    /// `stop`, or at the present's first statement, whichever comes first.
    pub(crate) fn quiet(of: &Debugger, script: u32, stop: PastStop) -> Debugger {
        let quiet = Debugger::new(std::io::empty(), std::io::sink());
        {
            let mut source = of.state();
            let known = source.script(script);
            let mut state = quiet.state();
            let own = state.script(0);
            own.record.clone_from(&known.record);
            own.name.clone_from(&known.name);
            own.path.clone_from(&known.path);
            let present = known.earliest + 1;
            state.quiet = Some(Quiet { stop, present, stopped: false });
        }
        quiet
    }

    /// Whether this debugger replays the past quietly (D217).
    pub(crate) fn is_quiet(&self) -> bool {
        self.state().quiet.is_some()
    }

    /// The quiet replay's stop: the statement count it stopped at, if it has stopped (D217).
    pub(crate) fn stopped_at(&self) -> Option<u64> {
        let mut state = self.state();
        let events = state.script(0).events;
        state.quiet.filter(|quiet| quiet.stopped).map(|_| events)
    }

    /// The statement count of the present's first statement: the one after the host's last call or resume (D217).
    pub(crate) fn present_starts(&self, script: u32) -> u64 {
        let mut state = self.state();
        match state.quiet {
            Some(quiet) => quiet.present,
            None => state.script(script).earliest + 1,
        }
    }

    /// trace: D217. The thread now looking at the past, at the statement with this count; `None` back in the present.
    pub(crate) fn set_past(&self, thread: u32, at: Option<u64>) {
        self.state().past = at.map(|event| (thread, event));
    }

    /// Whether this thread is looking at the past (D217).
    pub(crate) fn in_past(&self, thread: u32) -> bool {
        self.state().past.is_some_and(|(known, _)| known == thread)
    }

    /// Tells the editor a thread stopped, with why, as when it arrives in the past or comes back (D217).
    pub(crate) fn stopped_again(&self, thread: u32, reason: &str, description: &str) {
        self.event(
            "stopped",
            object([
                ("reason", reason.into()),
                ("description", description.into()),
                ("threadId", thread.into()),
                ("allThreadsStopped", false.into()),
                ("preserveFocusHint", false.into()),
            ]),
        );
    }

    /// A debugger an editor connects to on a TCP port of this machine, as a game turns it on (D202): waits for the
    /// editor to connect.
    ///
    /// # Errors
    ///
    /// When the port can't be listened on, or the connection fails.
    pub fn listen(port: u16) -> std::io::Result<Debugger> {
        let listener = std::net::TcpListener::bind(("127.0.0.1", port))?;
        let (stream, _) = listener.accept()?;
        let reading = std::io::BufReader::new(stream.try_clone()?);
        Ok(Debugger::new(reading, stream))
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        lock(&self.shared.state)
    }

    fn send(&self, mut message: Vec<(String, Json)>) {
        let seq = {
            let mut state = self.state();
            if state.quiet.is_some() {
                return;
            }
            state.seq += 1;
            state.seq
        };
        message.insert(0, ("seq".to_owned(), Json::from(usize::try_from(seq).unwrap_or(usize::MAX))));
        let mut outgoing = lock(&self.shared.outgoing);
        let _ = write_message(&mut *outgoing, &Json::Object(message));
    }

    fn respond(&self, request: &Json, body: Json) {
        self.send(vec![
            ("type".to_owned(), "response".into()),
            ("request_seq".to_owned(), request.get("seq").clone()),
            ("success".to_owned(), true.into()),
            ("command".to_owned(), request.get("command").clone()),
            ("body".to_owned(), body),
        ]);
    }

    fn refuse(&self, request: &Json, why: &str) {
        self.send(vec![
            ("type".to_owned(), "response".into()),
            ("request_seq".to_owned(), request.get("seq").clone()),
            ("success".to_owned(), false.into()),
            ("command".to_owned(), request.get("command").clone()),
            ("message".to_owned(), why.into()),
            ("body".to_owned(), object([("error", object([("id", 1u32.into()), ("format", why.into())]))])),
        ]);
    }

    /// Sends a DAP event.
    pub fn event(&self, event: &str, body: Json) {
        self.send(vec![
            ("type".to_owned(), "event".into()),
            ("event".to_owned(), event.into()),
            ("body".to_owned(), body),
        ]);
    }

    /// Shows text the script printed in the editor's debug console, as a door that shows text does.
    pub fn output(&self, text: &str) {
        self.event("output", object([("category", "stdout".into()), ("output", text.into())]));
    }

    /// The editor's next request, waiting for it. `None` once the editor has gone.
    fn receive(&self) -> Option<Json> {
        if let Some(request) = lock(&self.shared.pending).pop_front() {
            return Some(request);
        }
        let received = lock(&self.shared.incoming).recv().ok();
        if received.is_none() {
            self.state().ended = true;
        }
        received
    }

    /// Every request the editor has sent and that isn't answered yet, without waiting.
    pub(crate) fn requests(&self) -> Vec<Json> {
        let mut requests: Vec<Json> = lock(&self.shared.pending).drain(..).collect();
        let incoming = lock(&self.shared.incoming);
        loop {
            match incoming.try_recv() {
                Ok(request) => requests.push(request),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.state().ended = true;
                    break;
                }
            }
        }
        requests
    }

    /// Puts requests back, first in line, to be answered later.
    pub(crate) fn put_back(&self, requests: Vec<Json>) {
        let mut pending = lock(&self.shared.pending);
        for request in requests.into_iter().rev() {
            pending.push_front(request);
        }
    }

    /// Waits until the editor sends something, for a host with nothing else to do while its script is paused, as
    /// `lohk debug`. Gives `false` once the editor has gone.
    #[must_use]
    pub fn wait(&self) -> bool {
        if !lock(&self.shared.pending).is_empty() {
            return true;
        }
        let received = lock(&self.shared.incoming).recv().ok();
        let Some(request) = received else {
            self.state().ended = true;
            return false;
        };
        lock(&self.shared.pending).push_back(request);
        true
    }

    /// Says that this host runs the whole script again from its start when the editor goes back before its last
    /// call into the script, as `lohk debug` does (D205); [`Debugger::wants_another_run`] then says when.
    pub fn can_run_again(&self) {
        self.state().runs_again = true;
    }

    /// Answers the editor until it has said everything before running: `initialize`, its breakpoints and
    /// `configurationDone`, and `launch` or `attach`.
    ///
    /// # Errors
    ///
    /// When the editor goes away first.
    pub fn start(&self) -> Result<Launch, String> {
        let mut launch: Option<Launch> = None;
        let mut configured = false;
        while launch.is_none() || !configured {
            let Some(request) = self.receive() else { return Err("the editor went away before running".to_owned()) };
            match request.get("command").text().unwrap_or("") {
                "initialize" => {
                    self.respond(
                        &request,
                        object([
                            ("supportsConfigurationDoneRequest", true.into()),
                            ("supportsSetVariable", true.into()),
                            // trace: D205
                            ("supportsStepBack", true.into()),
                            ("supportsEvaluateForHovers", true.into()),
                            ("supportsTerminateRequest", true.into()),
                        ]),
                    );
                    self.event("initialized", empty());
                }
                "launch" | "attach" => {
                    let arguments = request.get("arguments").clone();
                    let program = arguments.get("program").text().map(str::to_owned);
                    if let Some(program) = &program {
                        let mut state = self.state();
                        let first = state.script(0);
                        first.name = std::path::Path::new(program)
                            .file_name()
                            .map_or_else(|| program.clone(), |name| name.to_string_lossy().into_owned());
                        first.path = Some(program.clone());
                    }
                    launch = Some(Launch { program, arguments });
                    self.respond(&request, empty());
                }
                "configurationDone" => {
                    configured = true;
                    self.respond(&request, empty());
                }
                "disconnect" | "terminate" => {
                    self.respond(&request, empty());
                    return Err("the editor stopped before running".to_owned());
                }
                _ => self.answer(&request, None),
            }
        }
        Ok(launch.unwrap_or_default())
    }

    /// Sets the first script's name and file, for a host that loads one itself rather than from a `launch`.
    pub fn set_script(&self, name: &str, path: Option<&str>) {
        let mut state = self.state();
        let first = state.script(0);
        name.clone_into(&mut first.name);
        first.path = path.map(str::to_owned);
    }

    /// A script loaded to run under this debugger: its number, the first not loaded since [`Debugger::begin_run`],
    /// so a host that runs its scripts again in the same order finds each under the same number.
    pub(crate) fn add_script(&self, name: &str) -> u32 {
        let mut state = self.state();
        let count = u32::try_from(state.scripts.len()).unwrap_or(u32::MAX);
        let number =
            (0..=count).find(|number| state.scripts.get(number).is_none_or(|known| !known.claimed)).unwrap_or(count);
        let script = state.script(number);
        script.claimed = true;
        if script.name.is_empty() {
            name.clone_into(&mut script.name);
        }
        number
    }

    /// Starts a run of the script, from its start: the host calls this before loading the script, each time. After
    /// stepping back before the host's last call, for a host that runs the script again ([`Debugger::can_run_again`]),
    /// it's a run again, with the doors' recorded answers used in their place, up to the statement to pause at (D205).
    pub fn begin_run(&self) {
        let mut state = self.state();
        for script in state.scripts.values_mut() {
            script.claimed = false;
            script.events = 0;
            script.replayed = 0;
            script.earliest = 0;
            script.target = script.rewind_to.take();
            let target = script.target.unwrap_or(u64::MAX);
            script.breakpoint_events.retain(|event| *event < target);
            script.after_finish = None;
            if script.target.is_some() {
                script.mode = Mode::Run;
            }
        }
        state.paused.clear();
        state.orders.clear();
        state.thread_modes.clear();
        state.references.clear();
    }

    /// trace: D205, D215. One script's top level runs again from its start, inside its load, up to the statement
    /// stepping back asked for; the other scripts are left as they are.
    pub(crate) fn begin_script_run(&self, script: u32) {
        let mut state = self.state();
        let own = state.script(script);
        own.events = 0;
        own.replayed = 0;
        own.earliest = 0;
        own.target = own.rewind_to.take();
        let target = own.target.unwrap_or(u64::MAX);
        own.breakpoint_events.retain(|event| *event < target);
        own.mode = Mode::Run;
        let thread = top_thread(script);
        state.paused.retain(|paused| paused.thread != thread);
        state.orders.retain(|(known, _)| *known != thread);
    }

    /// Whether the run just ended because the editor stepped back, so the host runs the script again from its start.
    #[must_use]
    pub fn wants_another_run(&self) -> bool {
        let state = self.state();
        state.scripts.values().any(|script| script.rewind_to.is_some()) && !state.ended
    }

    /// Whether the editor has disconnected.
    #[must_use]
    pub fn ended(&self) -> bool {
        self.state().ended
    }

    /// Tells the editor the script has finished, with how it ended, and waits for it to disconnect.
    pub fn finish(&self, exit_code: i64) {
        self.event("exited", object([("exitCode", exit_code.into())]));
        self.event("terminated", empty());
        if self.ended() {
            return;
        }
        while let Some(request) = self.receive() {
            match request.get("command").text().unwrap_or("") {
                "disconnect" | "terminate" => {
                    self.respond(&request, empty());
                    return;
                }
                _ => self.answer(&request, None),
            }
        }
    }

    // ---- what the script's side tells the debugger ----

    /// trace: D205. The host calls or resumes the script: going back stops after here, and the doors' answers are
    /// recorded from here. Gives the statement count and the record's place, to run again from.
    pub(crate) fn host_acts(&self, script: u32) -> (u64, usize) {
        let mut state = self.state();
        let script = state.script(script);
        script.earliest = script.events;
        // trace: D217. Everything recorded is kept: the whole past can be looked at.
        (script.events, script.replayed)
    }

    /// trace: D205. Runs again from the host's last call or resume, put back as it was, up to the statement stepping
    /// back asked for.
    pub(crate) fn run_again_from(&self, script: u32, events: u64, replayed: usize) {
        let mut state = self.state();
        let script = state.script(script);
        script.events = events;
        script.replayed = replayed;
        script.target = script.rewind_to.take();
        let target = script.target.unwrap_or(u64::MAX);
        script.breakpoint_events.retain(|event| *event < target);
        script.mode = Mode::Run;
    }

    /// The statement stepping back asked to go to in a script, if it did.
    pub(crate) fn rewinding_to(&self, script: u32) -> Option<u64> {
        self.state().script(script).rewind_to
    }

    /// A run of a task starts: the thread it's on, once it has one, and how it moves on.
    pub(crate) fn enter(&self, script: u32, thread: Option<u32>) {
        let mut state = self.state();
        let kept = thread.and_then(|thread| {
            let at = state.thread_modes.iter().position(|(known, _)| *known == thread)?;
            Some(state.thread_modes.swap_remove(at).1)
        });
        let script = state.script(script);
        script.mode = match (kept, thread) {
            (Some(mode), _) => mode,
            (None, None) => script.after_finish.take().unwrap_or_default(),
            (None, Some(_)) => Mode::Run,
        };
    }

    /// A run of a task ended. A step still under way goes on where the thread next runs, or the host's next call
    /// when it finished.
    pub(crate) fn left(&self, script: u32, thread: Option<u32>, end: RunEnd) {
        let mut state = self.state();
        let mode = std::mem::take(&mut state.script(script).mode);
        if mode == Mode::Run || end == RunEnd::Debugger {
            return;
        }
        match (end, thread) {
            (RunEnd::Door, Some(thread)) => state.thread_modes.push((thread, mode)),
            _ => state.script(script).after_finish = Some(Mode::StepIn),
        }
    }

    /// trace: D203. A task paused: tells the editor.
    pub(crate) fn stopped(&self, thread: u32, procedure: &str) {
        let reason = {
            let mut state = self.state();
            let script = state.script(script_of(thread));
            let (name, event, reason) = (format!("{}: {procedure}", script.name), script.events, script.reason);
            state.paused.retain(|paused| paused.thread != thread);
            state.paused.push(Paused { thread, name, event });
            reason
        };
        self.event(
            "stopped",
            object([("reason", reason.into()), ("threadId", thread.into()), ("allThreadsStopped", false.into())]),
        );
    }

    /// Whether a thread is paused, so a request about it waits for its script to be polled rather than being refused.
    pub(crate) fn is_paused(&self, thread: u32) -> bool {
        self.state().paused.iter().any(|paused| paused.thread == thread)
    }

    /// What the editor told a paused thread, taken: it goes on in the mode the editor asked for. Once the editor has
    /// gone, every thread goes on.
    pub(crate) fn order(&self, thread: u32) -> Option<Order> {
        let mut state = self.state();
        let order = match state.orders.iter().position(|(known, _)| *known == thread) {
            Some(at) => Some(state.orders.swap_remove(at).1),
            None if state.ended => Some(Order::Go),
            None => None,
        };
        // A thread looking at the past (D217) stays paused in the present.
        if matches!(order, Some(Order::Go | Order::Rewind)) {
            state.paused.retain(|paused| paused.thread != thread);
            if state.past.is_some_and(|(known, _)| known == thread) {
                state.past = None;
            }
            if state.paused.is_empty() {
                state.references.clear();
            }
        }
        order
    }

    /// A paused thread is gone, as when its host cancels it (D54).
    pub(crate) fn dropped(&self, thread: u32) {
        let mut state = self.state();
        state.paused.retain(|paused| paused.thread != thread);
        state.orders.retain(|(known, _)| *known != thread);
        state.thread_modes.retain(|(known, _)| *known != thread);
        drop(state);
        self.event("thread", object([("reason", "exited".into()), ("threadId", thread.into())]));
    }

    /// The thread a request is about, from its `threadId`, its frame or its variables reference.
    pub(crate) fn thread_of(&self, request: &Json) -> Option<u32> {
        let arguments = request.get("arguments");
        if let Some(thread) = arguments.get("threadId").count() {
            return Some(thread);
        }
        if let Some(frame) = arguments.get("frameId").count() {
            return Some((frame >> 16) + 1);
        }
        let reference = arguments.get("variablesReference").count()? as usize;
        self.state().references.get(reference.checked_sub(1)?).map(|(thread, _)| *thread)
    }

    // ---- answering ----

    /// Answers the requests that need no paused thread while a task runs, and keeps the rest for later.
    fn answer_while_running(&self) {
        let mut later = Vec::new();
        for request in self.requests() {
            if needs_a_pause(request.get("command").text().unwrap_or("")) {
                later.push(request);
            } else {
                self.answer(&request, None);
            }
        }
        self.put_back(later);
    }

    /// trace: D205. A door's answer: the recorded one, while running again up to an earlier statement, or the door's
    /// own, recorded.
    fn door(
        &self,
        script: u32,
        doors: &dyn DoorCaller,
        door: u32,
        bits: &[u64],
        values: &mut Vec<Value>,
    ) -> DoorAnswer {
        {
            let mut state = self.state();
            let script = state.script(script);
            if script.replayed < script.record.len() {
                let answer = script.record.get(script.replayed).cloned().unwrap_or(DoorAnswer::Plain(0));
                script.replayed += 1;
                values.clear();
                return answer;
            }
        }
        if self.is_quiet() {
            // trace: D217. Looking at the past never reaches the game.
            return DoorAnswer::Mistake("looking at the past reached past what was recorded".to_owned());
        }
        let answer = doors.call_door(door, bits, values);
        let mut state = self.state();
        let script = state.script(script);
        script.record.push(answer.clone());
        script.replayed = script.record.len();
        answer
    }

    /// A statement starts: whether the script pauses here. In the top level, the pause holds up the loading until the
    /// editor moves it on (D215); anywhere else, the task pauses and its host carries on (D203).
    fn line(&self, script: u32, view: &mut DebugView, loading: bool, reader: Reader) -> DebugAction {
        let Some(info) = view.compiled.debug.clone() else { return DebugAction::Continue };
        let Some(site) = info.sites.get(view.site as usize) else { return DebugAction::Continue };
        let depth = view.frames.len();
        let quiet = self.state().quiet;
        if let Some(Quiet { stop, present, .. }) = quiet {
            return self.replay_line(stop, present, depth);
        }
        let reason = {
            let mut state = self.state();
            if state.ended {
                state.script(script).events += 1;
                return DebugAction::Continue;
            }
            let own = state.script(script);
            own.events += 1;
            if let Some(target) = own.target {
                if own.events < target {
                    return DebugAction::Continue;
                }
                own.target = None;
                Some("step")
            } else {
                None
            }
        };
        let reason = if reason.is_some() {
            reason
        } else {
            self.answer_while_running();
            let mut state = self.state();
            if state.ended {
                return DebugAction::Continue;
            }
            if state.pause_asked {
                state.pause_asked = false;
                Some("pause")
            } else {
                let (part, line) = line_in_file(&view.compiled.files, site.line);
                let on_breakpoint = state.breakpoints_in(script, part).contains(&line);
                let own = state.script(script);
                match own.mode {
                    Mode::StepIn => Some("step"),
                    Mode::StepOver(at_most) if depth <= at_most => Some("step"),
                    Mode::StepOut(below) if depth < below => Some("step"),
                    _ if on_breakpoint => {
                        let event = own.events;
                        own.breakpoint_events.push(event);
                        Some("breakpoint")
                    }
                    _ => None,
                }
            }
        };
        let Some(reason) = reason else { return DebugAction::Continue };
        {
            let mut state = self.state();
            let own = state.script(script);
            own.reason = reason;
            own.mode = Mode::Run;
        }
        if loading { self.hold(script, view, reader) } else { DebugAction::Pause }
    }

    /// trace: D217. A statement starts in a quiet replay of the past: it stops at the statement wanted, or at the
    /// present's first, never holding anything up.
    fn replay_line(&self, stop: PastStop, present: u64, depth: usize) -> DebugAction {
        let mut state = self.state();
        let own = state.script(0);
        own.events += 1;
        let events = own.events;
        let stops = events >= present
            || match stop {
                PastStop::At(at) => events >= at,
                PastStop::After(after, mode) => {
                    events > after
                        && match mode {
                            Mode::Run => false,
                            Mode::StepIn => true,
                            Mode::StepOver(at_most) => depth <= at_most,
                            Mode::StepOut(below) => depth < below,
                        }
                }
            };
        if stops {
            if let Some(quiet) = state.quiet.as_mut() {
                quiet.stopped = true;
            }
            state.script(0).reason = "step";
            DebugAction::Pause
        } else {
            DebugAction::Continue
        }
    }

    /// trace: D215. The top level is paused, holding up the loading: the editor looks at it, changes `mut` names, and
    /// moves it on.
    fn hold(&self, script: u32, view: &mut DebugView, reader: Reader) -> DebugAction {
        let thread = top_thread(script);
        let reason = {
            let mut state = self.state();
            let own = state.script(script);
            let (name, event, reason) = (own.name.clone(), own.events, own.reason);
            state.paused.retain(|paused| paused.thread != thread);
            state.paused.push(Paused { thread, name, event });
            reason
        };
        self.event(
            "stopped",
            object([("reason", reason.into()), ("threadId", thread.into()), ("allThreadsStopped", true.into())]),
        );
        // Requests about other scripts' paused threads wait for their own scripts, after the hold.
        let mut theirs = Vec::new();
        let action = loop {
            let Some(request) = self.receive() else { break DebugAction::Continue };
            let about = self.thread_of(&request);
            if about.is_some_and(|about| about != thread && self.is_paused(about)) {
                theirs.push(request);
                continue;
            }
            self.answer(&request, Some(PausedThread { thread, view, reader }));
            match self.order(thread) {
                Some(Order::Go) => {
                    self.enter(script, Some(thread));
                    break DebugAction::Continue;
                }
                Some(Order::Rewind) => break DebugAction::Rewind,
                // The top level, while it loads, is always within the present.
                Some(Order::Past(_) | Order::PastStep(_) | Order::Present) | None => {}
            }
        };
        self.put_back(theirs);
        action
    }

    /// Answers one request from the editor, with the paused thread it's about when there is one.
    #[allow(clippy::too_many_lines)] // one case per DAP request
    pub(crate) fn answer(&self, request: &Json, paused: Option<PausedThread>) {
        let command = request.get("command").text().unwrap_or("");
        let arguments = request.get("arguments");
        match command {
            "setBreakpoints" => return self.set_breakpoints(request),
            "setExceptionBreakpoints" => {
                return self.respond(request, object([("breakpoints", Json::List(Vec::new()))]));
            }
            "threads" => return self.respond(request, self.threads()),
            "pause" => {
                self.state().pause_asked = true;
                return self.respond(request, empty());
            }
            "continue" => {
                // trace: D217. From the past, going on returns to the present, where the thread is paused.
                let past = self.state().past;
                if let Some((thread, _)) = past {
                    self.give(thread, Order::Present);
                    return self.respond(request, object([("allThreadsContinued", false.into())]));
                }
                self.go_all(None, Mode::Run);
                return self.respond(request, object([("allThreadsContinued", true.into())]));
            }
            "disconnect" | "terminate" => {
                let mut state = self.state();
                state.ended = true;
                let threads: Vec<u32> = state.paused.iter().map(|paused| paused.thread).collect();
                state.orders = threads.into_iter().map(|thread| (thread, Order::Go)).collect();
                drop(state);
                return self.respond(request, empty());
            }
            _ if !needs_a_pause(command) => return self.refuse(request, &format!("`{command}` isn't supported")),
            _ => {}
        }
        let wanted = self.thread_of(request).unwrap_or(TOP_LEVEL);
        let script = script_of(wanted);
        let Some(PausedThread { thread, view, reader }) = paused.filter(|paused| paused.thread == wanted) else {
            return self.refuse(request, &format!("`{command}` needs the script paused"));
        };
        let Some(info) = view.compiled.debug.clone() else { return self.refuse(request, "no debug information") };
        let Some(site) = info.sites.get(view.site as usize) else { return self.refuse(request, "no debug site") };
        let frames = frames_of(view, &info.sites, site);
        match command {
            "stackTrace" => {
                let source = |part: Option<&FilePart>| match self.state().file_in(script, part) {
                    (name, Some(path)) => object([("name", name.into()), ("path", path.into())]),
                    (name, None) => object([("name", name.into())]),
                };
                let shown: Vec<Json> = frames
                    .iter()
                    .enumerate()
                    .map(|(index, frame)| {
                        let (part, line) = line_in_file(&view.compiled.files, frame.site.line);
                        object([
                            ("id", frame_id(thread, index).into()),
                            (
                                "name",
                                if self.in_past(thread) {
                                    format!("{} (the past, look-only)", frame.name(view))
                                } else {
                                    frame.name(view)
                                }
                                .into(),
                            ),
                            ("line", line.into()),
                            ("column", 1u32.into()),
                            ("source", source(part)),
                        ])
                    })
                    .collect();
                self.respond(
                    request,
                    object([("stackFrames", Json::List(shown)), ("totalFrames", frames.len().into())]),
                );
            }
            "scopes" => {
                let frame = (arguments.get("frameId").count().unwrap_or(0) & 0xFFFF) as usize;
                let mut state = self.state();
                state.references.push((thread, Reference::Frame(frame)));
                let names = state.references.len();
                // "locals" has the editor open the frame's own names at once.
                let mut scopes = vec![object([
                    ("name", "Names".into()),
                    ("presentationHint", "locals".into()),
                    ("variablesReference", names.into()),
                    ("expensive", false.into()),
                ])];
                if !view.globals.is_empty() && frames.len() > 1 {
                    state.references.push((thread, Reference::TopLevel));
                    scopes.push(object([
                        ("name", "Top level".into()),
                        ("variablesReference", state.references.len().into()),
                        ("expensive", false.into()),
                    ]));
                }
                drop(state);
                self.respond(request, object([("scopes", Json::List(scopes))]));
            }
            "variables" => {
                let names = self.names_of(arguments, &frames);
                let shown: Vec<Json> = names
                    .iter()
                    .map(|(name, base)| {
                        object([
                            ("name", name.name.clone().into()),
                            ("value", value_text(view, name, *base).into()),
                            ("type", view.compiled.types.written(name.type_id).into()),
                            ("variablesReference", 0u32.into()),
                        ])
                    })
                    .collect();
                self.respond(request, object([("variables", Json::List(shown))]));
            }
            "setVariable" if self.in_past(thread) => {
                self.refuse(request, "this is the past, before the game's last call into the script: it can be looked at, not changed (D217)");
            }
            "setVariable" => {
                let wanted = arguments.get("name").text().unwrap_or("");
                let names = self.names_of(arguments, &frames);
                let found = names.iter().find(|(name, _)| name.name == wanted).cloned();
                let changed = match found {
                    Some((name, base)) => {
                        set_value(view, &name, base, arguments.get("value").text().unwrap_or(""), reader)
                    }
                    None => Err(format!("there's no `{wanted}` here")),
                };
                match changed {
                    Ok(value) => self.respond(request, object([("value", value.into())])),
                    Err(why) => self.refuse(request, &why),
                }
            }
            "evaluate" => {
                let wanted = arguments.get("expression").text().unwrap_or("").trim().to_owned();
                let frame = (arguments.get("frameId").count().unwrap_or(0) & 0xFFFF) as usize;
                let found = frames.get(frame).and_then(|frame| {
                    frame.site.names.iter().find(|name| name.name == wanted).map(|name| (name.clone(), frame.base))
                });
                match found {
                    Some((name, base)) => self.respond(
                        request,
                        object([("result", value_text(view, &name, base).into()), ("variablesReference", 0u32.into())]),
                    ),
                    None => self.refuse(request, &format!("there's no `{wanted}` here")),
                }
            }
            "next" | "stepIn" | "stepOut" => {
                let depth = view.frames.len();
                let mode = match command {
                    "next" => Mode::StepOver(depth),
                    "stepIn" => Mode::StepIn,
                    _ => Mode::StepOut(depth),
                };
                if self.in_past(thread) {
                    self.give(thread, Order::PastStep(mode));
                } else {
                    self.go_all(Some(thread), mode);
                }
                self.respond(request, empty());
            }
            _ => self.step_back(request, thread),
        }
    }

    /// Every paused thread goes on: `stepping`, when given, in `mode`, and the rest as they were going.
    fn go_all(&self, stepping: Option<u32>, mode: Mode) {
        let mut state = self.state();
        let threads: Vec<u32> = state.paused.iter().map(|paused| paused.thread).collect();
        state.thread_modes.retain(|(thread, _)| !threads.contains(thread));
        if let Some(thread) = stepping {
            state.thread_modes.push((thread, mode));
        }
        state.orders.retain(|(thread, _)| !threads.contains(thread));
        state.orders.extend(threads.iter().map(|thread| (*thread, Order::Go)));
        drop(state);
        if let Some(stepping) = stepping {
            for thread in threads.into_iter().filter(|thread| *thread != stepping) {
                self.event("continued", object([("threadId", thread.into()), ("allThreadsContinued", false.into())]));
            }
        }
    }

    /// trace: D205. Back one statement, or back to the last breakpoint paused at before this one, as far back as the
    /// host's last call or resume, unless the host runs the script again from its start.
    fn step_back(&self, request: &Json, thread: u32) {
        let mut state = self.state();
        let script = script_of(thread);
        let in_past = state.past.filter(|(known, _)| *known == thread).map(|(_, event)| event);
        let events = state.script(script).events;
        let now = in_past.unwrap_or_else(|| {
            state.paused.iter().find(|paused| paused.thread == thread).map_or(events, |paused| paused.event)
        });
        if now <= 1 {
            drop(state);
            return self.refuse(request, "this is the script's first statement, so there's nothing before it");
        }
        let to = if request.get("command").text() == Some("stepBack") {
            now - 1
        } else {
            state.script(script).breakpoint_events.iter().copied().filter(|event| *event < now).max().unwrap_or(1)
        };
        state.thread_modes.retain(|(known, _)| *known != thread);
        state.orders.retain(|(known, _)| *known != thread);
        // trace: D205, D217. Within the host's last call or resume, the script goes back and can go on from there;
        // before it, in a game, the past is only looked at. A host that runs the whole script again reaches anywhere.
        let earliest = state.script(script).earliest;
        if in_past.is_none() && (state.runs_again || to > earliest) {
            state.script(script).rewind_to = Some(to);
            state.orders.push((thread, Order::Rewind));
        } else {
            state.orders.push((thread, Order::Past(to)));
        }
        drop(state);
        self.respond(request, empty());
    }

    /// Gives a paused thread an order, in place of any it had.
    fn give(&self, thread: u32, order: Order) {
        let mut state = self.state();
        state.orders.retain(|(known, _)| *known != thread);
        state.orders.push((thread, order));
    }

    /// Each script's top level, and every task paused: the threads an editor shows (D51).
    fn threads(&self) -> Json {
        let state = self.state();
        let mut threads = Vec::new();
        for (number, script) in &state.scripts {
            threads.push(object([("id", top_thread(*number).into()), ("name", script.name.clone().into())]));
        }
        if threads.is_empty() {
            threads.push(object([("id", TOP_LEVEL.into()), ("name", "script".into())]));
        }
        for paused in state.paused.iter().filter(|paused| (paused.thread - 1) % STRIDE != 0) {
            threads.push(object([("id", paused.thread.into()), ("name", paused.name.clone().into())]));
        }
        object([("threads", Json::List(threads))])
    }

    fn set_breakpoints(&self, request: &Json) {
        let lines: Vec<u32> = request
            .at(&["arguments", "breakpoints"])
            .list()
            .iter()
            .filter_map(|breakpoint| breakpoint.get("line").count())
            .collect();
        let verified: Vec<Json> =
            lines.iter().map(|line| object([("verified", true.into()), ("line", (*line).into())])).collect();
        // Kept by the file the editor set them in; a script whose file is that path takes it as its own.
        let file = request.at(&["arguments", "source", "path"]).text().map(str::to_owned);
        let mut state = self.state();
        state.breakpoints.retain(|(known, _)| *known != file);
        state.breakpoints.push((file.clone(), lines));
        if let Some(file) = file {
            for script in state.scripts.values_mut() {
                if script.path.is_none() && same_file(&file, &script.name, None) {
                    script.path = Some(file.clone());
                }
            }
        }
        drop(state);
        self.respond(request, object([("breakpoints", Json::List(verified))]));
    }

    /// The names a `variables` or `setVariable` request's reference names, each with its frame's registers' start.
    fn names_of(&self, arguments: &Json, frames: &[PausedFrame]) -> Vec<(DebugName, usize)> {
        let reference = arguments.get("variablesReference").count().unwrap_or(0) as usize;
        let state = self.state();
        match state.references.get(reference.wrapping_sub(1)).map(|(_, reference)| *reference) {
            Some(Reference::Frame(frame)) => frames
                .get(frame)
                .map(|frame| {
                    frame
                        .site
                        .names
                        .iter()
                        .filter(|name| {
                            frames.len() == 1
                                || frame.site.procedure.is_none()
                                || !matches!(name.place, DebugPlace::Global(_))
                        })
                        .map(|name| (name.clone(), frame.base))
                        .collect()
                })
                .unwrap_or_default(),
            Some(Reference::TopLevel) => frames
                .first()
                .map(|frame| {
                    frame
                        .site
                        .names
                        .iter()
                        .filter(|name| matches!(name.place, DebugPlace::Global(_)))
                        .map(|name| (name.clone(), frame.base))
                        .collect()
                })
                .unwrap_or_default(),
            None => Vec::new(),
        }
    }
}

/// A frame of a paused script: the statement it's at, and where its registers start.
#[derive(Clone)]
struct PausedFrame {
    site: DebugSite,
    base: usize,
}

impl PausedFrame {
    fn name(&self, view: &DebugView) -> String {
        match self.site.procedure {
            Some(procedure) => view
                .compiled
                .procedures
                .get(procedure as usize)
                .map_or_else(|| "?".to_owned(), |found| found.name.clone()),
            None => "top level".to_owned(),
        }
    }
}

/// The paused script's frames, innermost first: each call's statement is the last one started before the call.
fn frames_of(view: &DebugView, sites: &[DebugSite], site: &DebugSite) -> Vec<PausedFrame> {
    let mut frames = vec![PausedFrame { site: site.clone(), base: view.base }];
    for frame in view.frames.iter().rev() {
        let return_pc = u32::try_from(frame.return_pc()).unwrap_or(u32::MAX);
        let before = sites.partition_point(|known| known.pc < return_pc);
        if let Some(found) = before.checked_sub(1).and_then(|at| sites.get(at)) {
            frames.push(PausedFrame { site: found.clone(), base: frame.base() });
        }
    }
    frames
}

/// A name's value, written as a script's `{name}` shows it (D12).
fn value_text(view: &DebugView, name: &DebugName, base: usize) -> String {
    let types = &view.compiled.types;
    let slot = match name.place {
        DebugPlace::Register(register) => view.stack.get(base + usize::from(register)).copied(),
        DebugPlace::Global(global) => view.globals.get(usize::from(global)).copied(),
        DebugPlace::Fields(first) => {
            let Some(Type::Record(record)) = Some(types.get(name.type_id)) else { return "?".to_owned() };
            let Some(record) = types.records.get(*record as usize) else { return "?".to_owned() };
            let fields: Vec<String> = record
                .fields
                .iter()
                .enumerate()
                .map(|(index, (field, field_type))| {
                    let slot = view.stack.get(base + usize::from(first) + index).copied().unwrap_or(0);
                    let mut out = String::new();
                    let _ = crate::vm::show::show(
                        slot,
                        *field_type,
                        types,
                        view.heap,
                        &view.compiled.layouts,
                        4096,
                        &mut out,
                    );
                    format!("{field}: {out}")
                })
                .collect();
            return format!("{}[{}]", record.name, fields.join(", "));
        }
    };
    let Some(slot) = slot else { return "(not made yet)".to_owned() };
    let mut out = String::new();
    match crate::vm::show::show(slot, name.type_id, types, view.heap, &view.compiled.layouts, 4096, &mut out) {
        Ok(()) => out,
        Err(_) => "(not made yet)".to_owned(),
    }
}

/// trace: D204. Changes a `mut` name while paused, as a `<-` there would: the value written as a script writes a value,
/// of any type, checked as a value given to the name is, units and limits included. A change that would be refused
/// isn't made, and says why in Lohk's words.
fn set_value(
    view: &mut DebugView,
    name: &DebugName,
    base: usize,
    written: &str,
    reader: Reader,
) -> Result<String, String> {
    if !name.mutable {
        return Err(format!("`{}` isn't `mut`, so it never changes (D2, D204)", name.name));
    }
    let compiled = view.compiled;
    if !compiled.types.says_what_it_holds(name.type_id) {
        // trace: D239. Nothing in the script ever says what an empty `{}` or a `Maybe.none` holds.
        return Err(format!(
            "nothing in the script says what `{}` holds, so there's nothing it could be given",
            name.name
        ));
    }
    let wanted = compiled.types.written(name.type_id);
    let value = reader(written.trim(), &wanted)
        .map_err(|why| format!("`{}` holds {}: {why}", name.name, compiled.types.describe(name.type_id)))?;
    let Some(crossing) = name.crossing.as_ref() else {
        return Err(format!("`{}` can't be changed here", name.name));
    };
    let crossed = |error: crate::vm::crossing::CrossingError| match error {
        crate::vm::crossing::CrossingError::Heap(_) => "the script's memory cap is reached".to_owned(),
        _ => format!("this can't go into `{}`", name.name),
    };
    if let DebugPlace::Fields(first) = name.place {
        // A record kept in registers, field by field: each a plain number.
        let (Value::Record(fields), crate::compile::bytecode::Crossing::Record { fields: crossings, .. }) =
            (&value, crossing)
        else {
            return Err(format!("this can't go into `{}`", name.name));
        };
        for (index, (field, (_, field_crossing))) in fields.iter().zip(crossings).enumerate() {
            let slot =
                crate::vm::crossing::to_slot(field, field_crossing, view.heap, &compiled.layouts).map_err(crossed)?;
            if let Some(place) = view.stack.get_mut(base + usize::from(first) + index) {
                *place = slot;
            }
        }
        return Ok(value_text(view, name, base));
    }
    let slot = crate::vm::crossing::to_slot(&value, crossing, view.heap, &compiled.layouts).map_err(crossed)?;
    // A ranged number's own `min:` and `max:` aren't in its written type, so they're checked as a value landing in
    // the name is (D107, D115).
    let landed = match limits_of(&compiled.types, name.type_id) {
        Some(limits) if limits.kind == LimitKind::Whole => {
            crate::vm::numbers::land_whole(slot, &limits, &compiled.types, view.heap)
        }
        Some(limits) if limits.kind == LimitKind::Exact => {
            crate::vm::numbers::land_exact(slot, &limits, &compiled.types, view.heap)
        }
        Some(limits) => crate::vm::machine::land(slot, &limits, 0).map_err(|(stop, _)| stop),
        None => Ok(slot),
    };
    let slot = match landed {
        Ok(slot) => slot,
        Err(stop) => {
            if crossing.is_reference() {
                view.heap.release(slot, &compiled.layouts);
            }
            let why = match stop {
                crate::vm::machine::Stop::CheckFailed { what, .. } => what,
                _ => "it doesn't fit".to_owned(),
            };
            return Err(format!("`{}` is `{wanted}`: {why}", name.name));
        }
    };
    let Some(place) = slot_of(view, name, base) else {
        if crossing.is_reference() {
            view.heap.release(slot, &compiled.layouts);
        }
        return Err(format!("`{}` isn't made yet", name.name));
    };
    let old = std::mem::replace(place, slot);
    if crossing.is_reference() {
        view.heap.release(old, &compiled.layouts);
    }
    Ok(value_text(view, name, base))
}

/// A ranged number's limits, under its unit when it has one.
fn limits_of(
    types: &crate::check::types::TypeTable,
    id: crate::check::types::TypeId,
) -> Option<crate::check::types::Limits> {
    let mut id = id;
    for _ in 0..4 {
        if let Some(limits) = types.limits(id) {
            return Some(limits);
        }
        match types.get(id) {
            Type::Measured { base, .. } | Type::Ranged { base, .. } => id = *base,
            _ => return None,
        }
    }
    None
}

/// Where a name's value lives, to change it.
fn slot_of<'v>(view: &'v mut DebugView, name: &DebugName, base: usize) -> Option<&'v mut u64> {
    match name.place {
        DebugPlace::Register(register) => view.stack.get_mut(base + usize::from(register)),
        DebugPlace::Global(global) => view.globals.get_mut(usize::from(global)),
        DebugPlace::Fields(_) => None,
    }
}

/// The doors as a script compiled for the debugger calls them: each answer recorded, or the recorded one used, and
/// each statement's start handed to the debugger.
pub(crate) struct DebugCaller<'a> {
    pub doors: &'a dyn DoorCaller,
    pub debugger: &'a Debugger,
    /// The script's top level is running, while it loads (D215).
    pub loading: bool,
    pub reader: Reader<'a>,
    /// The script's number in its debugger.
    pub script: u32,
}

impl DoorCaller for DebugCaller<'_> {
    fn call_door(&self, door: u32, bits: &[u64], values: &mut Vec<Value>) -> DoorAnswer {
        self.debugger.door(self.script, self.doors, door, bits, values)
    }

    fn debug_line(&self, view: &mut DebugView) -> DebugAction {
        self.debugger.line(self.script, view, self.loading, self.reader)
    }
}
