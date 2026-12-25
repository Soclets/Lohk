//! Lohk's benchmark host: runs the benchmarks of D57 by the rules of D58, and writes `bench/RESULTS.md`.
//!
//! ```text
//! lohk-bench report [--runs N] [--variant LABEL=PATH]...   run everything and write bench/RESULTS.md
//! lohk-bench lohk FILE ARGUMENT WARMUPS RUNS                one benchmark on Lohk, as the report runs it
//! lohk-bench patrol COUNT ROUNDS                            the patrolling-scripts benchmark on Lohk
//! lohk-bench pandemic FILE DAYS WARMUPS RUNS               the pandemic simulator on Lohk, with its germs' door
//! lohk-bench load FILE                                      load a script and stop
//! lohk-bench lines COUNT                                    load a generated script of about COUNT lines
//! lohk-bench doors COUNT                                    COUNT calls of a Rust door from a script's loop
//! ```
//!
//! Every result is checked for correctness before it's timed (D58): a wrong answer is reported as wrong, never as a
//! time. Each program runs in a process of its own, so its peak memory is its own.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![warn(clippy::pedantic)]

mod report;

use std::fmt::Write as _;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use lohk::{Argument, Called, Doors, Limits, Lohk, Pause, Script, TaskId, Value};

/// How many files the patrol benchmark signs and loads, each checked once (D169).
const SIGNED_FILES: usize = 200;

/// Generous limits: the benchmarks measure speed, not the limits. Every check stays on (D17, D57).
const LIMITS: Limits = Limits { steps: u64::MAX, memory: 1 << 30 };

fn int(value: i64) -> [Argument; 1] {
    [Argument { label: None, value: Value::Int(value) }]
}

/// A germ, as the host hands it to the pandemic simulator (D184): how catching it is, the days before symptoms, how
/// deadly it is, and how many days immunity lasts after it.
#[derive(Lohk, Clone, Debug)]
pub struct Germ {
    name: String,
    catchiness: f64,
    days_before_symptoms: i64,
    deadliness: f64,
    immunity_days: i64,
}

/// trace: D184. The three fixed germs, the same for every engine: a mild flu that spreads wide, a deadly plague that
/// burns out, and a cold that keeps coming back as immunity fades. Fixed once written, as the benchmarks are.
#[must_use]
pub fn germs() -> Vec<Germ> {
    let germ = |name: &str, catchiness, days_before_symptoms, deadliness, immunity_days| Germ {
        name: name.to_owned(),
        catchiness,
        days_before_symptoms,
        deadliness,
        immunity_days,
    };
    vec![germ("flu", 0.3, 2, 0.002, 365), germ("plague", 0.6, 1, 0.3, 400), germ("cold", 0.25, 1, 0.0, 30)]
}

