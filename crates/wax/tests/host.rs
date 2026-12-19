//! An example host: a small game that embeds Wax the way D48 sketches it.
//!
//! The game keeps its own world, opens doors onto it as plain Rust closures, loads `goblin.wax` with those doors
//! and its limits, and calls the script's procedures as its own events happen.

use std::sync::{Arc, Mutex};

use wax::{Argument, Called, Doors, Error, Limits, MessageKind, Pause, Script, Value, Wax, labelled};

/// A record that crosses the doors as a Rust struct (D27).
#[derive(Wax, Clone, Debug, PartialEq)]
struct Enemy {
    name: String,
    hp: i64,
}

/// A `one_of` that crosses the doors as a Rust enum (D35).
#[derive(Wax, Clone, Debug, PartialEq)]
enum Event {
    Idle,
    Hurt { amount: i64 },
    Healed { amount: i64, by: String },
}

/// A door's failures, as a Rust enum (D44).
#[derive(Wax, Clone, Copy, Debug)]
enum SaveFailure {
    DiskFull,
    NoSlot,
}

/// The game's own data. A script never touches it except through the doors (D11, D15).
#[derive(Default)]
struct World {
    shown: Vec<String>,
    enemies: Vec<Enemy>,
    waits: Vec<i64>,
}

const SOURCE: &str = include_str!("goblin.wax");
const LIMITS: Limits = Limits { steps: 100_000, memory: 1024 * 1024 };

type Shared = Arc<Mutex<World>>;

/// The world, even after a door's closure panicked while holding it.
fn lock(shared: &Shared) -> std::sync::MutexGuard<'_, World> {
    shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn open_doors() -> Result<(Doors, Shared), wax::Message> {
    let world: Shared = Arc::new(Mutex::new(World::default()));
    let mut doors = Doors::new();

    let shared = Arc::clone(&world);
    doors.add("show_msg", move |text: String| lock(&shared).shown.push(text))?;

    let shared = Arc::clone(&world);
    doors
        .add("damage", move |id: i64, amount: i64| {
            let mut world = lock(&shared);
            if let Some(enemy) = usize::try_from(id).ok().and_then(|id| world.enemies.get_mut(id)) {
                enemy.hp -= amount;
            }
        })?
        .labels_after_first(["by"])?;

    let shared = Arc::clone(&world);
    doors.add("nearest_enemy", move || -> Option<i64> {
        let count = lock(&shared).enemies.len();
        i64::try_from(count).ok().filter(|count| *count > 0).map(|count| count - 1)
    })?;

    let shared = Arc::clone(&world);
    doors.add("enemy_info", move |id: i64| -> Enemy {
        let world = lock(&shared);
        usize::try_from(id)
            .ok()
            .and_then(|id| world.enemies.get(id).cloned())
            .unwrap_or(Enemy { name: "nobody".to_owned(), hp: 0 })
    })?;

    let shared = Arc::clone(&world);
    doors.add("spawn", move |enemy: Enemy| -> i64 {
        let mut world = lock(&shared);
        world.enemies.push(enemy);
        i64::try_from(world.enemies.len()).unwrap_or(0) - 1
    })?;

    // A door that pauses the script (D49): the host notes how long, and resumes the task when it likes.
    let shared = Arc::clone(&world);
    doors
        .add("wait", move |seconds: i64| {
            lock(&shared).waits.push(seconds);
            Pause::<()>::new()
        })?
        .labels(["seconds"])?;

    doors.add("save", |slot: i64| -> Result<(), SaveFailure> {
        match slot {
            1 => Ok(()),
            2 => Err(SaveFailure::DiskFull),
            _ => Err(SaveFailure::NoSlot),
        }
    })?;
    // A type only the host's calls into the script use is opened by itself (D85).
    doors.add_type::<Event>()?;
    Ok((doors, world))
}

fn load() -> Result<(Script, Shared), Box<dyn std::error::Error>> {
    let (doors, world) = open_doors()?;
    let script = Script::load("goblin.wax", SOURCE, &doors, LIMITS)?;
    Ok((script, world))
}

fn shown(world: &Shared) -> Vec<String> {
    lock(world).shown.clone()
}

