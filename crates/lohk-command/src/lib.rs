//! The test host's doors (tests/README.md), shared by the `lohk` command, which runs scripts with them, and Lohk's
//! language server, which checks a script no `.d.lohk` file covers against them, as the Run button runs it (D200).
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![warn(clippy::pedantic)]

use std::collections::VecDeque;
use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};

use lohk::{Doors, Message, Pause};

/// Where shown text goes, when it isn't standard output: the debugger's console (D202).
pub type Sink = Arc<dyn Fn(&str) + Send + Sync>;

/// What the test host prints to, remembering whether its last line is still open.
#[derive(Default)]
pub struct Output {
    line_open: bool,
    /// Where shown text goes instead of standard output, when debugging (D202).
    pub sink: Option<Sink>,
    /// The lines `ask` reads, when not standard input: `input.txt`, when debugging.
    pub input: Option<VecDeque<String>>,
    /// What's done before `ask` ends the script for want of input, when debugging.
    pub at_end: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl Output {
    pub fn show(&mut self, text: &str, end_line: bool) {
        if let Some(sink) = &self.sink {
            sink(&if end_line { format!("{text}\n") } else { text.to_owned() });
            self.line_open = !end_line;
            return;
        }
        let mut out = std::io::stdout().lock();
        // A closed pipe means nobody is reading; the script carries on regardless.
        let _ = out.write_all(text.as_bytes());
        if end_line {
            let _ = out.write_all(b"\n");
        }
        let _ = out.flush();
        self.line_open = !end_line;
    }

    /// Ends a line left open, so a message never starts mid-line (Unio D104).
    pub fn close_line(&mut self) {
        if self.line_open {
            self.show("", true);
        }
    }
}

pub fn with<T, R>(shared: &Mutex<T>, change: impl FnOnce(&mut T) -> R) -> Option<R> {
    shared.lock().ok().map(|mut guard| change(&mut guard))
}

/// The test host's doors, as tests/README.md describes them.
///
/// # Errors
///
/// Only if Lohk refuses one of them, which would be a bug.
pub fn test_doors(output: &Arc<Mutex<Output>>, random: Vec<i64>) -> Result<Doors, Message> {
    let mut doors = Doors::new();
    let shown = Arc::clone(output);
    doors.add("show_msg", move |text: String| {
        with(&shown, |output| output.show(&text, true));
    })?;
    let shown = Arc::clone(output);
    doors.add("show_msg.same_line", move |text: String| {
        with(&shown, |output| output.show(&text, false));
    })?;
    let shown = Arc::clone(output);
    doors.add("ask", move |question: String| -> String {
        with(&shown, |output| output.show(&question, false));
        // When debugging, the lines come from `input.txt`; with none left, the script ends as it does below.
        match with(&shown, |output| output.input.as_mut().map(VecDeque::pop_front)).flatten() {
            Some(Some(line)) => return line,
            Some(None) => {
                if let Some(at_end) = with(&shown, |output| output.at_end.clone()).flatten() {
                    at_end();
                }
                std::process::exit(0);
            }
            None => {}
        }
        let mut line = String::new();
        match std::io::stdin().lock().read_line(&mut line) {
            // With no more input, the script ends there, quietly, with status 0.
            Ok(0) | Err(_) => std::process::exit(0),
            Ok(_) => {}
        }
        if line.ends_with('\n') {
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
        }
        line
    })?;
    let numbers = Mutex::new(VecDeque::from(random));
    doors
        .add("rand", move |low: i64, _high: i64| -> i64 {
            with(&numbers, VecDeque::pop_front).flatten().unwrap_or(low)
        })?
        .labels(["from", "to"])?;
    doors.add("wait", |_seconds: i64| Pause::<()>::new())?.labels(["seconds"])?;
    Ok(doors)
}
