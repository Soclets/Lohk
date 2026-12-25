//! The `lohk` command: checks a script, and runs it with the test host (D47, tests/README.md).
//!
//! ```text
//! lohk run FILE.lohk                     load the script with the test host's doors, then make the calls in calls.txt
//! lohk check FILE.lohk                   check the script against the test host's doors, without running it
//! lohk build FILE.lohk... [-o OUT.lohkc] compile scripts for the test host's doors into one `.lohkc` file (D141, D153)
//! lohk run FILE.lohkc [NAME]             load the script named NAME, or the file's only one, and run it the same way
//! lohk keygen NAME                       make a key pair for signing: NAME.public for hosts, NAME.secret (D169)
//! lohk debug                             Lohk's debugger for an editor, speaking DAP on standard input and output (D202)
//! ```
//!
//! `lohk build` takes `--sign NAME.secret` to sign what it writes, and `lohk run` takes `--key NAME.public` to load
//! only a file signed with the matching key, as a host that requires signatures does (D169, D175).
//!
//! `NAME.secret` signs scripts as the game: anyone who has it can. `lohk keygen` writes it readable by its owner only;
//! keep it on the machine that builds the game's scripts, and never commit it to a repository or ship it. Hosts get
//! `NAME.public`.
//!
//! The test host's doors are a convention for tests, not part of Lohk: `show_msg`, `show_msg.same_line`, `ask`,
//! `rand` and `wait`. `ask` reads standard input, `rand` reads `random.txt` and the calls come from `calls.txt`,
//! both beside the script.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![warn(clippy::pedantic)]

use std::collections::VecDeque;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use lohk::syntax::lexer::plain_digits;
use lohk::syntax::tree::{Entry, ExpressionKind, Item, StatementKind, UnaryOperator};
use lohk::{Argument, Called, Doors, Error, Limits, MessageKind, PausedBy, Script, Value};
use lohk_command::{Output, test_doors, with};

/// tests/README.md: the test host gives every script a step budget of 1,000,000 and a memory cap of 64 MB.
const LIMITS: Limits = Limits { steps: 1_000_000, memory: 64 * 1024 * 1024 };

/// A plain value in a call written in `calls.txt`.
fn plain_value(expression: &lohk::syntax::tree::Expression) -> Option<Value> {
    match &expression.kind {
        ExpressionKind::Int(digits) => plain_digits(digits).parse().ok().map(Value::Int),
        ExpressionKind::BinRat { text, .. } => plain_digits(text).parse().ok().map(Value::BinRat),
        ExpressionKind::Bool(flag) => Some(Value::Bool(*flag)),
        ExpressionKind::Text(text) => Some(Value::Text((*text).to_owned())),
        ExpressionKind::Unary { operator: UnaryOperator::Negate, operand } => match &operand.kind {
            ExpressionKind::Int(digits) => format!("-{}", plain_digits(digits)).parse().ok().map(Value::Int),
            ExpressionKind::BinRat { text, .. } => format!("-{}", plain_digits(text)).parse().ok().map(Value::BinRat),
            _ => None,
        },
        _ => None,
    }
}

fn procedure_name(expression: &lohk::syntax::tree::Expression) -> Option<String> {
    match &expression.kind {
        ExpressionKind::Name(name) => Some((*name).to_owned()),
        ExpressionKind::Member { receiver, name, .. } => Some(format!("{}.{}", procedure_name(receiver)?, name.text)),
        _ => None,
    }
}