// trace: D4, D48
#[test]
fn d48_loading_runs_the_top_level_and_the_host_calls_procedures() -> Result<(), Box<dyn std::error::Error>> {
    let (mut script, world) = load()?;
    assert_eq!(shown(&world), ["loaded"]);
    assert_eq!(script.call::<()>("on_hit", (10,))?, Called::Finished(()));
    assert_eq!(script.call::<String>("hp_left", (" HP".to_owned(),))?, Called::Finished("20 HP".to_owned()));
    assert_eq!(shown(&world), ["loaded", "hit for 10, 20 left"]);
    Ok(())
}

// trace: D5, D6, D48
// trace: D60
#[test]
fn d60_a_procedure_that_takes_nothing_is_called_with_nothing() -> Result<(), Box<dyn std::error::Error>> {
    let (mut script, _world) = load()?;
    script.call::<()>("on_tick", ())?;
    assert_eq!(script.call::<String>("hp_left", (" hp".to_owned(),))?, Called::Finished("31 hp".to_owned()));
    assert_eq!(script.call::<i64>("full_hp", ())?, Called::Finished(30));
    // Arguments it doesn't take are refused before anything runs.
    assert!(matches!(script.call::<()>("on_tick", (1i64,)), Err(Error::Refused(_))));
    Ok(())
}

#[test]
fn d48_a_call_is_checked_by_name_and_types() -> Result<(), Box<dyn std::error::Error>> {
    let (mut script, _world) = load()?;
    assert!(matches!(script.call::<()>("on_miss", (10,)), Err(Error::Refused(_))));
    assert!(matches!(script.call::<()>("on_hit", ("ten".to_owned(),)), Err(Error::Refused(_))));
    assert!(matches!(script.call::<()>("on_hit", (1, 2)), Err(Error::Refused(_))));
    assert!(matches!(script.call::<i64>("on_hit", (10,)), Err(Error::Refused(_))));
    // A refused call leaves the script as it was.
    assert_eq!(script.call::<String>("hp_left", (String::new(),))?, Called::Finished("30".to_owned()));
    Ok(())
}

// trace: D41, D42
#[test]
fn d42_the_host_writes_labels_and_can_leave_defaults_out() -> Result<(), Box<dyn std::error::Error>> {
    let (mut script, _world) = load()?;
    script.call::<()>("heal", (labelled("by", 5),))?;
    script.call::<()>("heal", (labelled("by", 2), labelled("times", 3)))?;
    assert_eq!(script.call::<String>("hp_left", (String::new(),))?, Called::Finished("41".to_owned()));
    assert!(matches!(script.call::<()>("heal", (5,)), Err(Error::Refused(_))));
    Ok(())
}

// trace: D27, D35, D38, D48
#[test]
fn d48_records_one_ofs_and_maybes_cross_the_doors() -> Result<(), Box<dyn std::error::Error>> {
    let (mut script, world) = load()?;
    assert_eq!(script.call::<i64>("handle", (Event::Hurt { amount: 5 },))?, Called::Finished(25));
    assert_eq!(
        script.call::<i64>("handle", (Event::Healed { amount: 3, by: "Mia".to_owned() },))?,
        Called::Finished(28)
    );
    assert_eq!(script.call::<i64>("handle", (Event::Idle,))?, Called::Finished(28));
    assert_eq!(script.call::<i64>("target", (-1,))?, Called::Finished(-1));
    assert_eq!(script.call::<i64>("add_goblin", (12,))?, Called::Finished(0));
    assert_eq!(lock(&world).enemies, [Enemy { name: "Goblin".to_owned(), hp: 12 }]);
    assert_eq!(script.call::<String>("strongest", (0,))?, Called::Finished("Goblin".to_owned()));
    assert_eq!(script.call::<i64>("target", (-1,))?, Called::Finished(0));
    Ok(())
}

// trace: D44
#[test]
fn d44_a_door_can_fail_and_a_procedure_can_fail_to_its_host() -> Result<(), Box<dyn std::error::Error>> {
    let (mut script, world) = load()?;
    script.call::<()>("save_game", (1,))?;
    script.call::<()>("save_game", (2,))?;
    assert_eq!(shown(&world).last().map(String::as_str), Some("the disk is full"));
    assert_eq!(script.call::<()>("save_game", (3,)), Err(Error::Failed("no_slot".to_owned())));
    // A failure isn't a stop: the script carries on.
    script.call::<()>("on_hit", (1,))?;
    Ok(())
}