/// The germs as a Luau table's items, for the pandemic simulator's Luau driver. `{:?}` writes each `BinRat` as the
/// shortest text that reads back as the same `BinRat`, so Luau gets the same numbers bit for bit (D50).
#[must_use]
pub fn luau_germs() -> String {
    germs()
        .iter()
        .map(|germ| {
            format!(
                "{{ name = \"{}\", catchiness = {:?}, daysBeforeSymptoms = {}, deadliness = {:?}, immunityDays = {} }}",
                germ.name, germ.catchiness, germ.days_before_symptoms, germ.deadliness, germ.immunity_days
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// A result as every engine's driver prints it, so that results can be compared across engines.
fn shown(value: &Value) -> String {
    match value {
        Value::Int(whole) => whole.to_string(),
        Value::BinRat(bin_rat) => bin_rat.to_string(),
        Value::Text(text) => {
            let ending: String = text.chars().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect();
            format!("text {} {ending}", text.len())
        }
        other => format!("{other:?}"),
    }
}

/// Runs `run(argument)` of a script: once cold, then the warm-ups, then the timed runs.
fn lohk(path: &str, argument: i64, warmups: usize, runs: usize) -> Result<String, String> {
    timed(path, &Doors::new(), argument, warmups, runs, shown)
}

/// trace: D184. The pandemic simulator, with the door that hands it the germs. Its answer is printed whole, every
/// day's counts with each line's end written as `; `, so that all of it is checked, as Luau's driver prints it.
fn pandemic(path: &str, days: i64, warmups: usize, runs: usize) -> Result<String, String> {
    let mut doors = Doors::new();
    doors.add("germs", germs).map_err(|message| message.to_string())?;
    let whole_text = |value: &Value| match value {
        Value::Text(text) => text.replace('\n', "; "),
        other => shown(other),
    };
    timed(path, &doors, days, warmups, runs, whole_text)
}

/// Loads a script with its doors and runs `run(argument)`: once cold, then the warm-ups, then the timed runs,
/// printing the answer as `show` writes it.
fn timed(
    path: &str,
    doors: &Doors,
    argument: i64,
    warmups: usize,
    runs: usize,
    show: impl Fn(&Value) -> String,
) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|_| format!("`{path}` can't be read"))?;
    let started = Instant::now();
    let mut script = Script::load(path, &source, doors, LIMITS).map_err(|error| error.to_string())?;
    let load = started.elapsed().as_secs_f64();
    // The same text loaded again with the same doors: Lohk keeps what it compiled, so this is the warm load (D58).
    let started = Instant::now();
    let again = Script::load(path, &source, doors, LIMITS).map_err(|error| error.to_string())?;
    let load_warm = started.elapsed().as_secs_f64();
    drop(again);
    let call = |script: &mut Script| -> Result<(Value, f64), String> {
        let started = Instant::now();
        match script.call_values("run", &int(argument)) {
            Ok(Called::Finished(value)) => Ok((value, started.elapsed().as_secs_f64())),
            Ok(Called::Paused(_)) => Err("the benchmark paused".to_owned()),
            Err(error) => Err(error.to_string()),
        }
    };
    let (mut result, first) = call(&mut script)?;
    for _ in 0..warmups {
        call(&mut script)?;
    }
    let mut times = Vec::new();
    for _ in 0..runs {
        let (value, time) = call(&mut script)?;
        result = value;
        times.push(format!("{time:.9}"));
    }
    let mut out = String::new();
    let _ = writeln!(out, "result {}", show(&result));
    let _ = writeln!(out, "load {load:.9}");
    let _ = writeln!(out, "load_warm {load_warm:.9}");
    let _ = writeln!(out, "code {}", script.compiled_bytes());
    let _ = writeln!(out, "first {first:.9}");
    let _ = writeln!(out, "times {}", times.join(" "));
    let _ = writeln!(out, "memory {}", script.most_memory_used());
    Ok(out)
}

/// This process's resident memory now, in bytes, as the system reports it.
fn resident_bytes() -> u64 {
    std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .ok()
        .and_then(|output| String::from_utf8_lossy(&output.stdout).trim().parse::<u64>().ok())
        .map_or(0, |kilobytes| kilobytes * 1024)
}

/// The patrolling-scripts benchmark (D57): `count` scripts loaded from the same text, each paused in its patrol,
/// then every one resumed `rounds` times.
fn patrol(path: &str, count: usize, rounds: usize) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|_| format!("`{path}` can't be read"))?;
    let walks = Arc::new(AtomicU64::new(0));
    let mut doors = Doors::new();
    let counted = Arc::clone(&walks);
    doors
        .add("walk_to", move |_guard: i64, _x: i64| {
            counted.fetch_add(1, Ordering::Relaxed);
        })
        .and_then(|door| door.labels_after_first(["x"]))
        .map_err(|message| message.to_string())?;
    doors
        .add("wait", |_seconds: i64| Pause::<()>::new())
        .and_then(|door| door.labels(["seconds"]))
        .map_err(|message| message.to_string())?;
    let limits = Limits { steps: 1_000_000, memory: 1024 * 1024 };

    // Loading each script from a text of its own, so that nothing compiled is reused: a comment naming the guard
    // makes every text different. Timed apart, and those scripts dropped, before the run that's measured.
    let started = Instant::now();
    for guard in 0..count {
        let own_text = format!("// guard {guard}\n{source}");
        Script::load(path, &own_text, &doors, limits).map_err(|error| error.to_string())?;
    }
    let loaded_fresh = started.elapsed().as_secs_f64();

    // trace: D141. Each of those texts built into a `.lohkc` of its own first, then each loaded from its bytes.
    let mut files = Vec::with_capacity(count);
    for guard in 0..count {
        let own_text = format!("// guard {guard}\n{source}");
        files.push(lohk::build(&[(path, &own_text)], &doors).map_err(|error| error.to_string())?);
    }
    let started = Instant::now();
    for bytes in &files {
        Script::load_compiled(bytes, path, &doors, limits).map_err(|error| error.to_string())?;
    }
    let loaded_compiled = started.elapsed().as_secs_f64();
    // trace: D176. One file loaded again and again, as a game loading a script for each entity does: what was read and
    // verified the first time is reused, as for the same text.
    let same_file = files.first().cloned().unwrap_or_default();
    let started = Instant::now();
    for _ in 0..count {
        Script::load_compiled(&same_file, path, &doors, limits).map_err(|error| error.to_string())?;
    }
    let loaded_same_file = started.elapsed().as_secs_f64();

    // trace: D169, D171. Each file signed, then loaded where a signature is required: a file's first load checks its
    // signature, which is timed for reference, apart from loading. Each file is checked once in a run, so every one
    // here is new.
    let (public, secret) = lohk::host::signing::keys_from_seed(&[7; 32]);
    let mut signing_doors = doors.clone();
    signing_doors.require_signature(&public).map_err(|message| message.to_string())?;
    let signed: Vec<Vec<u8>> = files
        .iter()
        .take(SIGNED_FILES)
        .map(|bytes| lohk::host::signing::sign(bytes, &secret, &[1; 32]).map_err(|message| message.to_string()))
        .collect::<Result<_, _>>()?;
    let started = Instant::now();
    for bytes in &signed {
        Script::load_compiled(bytes, path, &signing_doors, limits).map_err(|error| error.to_string())?;
    }
    #[allow(clippy::cast_precision_loss)] // a count of files, far below 2^52
    let signed_each = started.elapsed().as_secs_f64() / signed.len().max(1) as f64;
    drop(files);

    let resident_before = resident_bytes();
    let started = Instant::now();
    let mut scripts: Vec<(Script, TaskId)> = Vec::with_capacity(count);
    for guard in 0..count {
        let mut script = Script::load(path, &source, &doors, limits).map_err(|error| error.to_string())?;
        match script.call_values("patrol", &int(i64::try_from(guard).unwrap_or(0))) {
            Ok(Called::Paused(task)) => scripts.push((script, task)),
            Ok(Called::Finished(_)) => return Err("a patrol ended".to_owned()),
            Err(error) => return Err(error.to_string()),
        }
    }
    let loaded = started.elapsed().as_secs_f64();
    let resident_after = resident_bytes();
    let counted_memory: usize = scripts.iter().map(|(script, _)| script.memory_in_use()).sum();

    let started = Instant::now();
    for _ in 0..rounds {
        for (script, task) in &mut scripts {
            match script.resume_with_value(*task, &Value::Nothing) {
                Ok(Called::Paused(next)) => *task = next,
                Ok(Called::Finished(_)) => return Err("a patrol ended".to_owned()),
                Err(error) => return Err(error.to_string()),
            }
        }
    }
    let resumed = started.elapsed().as_secs_f64();

    let started = Instant::now();
    for _ in 0..rounds {
        for (guard, (script, _)) in scripts.iter_mut().enumerate() {
            script.call_values("step", &int(i64::try_from(guard).unwrap_or(0))).map_err(|error| error.to_string())?;
        }
    }
    let called = started.elapsed().as_secs_f64();

    let total = (count * rounds).max(1);
    #[allow(clippy::cast_precision_loss)] // counts of scripts and rounds, far below where a `f64` loses digits
    let (each, every) = (count.max(1) as f64, total as f64);
    let mut out = String::new();
    let _ = writeln!(out, "result {}", walks.load(Ordering::Relaxed));
    let _ = writeln!(out, "load_each {:.9}", loaded / each);
    let _ = writeln!(out, "load_fresh_each {:.9}", loaded_fresh / each);
    let _ = writeln!(out, "load_compiled_each {:.9}", loaded_compiled / each);
    let _ = writeln!(out, "load_same_file_each {:.9}", loaded_same_file / each);
    let _ = writeln!(out, "load_signed_each {signed_each:.9}");
    let _ = writeln!(out, "resume_each {:.9}", resumed / every);
    let _ = writeln!(out, "call_each {:.9}", called / every);
    let _ = writeln!(out, "memory_each {}", counted_memory / count.max(1));
    let _ = writeln!(out, "resident_each {}", resident_after.saturating_sub(resident_before) / (count.max(1) as u64));
    Ok(out)
}

