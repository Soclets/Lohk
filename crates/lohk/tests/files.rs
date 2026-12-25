//! Scripts in several files (D276 to D278, D280, D281): the door for them, what's taken out, what's refused, and messages
//! that name each file's own lines.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use lohk::{Cache, Called, Doors, Error, FileProblem, Limits, Script};

const LIMITS: Limits = Limits { steps: 1_000_000, memory: 1 << 20 };

type Files = Arc<Mutex<HashMap<String, String>>>;

fn locked<T>(kept: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Doors that keep what `show_msg` is given, and a door for these files, which can be changed after.
fn doors(files: &[(&str, &str)]) -> (Doors, Arc<Mutex<Vec<String>>>, Files) {
    let shown = Arc::new(Mutex::new(Vec::new()));
    let mut doors = Doors::new();
    let into = Arc::clone(&shown);
    let _ = doors.add("show_msg", move |text: String| locked(&into).push(text));
    let kept: Files =
        Arc::new(Mutex::new(files.iter().map(|(name, text)| ((*name).to_owned(), (*text).to_owned())).collect()));
    let from = Arc::clone(&kept);
    let _ = doors.open_files(move |path| locked(&from).get(&path.join("/")).cloned().ok_or(FileProblem::Missing));
    (doors, shown, kept)
}

/// The messages a script is refused with, or nothing when it loads.
fn refused(source: &str, files: &[(&str, &str)]) -> String {
    let (doors, _, _) = doors(files);
    match Script::load("main.lohk", source, &doors, LIMITS) {
        Ok(_) => String::new(),
        Err(error) => error.to_string(),
    }
}

/// What a script shows as it loads.
fn shown(source: &str, files: &[(&str, &str)]) -> Vec<String> {
    let (doors, shown, _) = doors(files);
    let loaded = Script::load("main.lohk", source, &doors, LIMITS).map(|_| ()).map_err(|error| error.to_string());
    assert_eq!(loaded, Ok(()));
    std::mem::take(&mut *locked(&shown))
}

// trace: D11, D276
#[test]
fn d276_a_host_that_opens_no_files_refuses_uses() {
    let Err(error) = Script::load("main.lohk", "uses {a{b}}\n\nc = b\n", &Doors::new(), LIMITS) else {
        panic!("a script reached a file the host never opened");
    };
    assert!(error.to_string().contains("hands over no other files"), "{error}");
}

// trace: D280
#[test]
fn d280_files_that_use_each_other_are_refused_with_the_circle() {
    let files = [
        ("a", "uses {b{two}}\n\none = 1\n"),
        ("b", "uses {c{three}}\n\ntwo = 2\n"),
        ("c", "uses {a{one}}\n\nthree = 3\n"),
    ];
    let text = refused("uses {a{one}}\n\nshow_msg(\"{one}\")\n", &files);
    assert!(text.contains("`a` uses `b`, which uses `c`, which uses `a` again"), "{text}");
    assert!(text.contains("a.lohk:1:7"), "{text}");
    let text = refused("uses {main{one}}\n\none = 1\n", &[]);
    assert!(text.contains("`main` uses itself"), "{text}");
}

// trace: D277
#[test]
fn d277_only_the_file_that_makes_a_variable_changes_it() {
    let files = [("scores", "mut total <- 0\n\nproc add\n    total <- _ + 1\nend\n")];
    let text = refused("uses {scores{total}}\n\ntotal <- 5\n", &files);
    assert!(text.contains("`total` belongs to `scores`, so only that file can change it"), "{text}");
    let text = refused("uses {scores{total as points}}\n\nproc cheat\n    points <- 5\nend\n", &files);
    assert!(text.contains("`points` is `scores`'s `total`"), "{text}");
}

// trace: D276, D278
#[test]
fn d276_d278_what_cant_be_taken_out_says_why() {
    let files = [("enemies", "priv secret = 4\nhp = secret\n"), ("items", "hp = 2\n")];
    let text = refused("uses {enemies{secret}}\n\nshow_msg(\"{secret}\")\n", &files);
    assert!(text.contains("`secret` is `priv` in `enemies`, so only that file can use it"), "{text}");
    let text = refused("uses {enemies{speed}}\n\nshow_msg(\"{speed}\")\n", &files);
    assert!(text.contains("`enemies` makes nothing named `speed`"), "{text}");
    let text = refused("uses {enemies{hp}, items{hp}}\n\nshow_msg(\"{hp}\")\n", &files);
    assert!(text.contains("`hp` is already taken out of `enemies`"), "{text}");
    let text = refused("uses {enemies{hp}}\n\nhp = 3\nshow_msg(\"{hp}\")\n", &files);
    assert!(text.contains("`hp` is made in this file too"), "{text}");
    let seen = shown("uses {enemies{hp}, items{hp as spare}}\n\nshow_msg(\"{hp} {spare}\")\n", &files);
    assert_eq!(seen, ["4 2"]);
}

// trace: D277
#[test]
fn d277_files_with_the_same_names_inside_dont_meet() {
    let files = [
        (
            "a",
            "step = 1\n\nproc help(n : Int) -> Int\n    return n + step\nend\n\nproc a_help(n : Int) -> Int\n    return help(n)\nend\n",
        ),
        (
            "b",
            "step = 10\n\nproc help(n : Int) -> Int\n    return n + step\nend\n\nproc b_help(n : Int) -> Int\n    return help(n)\nend\n",
        ),
    ];
    let source =
        "uses {a{a_help}, b{b_help}}\n\nstep = 100\nx = a_help(step)\ny = b_help(step)\nshow_msg(\"{x} {y}\")\n";
    assert_eq!(shown(source, &files), ["101 110"]);
}

// trace: D9, D277. Each message names its own file, and the line it has there.
#[test]
fn d277_a_message_names_the_file_and_its_own_line() {
    let files = [("near", "a = 1\n\nproc broken -> Text\n    return a\nend\n")];
    let text = refused("uses {near{broken}}\n\nshow_msg(broken())\n", &files);
    assert!(text.contains("near.lohk:4:"), "{text}");
    assert!(text.contains("\n 4 |     return a"), "{text}");
    // One that stops while it runs, called from another file.
    let files = [("near", "x = 1\n\nproc pick(n : Int) -> Int\n    list = {1, 2}\n    return list[pos: n]\nend\n")];
    let (doors, _, _) = doors(&files);
    let source = "uses {near{pick}}\n\nproc run(n : Int) -> Int\n    return pick(n)\nend\n";
    let Ok(mut script) = Script::load("game/main.lohk", source, &doors, LIMITS) else { panic!("it didn't load") };
    assert_eq!(script.call::<i64>("run", (2,)).ok(), Some(Called::Finished(2)));
    let Err(error) = script.call::<i64>("run", (7,)) else { panic!("it read past the list") };
    let text = error.to_string();
    assert!(text.contains("game/near.lohk:5:"), "{text}");
    assert!(text.contains("\n 5 |     return list[pos: n]"), "{text}");
}

// trace: D4, D278. The host calls what the file it loads has.
#[test]
fn d278_the_host_calls_what_the_file_it_loads_has() {
    let files = [("near", "proc one -> Int\n    return 1\nend\n\nproc hidden -> Int\n    return 2\nend\n")];
    let (doors, _, _) = doors(&files);
    let source = "uses {near{one as first}}\n\npriv proc inner -> Int\n    return first()\nend\n\nproc outer -> Int\n    return inner()\nend\n";
    let Ok(mut script) = Script::load("main.lohk", source, &doors, LIMITS) else { panic!("it didn't load") };
    assert_eq!(script.call::<i64>("outer", ()).ok(), Some(Called::Finished(1)));
    assert_eq!(script.call::<i64>("first", ()).ok(), Some(Called::Finished(1)));
    for name in ["inner", "one", "hidden"] {
        assert!(script.call::<i64>(name, ()).is_err(), "{name}");
    }
    let mut names = script.procedures();
    names.sort_unstable();
    assert_eq!(names, ["first", "outer"]);
}

// trace: D158, D276. A script loaded again is made again when a file it uses has changed.
#[test]
fn d276_a_changed_file_is_seen_the_next_time_its_loaded() {
    let (doors, shown, files) = doors(&[("near", "a = 1\n")]);
    let source = "uses {near{a}}\n\nshow_msg(\"{a}\")\n";
    let folder = std::env::temp_dir().join(format!("lohk-files-cache-{}", std::process::id()));
    let cache = Cache::new(&folder);
    let load = |cached: bool| -> Result<Script, Error> {
        if cached {
            Script::load_cached("main.lohk", source, &doors, LIMITS, &cache)
        } else {
            Script::load("main.lohk", source, &doors, LIMITS)
        }
    };
    for (text, expected) in [("a = 1\n", "1"), ("a = 1\n", "1"), ("a = 2\n", "2"), ("a = 1\n", "1")] {
        locked(&files).insert("near".to_owned(), text.to_owned());
        for cached in [false, true, true] {
            if let Err(error) = load(cached) {
                panic!("{error}");
            }
            assert_eq!(std::mem::take(&mut *locked(&shown)), [expected]);
        }
    }
    let _ = std::fs::remove_dir_all(folder);
}

// trace: D141, D277. A compiled file holds everything the script uses.
#[test]
fn d277_a_compiled_file_holds_every_file_of_its_script() {
    let (doors, shown, files) = doors(&[
        ("mobs/goblin", "uses {base{hp}}\n\nproc hurt(by : Int) -> Int\n    return hp div.floor by\nend\n"),
        ("base", "hp = 30\n"),
    ]);
    let source = "uses {mobs{goblin{hurt}}}\n\nx = hurt(4)\nshow_msg(\"{x}\")\n";
    let Ok(bytes) = lohk::build(&[("main.lohk", source)], &doors) else { panic!("it didn't build") };
    locked(&files).clear();
    let loaded = Script::load_compiled(&bytes, "main.lohk", &doors, LIMITS);
    if let Err(error) = &loaded {
        panic!("{error}");
    }
    assert_eq!(*locked(&shown), ["7"]);
}

// trace: D281
#[test]
fn d281_a_folder_gives_its_files_and_refuses_a_file_and_folder_of_one_name() {
    let folder = std::env::temp_dir().join(format!("lohk-files-{}", std::process::id()));
    let _ = std::fs::create_dir_all(folder.join("mobs"));
    let _ = std::fs::write(folder.join("mobs/goblin.lohk"), "hp = 30\n");
    let mut doors = Doors::new();
    let _ = doors.open_folder(&folder);
    let source = "uses {mobs{goblin{hp}}}\n\nproc get -> Int\n    return hp\nend\n";
    let Ok(mut script) = Script::load("main.lohk", source, &doors, LIMITS) else { panic!("it didn't load") };
    assert_eq!(script.call::<i64>("get", ()).ok(), Some(Called::Finished(30)));
    let _ = std::fs::write(folder.join("mobs.lohk"), "hp = 31\n");
    for source in [source, "uses {mobs{hp}}\n\nx = hp\nmut y <- x\ny <- 2\n"] {
        let Err(error) = Script::load("main.lohk", source, &doors, LIMITS) else { panic!("it guessed which") };
        assert!(error.to_string().contains("`mobs` is a file and a folder here"), "{error}");
    }
    let _ = std::fs::remove_dir_all(folder);
}