/// Reads one line of `calls.txt`: a Lohk call with plain values, as `on_hit(10)` or `heal(1, by: 5)`.
fn read_call(line: &str) -> Option<(String, Vec<Argument>)> {
    let script = lohk::syntax::parser::parse(line).ok()?;
    let [Item::Statement(statement)] = script.items.as_slice() else { return None };
    let StatementKind::Expression(expression) = &statement.kind else { return None };
    let (callee, arguments) = expression.kind.as_call()?;
    let name = procedure_name(callee)?;
    let arguments = arguments
        .iter()
        .map(|Entry { label, value }| {
            Some(Argument { label: label.as_ref().map(|label| label.text.to_owned()), value: plain_value(value)? })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((name, arguments))
}

/// The exit status for a message's kind, after Unio's (Unio D56, D82), until Lohk's own are decided.
fn status_of(kind: MessageKind) -> u8 {
    match kind {
        MessageKind::Refused => 1,
        MessageKind::NotBuiltYet | MessageKind::NotDesignedYet => 3,
        MessageKind::CheckFailed | MessageKind::LimitReached => 4,
        MessageKind::Failed => 5,
        MessageKind::Internal => 7,
    }
}

fn report(error: &Error, output: &Mutex<Output>) -> ExitCode {
    with(output, Output::close_line);
    eprint!("{error}");
    ExitCode::from(match error {
        Error::Refused(messages) => {
            // A script with refusals exits with 1, even when other stops came too (Unio D148).
            messages.list.iter().map(|message| status_of(message.kind)).min().unwrap_or(1)
        }
        Error::Stopped(message) => status_of(message.kind),
        Error::Failed(_) => 5,
    })
}

const USAGE: &str = "usage: lohk run FILE.lohk, lohk check FILE.lohk, lohk build FILE.lohk... [-o OUT.lohkc] [--sign KEY.secret], lohk run FILE.lohkc [NAME] [--key KEY.public], lohk keygen NAME, or lohk debug (for an editor, speaking DAP)";

/// The test host's doors, and the one for files, which gives the ones in a script's own folder and the folders in it (D276,
/// D281).
fn doors_for(output: &Arc<Mutex<Output>>, random: Vec<i64>, folder: &Path) -> Result<Doors, lohk::Message> {
    let mut doors = test_doors(output, random)?;
    doors.open_folder(folder)?;
    Ok(doors)
}

/// What one run of a script under the debugger ended with: an exit status, as `lohk run`'s.
fn debug_run(debugger: &lohk::debug::Debugger, path: &str, source: &str, folder: &Path) -> u8 {
    let random: Vec<i64> = std::fs::read_to_string(folder.join("random.txt"))
        .map(|text| text.lines().filter_map(|line| line.trim().parse().ok()).collect())
        .unwrap_or_default();
    let input: VecDeque<String> = std::fs::read_to_string(folder.join("input.txt"))
        .map(|text| text.lines().map(str::to_owned).collect())
        .unwrap_or_default();
    let shown = debugger.clone();
    let ended = debugger.clone();
    let mut output = Output::default();
    output.sink = Some(Arc::new(move |text: &str| shown.output(text)));
    output.input = Some(input);
    output.at_end = Some(Arc::new(move || ended.finish(0)));
    let output = Arc::new(Mutex::new(output));
    let doors = match doors_for(&output, random, folder) {
        Ok(doors) => doors,
        Err(message) => {
            debugger.event(
                "output",
                lohk::json::object([("category", "stderr".into()), ("output", message.to_string().into())]),
            );
            return 7;
        }
    };
    let fail = |error: &Error| -> u8 {
        if debugger.wants_another_run() || debugger.ended() {
            return 0;
        }
        debugger
            .event("output", lohk::json::object([("category", "stderr".into()), ("output", error.to_string().into())]));
        match error {
            Error::Refused(messages) => messages.list.iter().map(|message| status_of(message.kind)).min().unwrap_or(1),
            Error::Stopped(message) => status_of(message.kind),
            Error::Failed(_) => 5,
        }
    };
    let mut script = match Script::load_for_debugger(path, source, &doors, LIMITS, debugger) {
        Ok(script) => script,
        Err(error) => return fail(&error),
    };
    if debugger.ended() {
        return 0;
    }
    let calls = std::fs::read_to_string(folder.join("calls.txt")).unwrap_or_default();
    for line in calls.lines().filter(|line| !line.trim().is_empty()) {
        let Some((name, arguments)) = read_call(line) else { return 6 };
        let mut called = script.call_values(&name, &arguments);
        // The test host resumes a script a door paused at once; one the debugger paused goes on once the editor says
        // so, which is all there is to wait for (D203).
        while let Ok(Called::Paused(task)) = called {
            called = if script.paused_by(task) == Some(PausedBy::Debugger) {
                if !debugger.wait() {
                    return 0;
                }
                script.resume_debugged_values(task)
            } else {
                script.resume_with_value(task, &Value::Nothing)
            };
        }
        if debugger.ended() {
            return 0;
        }
        if let Err(error) = called {
            return fail(&error);
        }
    }
    0
}

/// trace: D202, D205. `lohk debug`: Lohk's debugger for an editor, speaking DAP over standard input and output. The
/// editor's `launch` names the script, which runs as `lohk run` runs it; stepping back runs it again from its start.
fn debug_command() -> ExitCode {
    let debugger = lohk::debug::Debugger::new(std::io::BufReader::new(std::io::stdin()), std::io::stdout());
    let Ok(launch) = debugger.start() else { return ExitCode::SUCCESS };
    let Some(path) = launch.program else {
        debugger.event(
            "output",
            lohk::json::object([
                ("category", "stderr".into()),
                ("output", "lohk debug: `launch` names no `program`\n".into()),
            ]),
        );
        debugger.finish(6);
        return ExitCode::from(6);
    };
    let Ok(source) = std::fs::read_to_string(&path) else {
        debugger.event(
            "output",
            lohk::json::object([
                ("category", "stderr".into()),
                ("output", format!("lohk: `{path}` can't be read\n").into()),
            ]),
        );
        debugger.finish(2);
        return ExitCode::from(2);
    };
    let folder = Path::new(&path).parent().unwrap_or(Path::new(".")).to_path_buf();
    // trace: D205. Going back before a call runs the whole script again from its start, its calls and all.
    debugger.can_run_again();
    loop {
        debugger.begin_run();
        let status = debug_run(&debugger, &path, &source, &folder);
        if debugger.wants_another_run() {
            continue;
        }
        if !debugger.ended() {
            debugger.finish(i64::from(status));
        }
        return ExitCode::from(status);
    }
}

/// Takes `flag` and the value after it out of the arguments, when they're there.
fn take_option(arguments: &mut Vec<String>, flag: &str) -> Result<Option<String>, ExitCode> {
    let Some(at) = arguments.iter().position(|argument| argument == flag) else { return Ok(None) };
    if at + 1 >= arguments.len() {
        eprintln!("lohk: `{flag}` is followed by a file\n{USAGE}");
        return Err(ExitCode::from(6));
    }
    let value = arguments.remove(at + 1);
    arguments.remove(at);
    Ok(Some(value))
}

/// 32 bytes from the system's randomness, for a key or a signature (D175).
fn randomness() -> Result<[u8; 32], ExitCode> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).map_err(|error| {
        eprintln!("lohk: the system's randomness can't be read: {error}");
        ExitCode::from(2)
    })?;
    Ok(bytes)
}