// trace: D49, D51, D52, D53, D54
#[test]
fn d49_a_door_pauses_a_task_and_the_host_resumes_or_cancels_it() -> Result<(), Box<dyn std::error::Error>> {
    let (mut script, world) = load()?;
    script.call::<i64>("add_goblin", (10,))?;
    assert_eq!(script.can_pause("patrol"), Some(true));
    assert_eq!(script.can_pause("on_hit"), Some(false));
    let before = script.memory_in_use();

    let Called::Paused(patrol) = script.call::<()>("patrol", (0,))? else {
        panic!("the patrol should pause at its wait")
    };
    assert_eq!(lock(&world).waits, [2]);
    // While the patrol waits, the host calls the script again, as another task (D51).
    script.call::<()>("on_hit", (5,))?;
    let Called::Paused(patrol) = script.resume::<()>(patrol, ())? else { panic!("the patrol should pause again") };
    assert_eq!(shown(&world).last().map(String::as_str), Some("pass 1 of 2"));
    assert_eq!(lock(&world).enemies.first().map(|enemy| enemy.hp), Some(8));
    // Each resume starts a fresh step budget, so a loop that pauses every pass can run for ever (D53).
    let mut task = patrol;
    for _ in 0..50_000 {
        let Called::Paused(next) = script.resume::<()>(task, ())? else { panic!("the patrol never ends by itself") };
        task = next;
    }
    // The guard dies: its patrol is cancelled, ending at its pause, and what it held is freed (D54).
    script.cancel(task)?;
    assert_eq!(script.memory_in_use(), before);
    assert!(matches!(script.resume::<()>(task, ()), Err(Error::Refused(_))));
    script.call::<()>("on_hit", (1,))?;
    Ok(())
}

// trace: D14, D53, D54
#[test]
fn d14_a_script_past_its_step_budget_stops_and_the_host_carries_on() -> Result<(), Box<dyn std::error::Error>> {
    let (mut script, _world) = load()?;
    let Err(Error::Stopped(message)) = script.call::<()>("spin", (0,)) else {
        panic!("the loop should run out of steps")
    };
    assert_eq!(message.kind, MessageKind::LimitReached);
    assert_eq!(message.what.as_deref(), Some("the script ran out of steps"));
    assert_eq!(message.place.line, 44);
    // A stopped script is over: every later call says why (D54).
    assert!(matches!(script.call::<()>("on_hit", (1,)), Err(Error::Stopped(_))));
    assert!(script.stopped().is_some());
    Ok(())
}

// trace: D14, D53
#[test]
fn d14_a_script_past_its_memory_cap_stops() -> Result<(), Box<dyn std::error::Error>> {
    let (doors, _world) = open_doors()?;
    let mut script = Script::load("goblin.wax", SOURCE, &doors, Limits { steps: u64::MAX, memory: 200_000 })?;
    let Err(Error::Stopped(message)) = script.call::<()>("hoard", ("gold".to_owned(),)) else {
        panic!("the pile should pass the cap")
    };
    assert_eq!(message.kind, MessageKind::LimitReached);
    assert_eq!(message.what.as_deref(), Some("the script ran out of memory"));
    assert_eq!(script.memory_in_use(), 0);
    Ok(())
}

// trace: D17, D26
#[test]
fn d17_a_failed_check_stops_the_script_at_its_exact_line() -> Result<(), Box<dyn std::error::Error>> {
    let (mut script, _world) = load()?;
    let Err(Error::Stopped(message)) = script.call::<i64>("overflow", (2,)) else { panic!("the sum should overflow") };
    assert_eq!(
        message.text(),
        "check failed: goblin.wax:57:12, line 57 column 12\n 57 |     return n * 9223372036854775807\n    |            ^^^^^^^^^^^^^^^^^^^^^^^\n \
         what:    the result is too big for an `Int`\n when:    `2 * 9223372036854775807`\n \
         why:     an `Int` goes from -9223372036854775808 up to 9223372036854775807; a `HugeInt` has no limit.\n"
    );
    Ok(())
}