/// A script of about `lines` lines, the same every time: procedures using maths, lists, loops, text and
/// conversions, for timing how long loading takes (D57's goal 4).
#[must_use]
pub fn big_script(lines: usize) -> String {
    const PER_PROCEDURE: usize = 21;
    let mut out = String::new();
    for index in 0..lines / PER_PROCEDURE {
        let _ = write!(
            out,
            "proc work_{index}(n : Int, scale : BinRat) -> Int
    mut total <- n
    mut items <- {{n, n + 1, n + {index}}}
    for_each item at pos place in items
        if item rem.floor 2 eq 0
            total <- total + item * place
        else
            total <- total - place
        end
    end
    mut level <- scale
    mut count <- 0
    while count < 3
        level <- level * 1.5 + (count as BinRat)
        count <- count + 1
    end
    label = \"work{{n}}:{{total}}\"
    items |> add(level as.floor Int)
    return total + items'len + (label as Int ?? {index})
end

"
        );
    }
    out
}

/// Loads a generated script of about `lines` lines several times, giving the best and the mean time.
fn lines(count: usize) -> Result<String, String> {
    let source = big_script(count);
    let actual = source.lines().count();
    let mut times = Vec::new();
    for round in 0..10 {
        // A set of doors of its own each time, so that nothing is reused from the load before.
        let doors = Doors::new();
        let started = Instant::now();
        Script::load("big.lohk", &source, &doors, LIMITS).map_err(|error| error.to_string())?;
        times.push(started.elapsed().as_secs_f64());
        let _ = round;
    }
    let best = times.iter().copied().fold(f64::INFINITY, f64::min);
    #[allow(clippy::cast_precision_loss)] // ten runs
    let mean = times.iter().sum::<f64>() / times.len() as f64;
    Ok(format!("lines {actual}\nbytes {}\nbest {best:.6}\nmean {mean:.6}\n", source.len()))
}