/// Writes a key, a secret one readable and writable by its owner only (on Unix, permissions 600), made new so
/// another's file is never written over.
fn write_key(path: &str, bytes: &[u8], secret: bool) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if secret {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    #[cfg(not(unix))]
    let _ = secret;
    options.open(path)?.write_all(bytes)
}

/// trace: D169, D175. `lohk keygen NAME`: an ML-DSA-44 key pair, the public key for hosts and the secret one for the
/// build that signs, which stays on the developer's machine.
fn keygen_command(name: &str) -> ExitCode {
    let seed = match randomness() {
        Ok(seed) => seed,
        Err(code) => return code,
    };
    let (public, secret) = lohk::host::signing::keys_from_seed(&seed);
    for (path, bytes, secret) in [(format!("{name}.public"), public, false), (format!("{name}.secret"), secret, true)] {
        if let Err(error) = write_key(&path, &bytes, secret) {
            eprintln!("lohk: `{path}` can't be written: {error}");
            return ExitCode::from(2);
        }
    }
    // A secret key that leaks lets anyone sign scripts as the game: it stays on the machine that builds them.
    eprintln!(
        "lohk: `{name}.secret` signs scripts as your game. Keep it on the machine that builds them, readable by you \
         alone, and never commit it or ship it; hosts get `{name}.public`."
    );
    ExitCode::SUCCESS
}