// trace: D17, D26
#[test]
fn d17_a_refused_script_does_not_load_and_the_host_gets_the_messages() -> Result<(), Box<dyn std::error::Error>> {
    let (doors, _world) = open_doors()?;
    let source = "mut tries : _ = 0\nmut won : _ = false\nwhile tries < 7 and not won\n    tires : _ = tries + 1\n    won = true\nend\n";
    let Err(Error::Refused(messages)) = Script::load("goblin.wax", source, &doors, LIMITS) else {
        panic!("the typo should be refused")
    };
    // trace: D135. The misspelt change also leaves `tries` unchanged, so its `mut` is refused too.
    assert_eq!(
        messages.text(),
        "refused: goblin.wax:1:5, line 1 column 5\n 1 | mut tries : _ = 0\n   |     ^^^^^\n fix:     `tries : _ = 0`\n why:     `mut` marks a mutable variable, one that changes; one that never does is made without it.\nrefused: goblin.wax:4:5, line 4 column 5\n 4 |     tires : _ = tries + 1\n   |     ^^^^^\n what:    `tires` is never used\n"
    );
    Ok(())
}

// trace: D13, D24
#[test]
fn d24_a_doors_name_follows_wax_spelling() {
    let mut doors = Doors::new();
    assert!(doors.add("GetService", |name: String| name).is_err());
    assert!(doors.add("get_service", |name: String| name).is_ok());
    assert!(doors.add("get_service.cached", |name: String| name).is_ok());
    assert!(doors.add("get_service", |name: String| name).is_err());
    let unknown = Script::load("a.wax", "x : _ = get_service.fresh(\"a\")\nshow_msg(x)\n", &doors, LIMITS);
    let Err(Error::Refused(messages)) = unknown else { panic!("an unknown narrowing is refused") };
    // trace: D13: the door's real narrowings are listed.
    assert!(messages.text().contains("`get_service`'s narrowings are `get_service.cached`."), "{messages}");
}

// trace: D49
#[test]
fn d49_scripts_are_separate_and_move_between_threads() -> Result<(), Box<dyn std::error::Error>> {
    fn assert_send<T: Send>() {}
    assert_send::<Script>();
    let (doors, _world) = open_doors()?;
    let mut first = Script::load("goblin.wax", SOURCE, &doors, LIMITS)?;
    let mut second = Script::load("goblin.wax", SOURCE, &doors, LIMITS)?;
    first.call::<()>("on_hit", (10,))?;
    let moved = std::thread::spawn(move || second.call::<String>("hp_left", (String::new(),)))
        .join()
        .map_err(|_| "the thread failed")?;
    assert_eq!(moved?, Called::Finished("30".to_owned()));
    assert_eq!(first.call::<String>("hp_left", (String::new(),))?, Called::Finished("20".to_owned()));
    Ok(())
}

// The compiler's shortcuts for a list's items and for float maths give what the plain way gives.
#[test]
fn shortcuts_for_list_items_give_the_plain_answers() -> Result<(), Box<dyn std::error::Error>> {
    let source = "record Ball\n    x : Float\n    v : Float\n    hits : Int\nend\n\nproc settle(count : Int) -> Float\n    mut balls : _ = {Ball{x: 0.0, v: 1.5, hits: 0}, Ball{x: 4.0, v: -0.5, hits: 0}, Ball{x: 9.0, v: 0.25, hits: 0}}\n    kept : _ = balls\n    for unused round from 1 to count\n        for i from 1 to balls.len\n            for j from i + 1 before balls.len + 1\n                gap : _ = balls[pos: j].x - balls[pos: i].x\n                balls[pos: i].v = balls[pos: i].v + gap * 0.125 - balls[pos: j].v * 0.5\n                balls[pos: j].v = balls[pos: j].v - gap * 0.125 * balls[pos: i].v\n                balls[pos: j].hits = balls[pos: j].hits + balls[pos: i].hits + 1\n                balls[pos: 1].hits = balls[offset: 0].hits + 1\n            end\n            balls[pos: i].x = balls[pos: i].x + balls[pos: i].v * 0.5\n        end\n    end\n    mut total : _ = kept[pos: 1].v\n    for_each ball in balls\n        total = total + ball.x * 0.5 + ball.v + be.Float(ball.hits)\n    end\n    return total\nend\n";
    let doors = Doors::new();
    let limits = Limits { steps: 10_000_000, memory: 1 << 20 };
    let mut usual = Script::load("balls.wax", source, &doors, limits)?;
    let mut plain = Script::load_plainly("balls.wax", source, &doors, limits)?;
    for count in [1i64, 2, 3, 5, 12] {
        // A run that stops, as on a number too big for a `Float`, must stop the same way both ways.
        let with_shortcuts = usual.call::<f64>("settle", (count,)).map_err(|error| error.to_string());
        let plainly = plain.call::<f64>("settle", (count,)).map_err(|error| error.to_string());
        assert_eq!(with_shortcuts, plainly, "after {count} rounds");
        assert!(with_shortcuts.is_ok(), "after {count} rounds: {with_shortcuts:?}");
    }
    assert_eq!(usual.memory_in_use(), plain.memory_in_use());
    Ok(())
}