/// The door-call benchmark with a Rust door (D152): the loop `api_test.c` and the `LuaJIT` driver time through C, with
/// the door written in Rust, which the C API aims to match. Prints the best of seven runs' time per call, and the
/// total the calls added up, for checking.
fn doors(count: usize) -> Result<String, String> {
    let total = Arc::new(AtomicU64::new(0));
    let mut doors = Doors::new();
    let added = Arc::clone(&total);
    doors
        .add("damage", move |amount: i64, times: i64| {
            added.fetch_add(amount.wrapping_mul(times).cast_unsigned(), Ordering::Relaxed);
        })
        .map_err(|message| message.to_string())?;
    let source = "proc run(n : Int)\n    for round from 1 to n\n        damage(round, 2)\n    end\nend\n";
    let mut script = Script::load("doors.lohk", source, &doors, LIMITS).map_err(|error| error.to_string())?;
    let count = i64::try_from(count).map_err(|_| "too many calls".to_owned())?;
    let mut best = f64::MAX;
    for _ in 0..7 {
        total.store(0, Ordering::Relaxed);
        let started = Instant::now();
        script.call_values("run", &int(count)).map_err(|error| error.to_string())?;
        best = best.min(started.elapsed().as_secs_f64());
    }
    #[allow(clippy::cast_precision_loss)] // a count of calls, far below 2^52
    let each = best / count as f64;
    Ok(format!("result {}\ndoor_call_each {each:.12}\n", total.load(Ordering::Relaxed)))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let text: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let number = |text: &str| text.parse::<usize>().unwrap_or(0);
    let outcome = match text.as_slice() {
        ["lohk", path, argument, warmups, runs] => {
            lohk(path, argument.parse().unwrap_or(0), number(warmups), number(runs))
        }
        ["patrol", path, count, rounds] => patrol(path, number(count), number(rounds)),
        // The pandemic simulator loaded with its germs' door and nothing run, for its cold load.
        ["pandemic", path] => std::fs::read_to_string(path).map_err(|_| format!("`{path}` can't be read")).and_then(
            |source| {
                let mut doors = Doors::new();
                doors.add("germs", germs).map_err(|message| message.to_string())?;
                let started = Instant::now();
                Script::load(path, &source, &doors, LIMITS).map_err(|error| error.to_string())?;
                Ok(format!("load {:.9}\n", started.elapsed().as_secs_f64()))
            },
        ),
        ["pandemic", path, days, warmups, runs] => {
            pandemic(path, days.parse().unwrap_or(0), number(warmups), number(runs))
        }
        ["load", path] => std::fs::read_to_string(path)
            .map_err(|_| format!("`{path}` can't be read"))
            .and_then(|source| {
                let started = Instant::now();
                Script::load(path, &source, &Doors::new(), LIMITS).map_err(|error| error.to_string())?;
                Ok(format!("load {:.9}\n", started.elapsed().as_secs_f64()))
            }),
        ["lines", count] => lines(number(count)),
        ["doors", count] => doors(number(count)),
        ["report", options @ ..] => report::report(options),
        _ => Err("usage: lohk-bench report | lohk FILE ARGUMENT WARMUPS RUNS | patrol FILE COUNT ROUNDS | pandemic FILE DAYS WARMUPS RUNS | load FILE | lines COUNT | doors COUNT".to_owned()),
    };
    match outcome {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprint!("{why}");
            if !why.ends_with('\n') {
                eprintln!();
            }
            ExitCode::FAILURE
        }
    }
}