/// The nearest folder every one of these scripts is in, which is the top one for what they use (D281): a script's own, when
/// there's one script.
fn folder_of_all(scripts: &[&String]) -> std::path::PathBuf {
    let folder = |path: &String| Path::new(path).parent().unwrap_or(Path::new("")).to_path_buf();
    let mut all = scripts.first().map(|path| folder(path)).unwrap_or_default();
    for path in scripts {
        while !folder(path).starts_with(&all) && all.pop() {}
    }
    all
}

/// trace: D141, D153. `lohk build`: one script to `FILE.lohkc` beside it, or several, as a bundle, to `-o`.
fn build_command(paths: &[String]) -> ExitCode {
    let mut paths = paths.to_vec();
    let secret = match take_option(&mut paths, "--sign") {
        Ok(secret) => secret,
        Err(code) => return code,
    };
    let (scripts, out): (Vec<&String>, Option<&String>) = match paths.iter().position(|path| path == "-o") {
        Some(at) => (paths.iter().take(at).collect(), paths.get(at + 1)),
        None => (paths.iter().collect(), None),
    };
    let out = match (out, scripts.as_slice()) {
        (Some(out), _) => out.clone(),
        (None, [only]) => Path::new(only.as_str()).with_extension("lohkc").display().to_string(),
        _ => {
            eprintln!("lohk: several scripts build into one bundle, named with `-o OUT.lohkc`\n{USAGE}");
            return ExitCode::from(6);
        }
    };
    let mut sources = Vec::with_capacity(scripts.len());
    for path in &scripts {
        let Ok(source) = std::fs::read_to_string(path.as_str()) else {
            eprintln!("lohk: `{path}` can't be read");
            return ExitCode::from(2);
        };
        sources.push(source);
    }
    let output = Arc::new(Mutex::new(Output::default()));
    let doors = match doors_for(&output, Vec::new(), &folder_of_all(&scripts)) {
        Ok(doors) => doors,
        Err(message) => {
            eprint!("{message}");
            return ExitCode::from(7);
        }
    };
    let named: Vec<(&str, &str)> =
        scripts.iter().map(|path| path.as_str()).zip(sources.iter().map(String::as_str)).collect();
    let built = lohk::build(&named, &doors).and_then(|bytes| match &secret {
        // trace: D169. Signed with the developer's secret key, when one is given.
        Some(secret) => {
            let key = std::fs::read(secret).unwrap_or_default();
            let random = randomness().unwrap_or_default();
            lohk::host::signing::sign(&bytes, &key, &random)
                .map_err(|message| Error::Refused(lohk::Messages::one(message)))
        }
        None => Ok(bytes),
    });
    match built {
        Ok(bytes) => match std::fs::write(&out, bytes) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("lohk: `{out}` can't be written: {error}");
                ExitCode::from(2)
            }
        },
        Err(error) => report(&error, &output),
    }
}

/// Whether a file is a compiled script, by its extension (D153).
fn is_compiled(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|extension| extension.eq_ignore_ascii_case("lohkc"))
}

/// trace: D169. Loads only a file signed with the secret key matching the public key in `key`.
fn require_key(doors: &mut Doors, key: &str) -> Result<(), ExitCode> {
    let Ok(public) = std::fs::read(key) else {
        eprintln!("lohk: `{key}` can't be read");
        return Err(ExitCode::from(2));
    };
    doors.require_signature(&public).map_err(|message| {
        eprint!("{}", message.text());
        ExitCode::from(7)
    })
}