/// A tree that holds itself through a `one_of`'s case, boxed as Rust needs it to be (D72).
#[derive(Wax, Clone, Debug, PartialEq)]
enum Tree {
    Leaf,
    Node { left: Box<Tree>, right: Box<Tree> },
}

/// A dialogue that holds itself through a list (D72).
#[derive(Wax, Clone, Debug, PartialEq)]
struct Dialogue {
    line: String,
    choices: Vec<Dialogue>,
}

fn grown(depth: i64) -> Tree {
    if depth == 0 { Tree::Leaf } else { Tree::Node { left: Box::new(grown(depth - 1)), right: Box::new(Tree::Leaf) } }
}

const SELF_HOLDING: &str = "proc count(tree : Tree) -> Int\n    match tree\n        case leaf\n            return 1\n        case node{left, right}\n            return 1 + count(left) + count(right)\n    end\nend\n\nproc mirror(tree : Tree) -> Tree\n    match tree\n        case leaf\n            return Tree.leaf\n        case node{left, right}\n            return Tree.node{left: mirror(right), right: mirror(left)}\n    end\nend\n\nproc lines(talk : Dialogue) -> Int\n    mut total : _ = 1\n    for_each choice in talk.choices\n        total = _ + lines(choice)\n    end\n    return total\nend\n\nproc chain(length : Int) -> Dialogue\n    mut talk : _ = Dialogue{line: \"end\", choices: {}}\n    for unused step from 1 to length\n        talk = Dialogue{line: \"more\", choices: {talk}}\n    end\n    return talk\nend\n\ncounted : _ = count(grow(3))\nshow_msg(\"{counted}\")\n";

// trace: D72
#[test]
fn d72_a_type_that_holds_itself_crosses_both_ways() -> Result<(), Box<dyn std::error::Error>> {
    let shown = Arc::new(Mutex::new(Vec::new()));
    let mut doors = Doors::new();
    let into = Arc::clone(&shown);
    doors.add("show_msg", move |text: String| {
        into.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(text);
    })?;
    doors.add("grow", grown)?;
    doors.add_type::<Dialogue>()?;
    let limits = Limits { steps: 10_000_000, memory: 1 << 24 };
    let mut script = Script::load("trees.wax", SELF_HOLDING, &doors, limits)?;
    // A door's tree went into the script, and was counted there.
    assert_eq!(*shown.lock().unwrap_or_else(std::sync::PoisonError::into_inner), ["7"]);
    // The host's tree goes in, and the script's comes back out.
    let tree = grown(4);
    let Called::Finished(mirrored) = script.call::<Tree>("mirror", (tree.clone(),))? else { panic!("paused") };
    let Called::Finished(back) = script.call::<Tree>("mirror", (mirrored.clone(),))? else { panic!("paused") };
    assert_ne!(mirrored, tree);
    assert_eq!(back, tree);
    let talk = Dialogue {
        line: "Hello".to_owned(),
        choices: vec![
            Dialogue { line: "Bye".to_owned(), choices: Vec::new() },
            Dialogue {
                line: "Tell me more".to_owned(),
                choices: vec![Dialogue { line: "Bye".to_owned(), choices: Vec::new() }],
            },
        ],
    };
    assert_eq!(script.call::<i64>("lines", (talk,))?, Called::Finished(4));
    // As deep as a value may cross, it does, and the host can copy, compare, show and drop it on a test's stack.
    let Called::Finished(deepest) = script.call::<Dialogue>("chain", (127,))? else { panic!("paused") };
    assert_eq!(deepest.clone(), deepest);
    assert!(format!("{deepest:?}").len() > 127);
    // One level deeper is turned away on the way out, and on the way in.
    let refused = script.call::<Dialogue>("chain", (128,));
    assert!(
        matches!(&refused, Err(Error::Stopped(message)) if message.text().contains("nested more than 256 deep, too deep to go to the host")),
        "{refused:?}"
    );
    let mut script = Script::load("trees.wax", SELF_HOLDING, &doors, limits)?;
    let mut deep = Dialogue { line: "end".to_owned(), choices: Vec::new() };
    for _ in 0..128 {
        deep = Dialogue { line: "more".to_owned(), choices: vec![deep] };
    }
    let refused = script.call::<i64>("lines", (deep.clone(),));
    assert!(
        matches!(&refused, Err(Error::Refused(messages)) if messages.text().contains("argument 1 of `lines` is nested more than 256 deep")),
        "{refused:?}"
    );
    // From a compiled file, the same.
    let built = wax::build(&[("trees.wax", SELF_HOLDING)], &doors)?;
    let mut compiled = Script::load_compiled(&built, "trees.wax", &doors, limits)?;
    let Called::Finished(mirrored) = compiled.call::<Tree>("mirror", (tree.clone(),))? else { panic!("paused") };
    let Called::Finished(back) = compiled.call::<Tree>("mirror", (mirrored,))? else { panic!("paused") };
    assert_eq!(back, tree);
    assert!(compiled.call::<i64>("lines", (deep,)).is_err());
    Ok(())
}