#[allow(clippy::too_many_lines)] // each command's arguments, read in turn
fn main() -> ExitCode {
    let mut arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.first().map(String::as_str) == Some("debug") {
        return debug_command();
    }
    if arguments.first().map(String::as_str) == Some("build") && arguments.len() > 1 {
        return build_command(arguments.get(1..).unwrap_or(&[]));
    }
    if let [command, name] = arguments.as_slice()
        && command == "keygen"
    {
        return keygen_command(name);
    }
    // trace: D186. For the test runner's check, which runs every test with names letting go of their values early
    // and without it, and compares them: not for hosts or scripters, so it isn't in the usage.
    let without_letting_go_early = arguments.iter().any(|argument| argument == "--without-letting-go-early");
    arguments.retain(|argument| argument != "--without-letting-go-early");
    let key = match take_option(&mut arguments, "--key") {
        Ok(key) => key,
        Err(code) => return code,
    };
    let (command, path, wanted) = match arguments.as_slice() {
        [command, path] => (command, path, None),
        [command, path, name] if command == "run" && is_compiled(path) => (command, path, Some(name)),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(6);
        }
    };
    if command != "run" && command != "check" {
        eprintln!("lohk: `{command}` isn't a command\n{USAGE}");
        return ExitCode::from(6);
    }
    let compiled = is_compiled(path);
    let (source, bytes) = if compiled {
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("lohk: `{path}` can't be read");
            return ExitCode::from(2);
        };
        (String::new(), bytes)
    } else {
        let Ok(source) = std::fs::read_to_string(path) else {
            eprintln!("lohk: `{path}` can't be read");
            return ExitCode::from(2);
        };
        (source, Vec::new())
    };
    let folder = Path::new(path).parent().unwrap_or(Path::new("."));
    let random: Vec<i64> = std::fs::read_to_string(folder.join("random.txt"))
        .map(|text| text.lines().filter_map(|line| line.trim().parse().ok()).collect())
        .unwrap_or_default();
    let output = Arc::new(Mutex::new(Output::default()));
    let mut doors = match doors_for(&output, random, folder) {
        Ok(doors) => doors,
        Err(message) => {
            eprint!("{message}");
            return ExitCode::from(7);
        }
    };
    if let Some(key) = key
        && let Err(code) = require_key(&mut doors, &key)
    {
        return code;
    }
    if command == "check" && !compiled {
        return match Script::check(path, &source, &doors) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => report(&error, &output),
        };
    }
    let loaded = if compiled {
        // A file with one script runs it; a bundle runs the one named.
        let name = match (wanted, lohk::names(&bytes, &doors)) {
            (Some(name), _) => name.clone(),
            (None, Ok(names)) if names.len() == 1 => names.into_iter().next().unwrap_or_default(),
            (None, Ok(names)) => {
                eprintln!("lohk: `{path}` holds {} scripts; say which: {}", names.len(), names.join(", "));
                return ExitCode::from(6);
            }
            (None, Err(error)) => return report(&error, &output),
        };
        Script::load_compiled(&bytes, &name, &doors, LIMITS)
    } else if without_letting_go_early {
        Script::load_without_letting_go_early(path, &source, &doors, LIMITS)
    } else {
        Script::load(path, &source, &doors, LIMITS)
    };
    let mut script = match loaded {
        Ok(script) => script,
        Err(error) => return report(&error, &output),
    };
    let calls = std::fs::read_to_string(folder.join("calls.txt")).unwrap_or_default();
    for line in calls.lines().filter(|line| !line.trim().is_empty()) {
        let Some((name, arguments)) = read_call(line) else {
            with(&output, Output::close_line);
            eprintln!("lohk: `{line}` in calls.txt isn't a call with plain values");
            return ExitCode::from(6);
        };
        let mut called = script.call_values(&name, &arguments);
        // The test host resumes a paused script at once.
        while let Ok(Called::Paused(task)) = called {
            called = script.resume_with_value(task, &Value::Nothing);
        }
        if let Err(error) = called {
            return report(&error, &output);
        }
    }
    ExitCode::SUCCESS
}