// trace: D226. A host calls a method by its type and name, with the value first; gets each `mut` parameter's changed
// value back with the result; and calls a generic procedure, whose types its arguments fill in.
#[test]
fn d226_a_host_calls_methods_and_generic_procedures() -> Result<(), Box<dyn std::error::Error>> {
    let source = "record Enemy\n    name : Text\n    hp : Int\n\n    proc take_damage(mut enemy : Enemy, amount : Int)\n        enemy.hp = max(_ - amount, 0)\n    end\n\n    proc is_alive(enemy : Enemy) -> Bool\n        return enemy.hp > 0\n    end\n\n    proc hit_hard(mut enemy : Enemy, amount : Int) ! {too_much}\n        enemy.hp = _ - amount\n        if enemy.hp < 0\n            fail too_much\n        end\n    end\nend\n\nproc first<?Item: any.type>(items : List<?Item>) -> Maybe<?Item>\n    for_each item in items\n        return Maybe.some{value: item}\n    end\n    return Maybe.none\nend\n\nproc swap(mut a : Int, mut b : Int)\n    old : _ = a\n    a = b\n    b = old\nend\n\nunused ints : _ = first({1, 2})\nunused texts : _ = first({\"x\"})\n";
    let mut script = Script::load("d226.wax", source, &Doors::new(), LIMITS)?;
    let goblin = Value::Record(vec![Value::Text("Gob".to_owned()), Value::Int(5)]);
    let alive = script.call_values("Enemy.is_alive", &[Argument { label: None, value: goblin.clone() }])?;
    assert!(matches!(alive, Called::Finished(Value::Bool(true))), "{alive:?}");
    let hit = [Argument { label: None, value: goblin.clone() }, Argument { label: None, value: Value::Int(3) }];
    assert!(matches!(script.call_values("Enemy.take_damage", &hit)?, Called::Finished(Value::Nothing)));
    assert_eq!(script.changed_values(), [Value::Record(vec![Value::Text("Gob".to_owned()), Value::Int(2)])]);
    // trace: D224. A call that fails changes nothing.
    let hard = [Argument { label: None, value: goblin }, Argument { label: None, value: Value::Int(50) }];
    assert!(
        matches!(script.call_values("Enemy.hit_hard", &hard), Err(Error::Failed(failure)) if failure == "too_much")
    );
    assert!(script.changed_values().is_empty());
    let pair = [Argument { label: None, value: Value::Int(1) }, Argument { label: None, value: Value::Int(2) }];
    assert!(matches!(script.call_values("swap", &pair)?, Called::Finished(Value::Nothing)));
    assert_eq!(script.changed_values(), [Value::Int(2), Value::Int(1)]);
    let ints = [Argument { label: None, value: Value::List(vec![Value::Int(7)]) }];
    let found = script.call_values("first", &ints)?;
    assert!(matches!(&found, Called::Finished(Value::Maybe(Some(inner))) if **inner == Value::Int(7)), "{found:?}");
    let texts = [Argument { label: None, value: Value::List(vec![Value::Text("y".to_owned())]) }];
    let found = script.call_values("first", &texts)?;
    assert!(
        matches!(&found, Called::Finished(Value::Maybe(Some(inner))) if **inner == Value::Text("y".to_owned())),
        "{found:?}"
    );
    let typed: Called<Option<i64>> = script.call("first", (vec![4i64, 5],))?;
    assert!(matches!(typed, Called::Finished(Some(4))));
    Ok(())
}
