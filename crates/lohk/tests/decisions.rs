//! Small scripts run through a host, each checking what one decision makes a script show (D79 to D105).

use std::fmt::Write as _;
use std::sync::{Arc, Mutex};

use lohk::{Called, Doors, Error, Limits, Script};

const LIMITS: Limits = Limits { steps: 1_000_000, memory: 1 << 20 };

/// What a script shows through `show_msg`, or the first line of why it stopped or was refused.
fn run(source: &str) -> Result<Vec<String>, String> {
    let shown = Arc::new(Mutex::new(Vec::new()));
    let mut doors = Doors::new();
    let into = Arc::clone(&shown);
    doors
        .add("show_msg", move |text: String| into.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(text))
        .map_err(|message| message.text())?;
    match Script::load("test.lohk", source, &doors, LIMITS) {
        Ok(_) => Ok(shown.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()),
        Err(Error::Refused(messages)) => Err(messages.text()),
        Err(Error::Stopped(message)) => Err(message.text()),
        Err(other) => Err(other.to_string()),
    }
}

fn shows(source: &str) -> Vec<String> {
    run(source).unwrap_or_else(|why| vec![why])
}

fn refusal(source: &str) -> String {
    run(source).err().unwrap_or_default()
}

// trace: D79
#[test]
fn d79_crash_on_a_maybe() {
    let script = "found = Maybe.some{value: 3}\nvalue = found ?? crash\nshow_msg(\"{value}\")\n";
    assert_eq!(shows(script), ["3"]);
    let none = "found = Maybe.none\nvalue = found ?? crash\nshow_msg(\"{value}\")\n";
    assert!(refusal(none).contains("this `Maybe` is `none`"), "{}", refusal(none));
    let ignored = "found = Maybe.none\nvalue = found ?? ignore\nshow_msg(\"{value}\")\n";
    assert!(refusal(ignored).contains("`?? ignore`"), "{}", refusal(ignored));
}

// trace: D80
#[test]
fn d80_instead_is_the_last_line_of_its_case() {
    let script = "proc pick(n : Int) -> Int ! {low}\n    if n < 1\n        fail low\n    else\n        return n\n    end\nend\nvalue = pick(0) otherwise\n    case low\n        instead 1\n        show_msg(\"after\")\nend\nshow_msg(\"{value}\")\n";
    assert!(refusal(script).contains("this line can never run"), "{}", refusal(script));
}

// trace: D239. A name's limits go right after it, and an empty `{}` takes what it holds from its first use, which a
// later mistake is pointed back to; where nothing ever needs it, nothing has to say it.
#[test]
fn d239_limits_after_a_name_and_types_from_first_use() {
    assert_eq!(shows("board[len: 3] = {all: 0}\nshow_msg(\"{board}\")\n"), ["{0, 0, 0}"]);
    assert_eq!(shows("bag[len.max: 2] = {}\nshow_msg(\"{bag} {bag'len}\")\n"), ["{} 0"]);
    let kept = "mut bag[len.max: 2] <- {}\nbag |> add(\"a\") ?? ignore\nbag |> add(\"b\") ?? ignore\nbag |> add(\"c\") ?? ignore\nmut hp[min.clamp: 0, max: 9] <- 5\nhp <- _ - 30\nshow_msg(\"{bag} {hp}\")\n";
    assert_eq!(shows(kept), ["{\"a\", \"b\"} 0"]);
    let mixed = refusal("mut bag <- {}\nbag |> add(\"Gem\")\nbag |> add(5)\nshow_msg(\"{bag}\")\n");
    assert!(mixed.contains("test.lohk:3:12") && mixed.contains("line 2 settled that"), "{mixed}");
    // The first use may be in a procedure the top level calls, or through another name.
    let far = "mut names <- {}\nproc note(name : Text)\n    names |> add(name)\nend\nnote(\"Mia\")\nmut best <- Maybe.none\nbest <- Maybe.some{value: names'len}\nmut ages <- {:}\nages[key: \"Mia\"] <- 7\nshow_msg(\"{names} {best} {ages}\")\n";
    assert_eq!(shows(far), ["{\"Mia\"} Maybe.some{value: 1} {\"Mia\": 7}"]);
    let needed = refusal("bag = {}\nx = bag[pos: 1]\ny = x * x\nshow_msg(\"{y}\")\n");
    assert!(needed.contains("takes what it holds from its first use"), "{needed}");
    let typed = refusal("mut hp : Int[min: 0] = 30\nhp = 20\nshow_msg(\"{hp}\")\n");
    assert!(typed.contains("`mut hp[min: 0] <- 30`"), "{typed}");
    let exact = refusal("gold : Decimal = 4.99\nshow_msg(\"{gold}\")\n");
    assert!(exact.contains("`gold = exactly 4.99`"), "{exact}");
    let wrong = refusal("name[min: 0] = \"Mia\"\nshow_msg(name)\n");
    assert!(wrong.contains("this has the limit `min`, but it holds text in quotes"), "{wrong}");
}

// trace: D83, D86, D105
#[test]
fn d83_d86_d105_names_and_dictionaries() {
    assert!(refusal("all = 3\nshow_msg(\"{all}\")\n").contains("a name can't be `all`"));
    let stock = "stock = {\"a\": 1, \"b\": 2}\n";
    assert_eq!(
        shows(&format!("{stock}for_each count at key unused item in stock\n    show_msg(\"{{count}}\")\nend\n")),
        ["1", "2"]
    );
    let by_place = format!("{stock}for_each count at pos place in stock\n    show_msg(\"{{count}} {{place}}\")\nend\n");
    assert!(refusal(&by_place).contains("for_each count at key place in stock"), "{}", refusal(&by_place));
    let leaving = "proc first(event : Maybe<Int>) -> Int\n    match event\n        case some{value}\n            return value\n        case none\n    end\n    return 0\nend\nfound = Maybe.none\nn = first(found)\nshow_msg(\"{n}\")\n";
    assert!(refusal(leaving).contains("follows a `match` that can leave"), "{}", refusal(leaving));
}

// trace: D87
#[test]
fn d87_arguments_go_in_their_declared_order() {
    let heal = "proc heal(hp : Int, amount : Int, times : Int) -> Int\n    labels {amount as by, times as times}\n    return hp + amount * times\nend\n";
    let wrong = format!("{heal}value = heal(10, times: 2, by: 5)\nshow_msg(\"{{value}}\")\n");
    assert!(refusal(&wrong).contains("value = heal(10, by: 5, times: 2)"), "{}", refusal(&wrong));
    let any = heal.replace("labels {", "labels.any_order {");
    assert_eq!(shows(&format!("{any}value = heal(10, times: 2, by: 5)\nshow_msg(\"{{value}}\")\n")), ["20"]);
}

// trace: D89, D90, D93, D96
#[test]
fn d89_to_d96_refusals() {
    assert!(
        refusal("words = \"a b\" |> split(by: \"\")\nshow_msg(\"{words}\")\n")
            .contains("splits a text by an empty text")
    );
    let running = "proc pieces(by : Text) -> List<Text>\n    return \"a b\" |> split(by: by)\nend\nwords = pieces(\"\")\nshow_msg(\"{words}\")\n";
    assert!(refusal(running).contains("check failed"), "{}", refusal(running));
    let partway = "record Shop\n    stock : List<Text>\nend\nmut shops <- {\"north\": Shop{stock: {}}}\nshops[key: \"north\"]'stock |> add(\"Key\")\nshow_msg(\"{shops}\")\n";
    assert!(refusal(partway).contains("through a key of pairs"), "{}", refusal(partway));
    assert!(refusal("one_of Nothing\nend\n").contains("has no cases"));
    assert!(refusal("a = \"x\" < \"y\"\nshow_msg(\"{a}\")\n").contains("aren't put in order"));
}

// trace: D95, D100
#[test]
fn d95_d100_bigger_values_compare_and_show_as_written() {
    let script = "record Spot\n    x : Int\n    y : BinRat\nend\na = Spot{x: 1, y: ~0.1}\nb = Spot{x: 1, y: ~0.1}\nsame = a eq b\nstock = {\"a\": 1, \"b\": 2}\nagain = {\"b\": 2, \"a\": 1}\nalike = stock eq again\nlist = {a, b}\nquote = \"say \\\"hi\\\" \\{x}{tab}\"\nquotes = {quote}\nshow_msg(\"{same} {alike} {list} {quotes}\")\n";
    assert_eq!(shows(script), ["true true {Spot{x: 1, y: ~0.1}, Spot{x: 1, y: ~0.1}} {\"say \\\"hi\\\" \\{x}{tab}\"}"]);
}

// trace: D238. `range` is an ordinary name, a procedure's too; counting as other languages do is told of `for`.
#[test]
fn d238_range_is_an_ordinary_name() {
    let own = "proc range(from : Int, to : Int) -> List<Int>\n    mut numbers <- {}\n    for n from from to to\n        numbers |> add(n)\n    end\n    return numbers\nend\nfor_each n in range(2, 4)\n    show_msg(\"{n}\")\nend\n";
    let own =
        own.replace("from : Int, to : Int", "low : Int, high : Int").replace("from from to to", "from low to high");
    assert_eq!(shows(&own), ["2", "3", "4"]);
    let none = refusal("rounds = range(from: 1, to: 3)\nshow_msg(\"{rounds}\")\n");
    assert!(none.contains("there's no procedure or door named `range`"), "{none}");
}

// trace: D101
#[test]
fn d101_be_bool_reads_true_or_false() {
    assert_eq!(
        shows("a = \"true\" as Bool ?? false\nb = \"yes\" as Bool ?? false\nshow_msg(\"{a} {b}\")\n"),
        ["true false"]
    );
    assert!(refusal("a = 1 as Bool\nshow_msg(\"{a}\")\n").contains("there's no turning that into true or false"));
}

// trace: D103, D104
#[test]
fn d103_d104_settings_and_defaults_from_plain_values() {
    let script = "max_items = 2\nstarting = {\"Gem\"}\none_of Color\n    red\n    blue\nend\nproc spawn(kind : Text, color : Color, loot : List<Text>)\n    labels {color as color, loot as loot}\n    defaults {color: Color.red, loot: starting}\n    show_msg(\"{kind} {color} {loot}\")\nend\nbag[len.max: max_items] = {\"a\"}\nspawn(\"orc\")\nshow_msg(\"{bag}\")\n";
    assert_eq!(shows(script), ["orc Color.red {\"Gem\"}", "{\"a\"}"]);
    assert!(
        refusal("mut limit <- 2\nbag[len.max: limit] = {}\nshow_msg(\"{bag}\")\n").contains("is a mutable variable")
    );
}

/// Two procedures that fail as the handler tests' handlers expect.
const LOADERS: &str = "proc load_level(name : Text) -> Int ! {not_found, broken}\n    if name eq \"forest\"\n        fail not_found\n    elif name eq \"swamp\"\n        fail broken\n    else\n        return 7\n    end\nend\n\nproc load_save(slot : Text) -> Int ! {not_found, broken}\n    if slot eq \"slot1\"\n        fail not_found\n    elif slot eq \"slot2\"\n        fail broken\n    else\n        return 2\n    end\nend\n\n";

const GROUP: &str = "group.handler level_failed\n    handles {load_level, load_save}\n    _::start_over\n        case not_found\n            instead 1\n        case broken\n            instead 1\n    end \\\\ _::start_over\n    _::start_at(level : Int)\n        labels {level as level}\n        case not_found\n            instead level\n        case broken\n            instead level\n    end\n    _::give_up\n        case not_found\n            return\n        case broken\n            return\n    end\nend \\\\ group.handler level_failed\n\n";

// trace: D97, D98, D110, Unio D42, D43, D44
#[test]
fn d110_handlers_are_used_as_if_their_cases_were_written_at_the_call() {
    let script = format!(
        "{LOADERS}{GROUP}proc try_both\n    lost = load_level(\"swamp\") ?? _::^give_up\n    show_msg(\"never {{lost}}\")\nend\n\na = load_level(\"forest\") ?? _::start_over\nb = load_save(\"slot1\") ?? level_failed::start_at(level: 3)\nc = load_level(\"cave\") otherwise\n    include _::start_over\nend\nd = load_level(\"swamp\") otherwise\n    include _::start_at(level: 9)\nend\nshow_msg(\"{{a}} {{b}} {{c}} {{d}}\")\ntry_both()\nshow_msg(\"after\")\n"
    );
    assert_eq!(shows(&script), ["1 3 7 9", "after"]);
}

// trace: D98, D110, Unio D42
#[test]
fn d110_handler_refusals() {
    let with = |line: &str| format!("{LOADERS}{GROUP}{line}\nshow_msg(\"{{a}}\")\n");
    assert!(refusal(&with("a = load_level(\"x\") ?? _::give_up")).contains("::^give_up"));
    assert!(refusal(&with("a = load_level(\"x\") ?? _::^start_over")).contains("takes no `^`"));
    assert!(refusal(&with("a = load_level(\"x\") ?? _::begin_again")).contains("has `_::begin_again`"));
    assert!(
        refusal(&with("a = load_level(\"x\") ?? level_failed::begin_again"))
            .contains("has no handler `level_failed::begin_again`")
    );
    let one_line = refusal(&with("a = load_level(\"x\") otherwise level_failed::start_over"));
    assert!(one_line.contains("a = load_level(\"x\") ?? level_failed::start_over"), "{one_line}");
    let twice =
        with("a = load_level(\"x\") otherwise\n    include _::start_over\n    case broken\n        instead 2\nend");
    assert!(refusal(&twice).contains("handled twice"), "{}", refusal(&twice));
    let second = GROUP.replace("group.handler level_failed", "group.handler save_failed");
    let both = format!("{LOADERS}{GROUP}{second}a = load_level(\"x\") ?? _::start_over\nshow_msg(\"{{a}}\")\n");
    assert!(refusal(&both).contains("could be"), "{}", refusal(&both));
    assert!(refusal("kinds.handler level_failed\nend\n").contains("`group.handler`"));
}

// trace: D107, D128
#[test]
fn d107_d128_ranged_numbers_are_checked_where_values_land() {
    let script = "mut hp[min.clamp: 0, max.clamp: 100] <- 100\nhp <- hp - 150\nlow = hp\nhp <- hp + 500\nrecord Stats\n    level : Int[min.clamp: 1, max.clamp: 10]\nend\nstats = Stats{level: 50}\nproc volume(v : Int[min.clamp: 0, max.clamp: 100]) -> Int\n    return v\nend\nloud = volume(170)\nshow_msg(\"{low} {hp} {stats'level} {loud}\")\n";
    assert_eq!(shows(script), ["0 100 10 100"]);
    let hard = "mut gold[min: 0] <- 10\nproc spend(amount : Int)\n    gold <- gold - amount\nend\nspend(20)\nshow_msg(\"{gold}\")\n";
    assert!(refusal(hard).contains("this value is below its type's `min: 0`"), "{}", refusal(hard));
    assert!(refusal("gold[min: 0] = -5\nshow_msg(\"{gold}\")\n").contains("below its type's `min: 0`"));
    let argument = "proc volume(v : Int[min: 0, max: 100])\n    show_msg(\"{v}\")\nend\nvolume(150)\n";
    assert!(refusal(argument).contains("above its type's `max: 100`"), "{}", refusal(argument));
    let bin_rats = "speed[min.clamp: 0.0, max.clamp: 12.5] = 20.0\nshow_msg(\"{speed}\")\n";
    assert_eq!(shows(bin_rats), ["12.5"]);
}

// trace: D254. An exact number never rounds in front of its point: past 34 digits it grows, whole, and comes back.
#[test]
fn d254_an_exact_number_grows_in_front_of_its_point() {
    let count = "mut gold <- exactly 9999999999999999999999999999999999\nfor turn from 1 to 3\n    gold <- _ + 1\n    show_msg(\"{turn} {gold}\")\nend\ngold <- _ - 5\nback = gold + 0.5 - 0.5\nshow_msg(\"{gold} {back}\")\n";
    assert_eq!(
        shows(count),
        [
            "1 10000000000000000000000000000000000",
            "2 10000000000000000000000000000000001",
            "3 10000000000000000000000000000000002",
            "9999999999999999999999999999999997 9999999999999999999999999999999998"
        ]
    );
    let rounded = "big = exactly 10000000000000000000000000000000001\na = big + 0.5\nb = big * 1.05\nc = big / 4\nd = big eq big + 0.25\ne = big as Int\nshow_msg(\"{a} {b} {c} {d}\")\n";
    assert!(refusal(rounded).contains("nothing says how it becomes a whole one"), "{}", refusal(rounded));
    assert_eq!(
        shows(&rounded.replace("big as Int", "(big as.floor Int) - 1").replace("{d}", "{d} {e}")),
        [
            "10000000000000000000000000000000002 10500000000000000000000000000000001 2500000000000000000000000000000000 true 10000000000000000000000000000000000"
        ]
    );
    let whole = "n = 123456789012345678901234567890123456789012\nexact = exactly 0.5 + n\nm = n as Decimal\nsame = m eq n\nread = \"123456789012345678901234567890123456789012.75\" as Decimal ?? 0\nshow_msg(\"{exact} {m} {same} {read} {read, places: 2}\")\n";
    assert_eq!(
        shows(whole),
        [
            "123456789012345678901234567890123456789012 123456789012345678901234567890123456789012 true 123456789012345678901234567890123456789013 123456789012345678901234567890123456789013.00"
        ]
    );
    let digits = "x = exactly 123456789012345678901234567890123456789012.5\nshow_msg(\"{x}\")\n";
    assert!(refusal(digits).contains("has more digits than an exact number keeps"), "{}", refusal(digits));
    let power = "x = exactly 2\ny = x ** 200\nr = sqrt(y)\nlow = min(y, x)\nheld = clamp(-y, low: -3, high: 5)\nshow_msg(\"{y} {r} {low} {held}\")\n";
    assert_eq!(
        shows(power),
        ["1606938044258990275541962092341162602522202993782792835301376 1267650600228229401496703205376 2 -3"]
    );
    for by in ["0", "exactly 0.00"] {
        let zero = format!("x = exactly 1\ny = x / {by}\nshow_msg(\"{{y}}\")\n");
        assert!(refusal(&zero).contains("this divides by zero"), "{}", refusal(&zero));
    }
    let old = "proc total(n : HugeDecimal) -> Int\n    return n as.floor Int\nend\n";
    assert!(refusal(old).contains("fix:     `proc total(n : Decimal) -> Int`"), "{}", refusal(old));
}

// trace: D172, D243, Building rule 5. Sums of whole numbers, whose numbers the compiler adds up and which it works out once,
// give what they'd give one step at a time, at both ends of what 64 bits hold too.
#[test]
fn d243_sums_are_the_same_however_theyre_worked_out() {
    let script = "proc pair(i : Int, j : Int) -> Int\n    return (i + j) * (i + j + 1) div.floor 2 + i + 1\nend\n\nitems = {5, 6, 7}\nfor_each item at offset j in items\n    a = 10 + j + 1 - 3\n    b = j - item - 2 + j\n    c = 9223372036854775806 + j + 1 - 1\n    d = pair(j, 4) + pair(4, j)\n    e = items[offset: j] + j\n    same = j + item > 6 and j + item < 9 or j + item eq 5\n    f = item - (j + 1) - (2 - j)\n    show_msg(\"{j} {a} {b} {c} {d} {e} {same} {f}\")\n    if j > 0\n        for_each other at offset k in items\n            g = j + k + other + 1\n            h = j + k\n            show_msg(\"{g} {h}\")\n        end\n    end\nend\n";
    let answer: Vec<String> = {
        let pair = |i: i128, j: i128| (i + j) * (i + j + 1) / 2 + i + 1;
        let items = [5i128, 6, 7];
        let mut lines = Vec::new();
        for (j, item) in (0i128..).zip(items) {
            let same = (j + item > 6 && j + item < 9) || j + item == 5;
            lines.push(format!(
                "{j} {} {} {} {} {} {same} {}",
                8 + j,
                2 * j - item - 2,
                9_223_372_036_854_775_806i128 + j,
                pair(j, 4) + pair(4, j),
                item + j,
                item - 3
            ));
            if j > 0 {
                lines.extend((0i128..).zip(items).map(|(k, other)| format!("{} {}", j + k + other + 1, j + k)));
            }
        }
        lines
    };
    assert_eq!(shows(script), answer);
}

// trace: D14, D127. A tiny number to a huge power is nothing, found with next to no work: it once froze its host, working out
// ten to that power to round it away.
#[test]
fn d127_a_power_too_small_to_hold_is_zero() {
    let script =
        "x = exactly 0.5\nn = 1000000000000\ny = x ** n\nz = exactly 2 ** -n\nshow_msg(\"{y eq 0} {z eq 0}\")\n";
    let script = script.replace("{y eq 0} {z eq 0}", "{y, places: 2} {z, places: 2}");
    assert_eq!(shows(&script), ["0.00 0.00"]);
    let digits = "x = exactly 1.01\ny = x ** 1000000\nlong = (y as Text)'len\nshow_msg(\"{long}\")\n";
    let stopped = run(digits).map_or_else(|error| error, |shown| shown.join(""));
    assert!(stopped == "4322" || stopped.contains("ran out of steps"), "{stopped}");
}

// trace: D14, D254. Growing costs steps and memory as it goes, so a script that never stops growing is stopped.
#[test]
fn d254_growing_is_counted() {
    let forever = "mut gold <- exactly 4.99\nwhile true\n    gold <- _ * _\nend\n";
    let stopped = run(forever).err().unwrap_or_default();
    assert!(stopped.contains("ran out of steps") || stopped.contains("memory"), "{stopped}");
    let power = "x = exactly 1.000001\ny = x ** 9223372036854775807\nshow_msg(\"{y}\")\n";
    let stopped = run(power).err().unwrap_or_default();
    assert!(stopped.contains("ran out of steps") || stopped.contains("memory"), "{stopped}");
}

// trace: D243, D14. Work on a big number is counted in its 32-bit pieces, 64 of them a step, so multiplying one by a small
// number costs as many as the big one has.
#[test]
fn d243_multiplying_by_a_small_number_is_counted_once_through() {
    let script = "mut n <- 1\nfor turn from 1 to 5000\n    n <- _ * 105\n    if turn eq 5000\n        show_msg(\"done\")\n    end\nend\n";
    assert_eq!(shows(script), ["done"]);
}

// trace: D256, D128, D103. An exact number's limits, on a name, a field, a parameter and a result, as the others'.
#[test]
fn d256_an_exact_number_has_limits_too() {
    let script = "floor = exactly 1.50\nrecord Shop\n    till : Decimal[min.clamp: floor, max: 100]\nend\n\nproc pay(amount : Decimal[min: 0.01]) -> Decimal[max.clamp: 9.99]\n    return amount * 2\nend\n\nmut shop <- Shop{till: exactly 0.10}\nlow = shop'till\nshop'till <- _ + 98.5\na = pay(exactly 3.00)\nb = pay(exactly 30.00)\nshow_msg(\"{low} {shop'till} {a} {b}\")\n";
    assert_eq!(shows(script), ["1.50 100.00 6.00 9.99"]);
    let hard = "mut gold[min: 0] <- exactly 4.99\ngold <- _ - 5\n";
    assert!(refusal(hard).contains("this value is below its type's `min: 0`"), "{}", refusal(hard));
    assert!(refusal(hard).contains("`-0.01` lands"), "{}", refusal(hard));
    assert!(refusal("gold[min: 5] = exactly 4.99\nshow_msg(\"{gold}\")\n").contains("below its type's `min: 5`"));
    assert!(refusal("gold[min: 7, max: 6.5] = exactly 7\nshow_msg(\"{gold}\")\n").contains("above its highest"));
}

// trace: D107, D108, D109, D114
#[test]
fn d108_d109_d114_maths() {
    let script = "x = 3\nsquare = x ** 2\narea = 2 * x ** 2\nroot = 2.0 ** 0.5\nangle = atan2(y: 1.0, x: 1.0)\nwave = sin(1.0)\nfar = abs(-7)\nlow = min(3.5, 2.5)\nhigh = max(2, 9)\nheld = clamp(150, low: 0, high: 100)\npart = lerp(0.0, to: 10.0, by: 0.25)\nshow_msg(\"{square} {area} {root} {pi} {angle} {wave} {far} {low} {high} {held} {part}\")\n";
    assert_eq!(
        shows(script),
        ["9 18 ~1.4142135623730951 ~3.141592653589793 ~0.7853981633974483 ~0.8414709848078965 7 2.5 9 100 2.5"]
    );
    assert_eq!(shows("big = 2 ** 70\nshow_msg(\"{big}\")\n"), ["1180591620717411303424"]);
    assert!(refusal("half = 2 ** -1\nshow_msg(\"{half}\")\n").contains("negative power"));
    assert!(refusal("x = asin(2.0)\nshow_msg(\"{x}\")\n").contains("from -1 to 1"));
    assert!(refusal("pi = 3.0\nshow_msg(\"{pi}\")\n").contains("one of Lohk's own words"));
    assert!(refusal("mixed = min(1, 2.0)\nshow_msg(\"{mixed}\")\n").contains("one type"));
    assert!(refusal("x = newln\nshow_msg(x)\n").contains("{newln}"));
}

#[test]
fn d112_d120_d122_units_convert_where_exact_and_measure_with_in() {
    // trace: D227. An `Int` with a unit goes into a `BinRat` with one only written out.
    let script = "total = 2 secs + 500 ms\nseconds = total to secs\nwait_for = 2.5 secs\nspeed = 120.0 px per secs\nstep = speed * 0.5 secs\nshow_msg(\"{total} {seconds} {total to ms} {wait_for} {step}\")\n";
    assert_eq!(shows(script), ["2500 ms 2.5 2500 2.5 secs 60.0 px"]);
    assert!(refusal("x = 2 secs + 3 px\nshow_msg(\"{x}\")\n").contains("units of different groups"));
    assert!(refusal("x = 2 secs\ny = x to px\nshow_msg(\"{y}\")\n").contains("isn't measured in `px`"));
    let pause = "proc pause(time : Int[unit: secs])\n    show_msg(\"{time}\")\nend\n";
    assert!(refusal(&format!("{pause}pause(1500 ms)\n")).contains("isn't always a whole number"));
    assert!(refusal(&format!("{pause}pause(2)\n")).contains("`pause(2 secs)`"));
}

#[test]
fn d113_angles_take_units_and_a_radian_is_180_over_pi_degrees() {
    let script = "up = sin(90 degs)\nside = cos(0.5 turns)\naim = atan2(y: 3.0 px, x: 3.0 px)\nhalf = 0.5 turns\nshow_msg(\"{up} {side} {aim} {aim to degs} {half to rads}\")\n";
    assert_eq!(shows(script), ["1.0 -1.0 ~0.7853981633974483 rads 45.0 ~3.141592653589793"]);
    assert!(refusal("x = 2 degs + 1 rads\nshow_msg(\"{x}\")\n").contains("isn't always a whole number"));
    assert!(refusal("x = sin(2 secs)\nshow_msg(\"{x}\")\n").contains("angle"));
}

#[test]
fn d121_points_and_spans() {
    let script = "mut x <- 100.0 px.point\nx <- x + 5.0 px\ngap = x - 40.0 px.point\nshow_msg(\"{x} {gap}\")\n";
    assert_eq!(shows(script), ["105.0 px.point 65.0 px"]);
    assert!(refusal("a = 1.0 px.point\nb = a + a\nshow_msg(\"{b}\")\n").contains("point"));
}

#[test]
fn d123_a_script_declares_its_own_units() {
    let script = "group.unit money\n    _::cents base\n    _::dollars = 100 cents\nend\nprice = 3 dollars + 50 cents\nshow_msg(\"{price} {price to dollars}\")\n";
    assert_eq!(shows(script), ["350 cents 3.5"]);
    let inexact =
        "group.unit length\n    _::m base\n    _::ft = ~0.3048 m\nend\nlong = 10 ft + 1 m\nshow_msg(\"{long}\")\n";
    assert!(refusal(inexact).contains("isn't always a whole number"));
    let two_bases = "group.unit money\n    _::cents base\n    _::dollars base\nend\nx = 1 cents\nshow_msg(\"{x}\")\n";
    assert!(refusal(two_bases).contains("exactly one"));
}

// trace: D111, D123
#[test]
fn d111_a_host_gives_its_doors_and_groups_units() {
    let run = |source: &str| -> Result<Vec<String>, String> {
        let shown = Arc::new(Mutex::new(Vec::new()));
        let mut doors = Doors::new();
        let into = Arc::clone(&shown);
        let push = move |text: String| into.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(text);
        let text = |message: lohk::Message| message.text();
        doors.add("show_msg", push.clone()).map_err(text)?;
        doors.add_unit_group("money", &[("cents", "base"), ("dollars", "100 cents")]).map_err(text)?;
        doors
            .add("wait", move |seconds: f64| push(format!("waited {seconds}")))
            .and_then(|door| door.units([Some("secs")]))
            .map_err(text)?;
        doors.add("now", || 1.5).and_then(|door| door.result_unit("secs")).map_err(text)?;
        doors.add("pay", |cents: i64| cents).and_then(|door| door.units([Some("cents")])).map_err(text)?;
        match Script::load("test.lohk", source, &doors, LIMITS) {
            Ok(_) => Ok(shown.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()),
            Err(Error::Refused(messages)) => Err(messages.text()),
            Err(other) => Err(other.to_string()),
        }
    };
    assert_eq!(
        run("wait(500.0 ms)\nstarted = now()\nshow_msg(\"{started}\")\npaid = pay(2 dollars)\nshow_msg(\"{paid}\")\n"),
        Ok(vec!["waited 0.5".to_owned(), "1.5 secs".to_owned(), "200".to_owned()])
    );
    let plain = run("wait(2)\n").err().unwrap_or_default();
    assert!(plain.contains("wait(2.0 secs)"), "{plain}");
    assert!(run("wait(2.0 px)\n").err().unwrap_or_default().contains("px"));
    let mut doors = Doors::new();
    assert!(doors.add_unit_group("time", &[("ticks", "base")]).is_err());
    assert!(doors.add_unit_group("money", &[("cents", "base"), ("dollars", "100 euros")]).is_err());
    assert!(doors.add("say", |_text: String| ()).and_then(|door| door.units([Some("secs")])).is_err());
}

#[test]
fn d133_d134_angles_from_plain_numbers_stay_plain() {
    let script = "a = atan2(y: 0.0, x: 0.0)\nb = atan2(y: 1.0, x: 1.0) - 0.5\nc = asin(1.0)\nd = atan2(y: -0.0, x: -1.0)\ne = atan2(y: 0.0 px, x: 0.0 px)\nshow_msg(\"{a} {b} {c} {d} {e}\")\n";
    assert_eq!(shows(script), ["0.0 ~0.2853981633974483 ~1.5707963267948966 ~3.141592653589793 0.0 rads"]);
}

// trace: D115, D243
#[test]
fn d243_a_whole_number_never_overflows() {
    let script = "mut cookies <- 0\nclicks = 9223372036854775807\ncookies <- cookies + clicks\ncookies <- cookies * clicks\nbest = cookies div.floor 1000\nsmall = 42\nback = small + 1\nbig = 2\npower = big ** 100\nread = 123456789012345678901234567890\nwritten = read - read + 100000000000000000000000\nshow_msg(\"{cookies} {best} {back} {power} {read} {written}\")\n";
    assert_eq!(
        shows(script),
        [
            "85070591730234615847396907784232501249 85070591730234615847396907784232501 43 1267650600228229401496703205376 123456789012345678901234567890 100000000000000000000000"
        ]
    );
    assert!(
        refusal("x = 2\ny = x + 0.5\nshow_msg(\"{y}\")\n")
            .contains("has a whole number on one side and a number written with a point on the other")
    );
    assert!(refusal("x = 7\ny = x / 2\nshow_msg(\"{y}\")\n").contains("leaves a remainder"));
}

#[test]
fn d116_d119_d124_d125_decimals_are_exact_and_keep_their_places() {
    let script = "mut gold <- exactly 0.0\nprice = exactly 4.99\ngold <- gold + price * 3\nhalf = 0.5 + gold\na = exactly 1.50\nb = a + 1.50\nsame = b eq 3.0\nten = exactly 10.0\nthird = ten / 3\nshow_msg(\"{gold} {half} {b} {same} {third} {third, places: 2}\")\n";
    assert_eq!(shows(script), ["14.97 15.47 3.00 true 3.333333333333333333333333333333333 3.33"]);
    assert!(refusal("x = exactly 1.5 + ~0.1\nshow_msg(\"{x}\")\n").contains("takes no `~`"));
    assert!(refusal("x = exactly 1.5\ny = 2.0\nz = x + y\nshow_msg(\"{z}\")\n").contains("mixes with no exact number"));
}

#[test]
fn d126_converting_between_number_types() {
    let script = "price = exactly 4.99\nf = price as.floor Int\nn = price as.nearest Int\nbin_rat = price as BinRat ?? 0.0\nshown = ~0.1 as.shown Decimal\nnearest = ~0.1 as.nearest Decimal\nread = \" 12.50 \" as Decimal ?? 0.0\nbad = \"twelve\" as Decimal ?? 0.0\nhuge = exactly 1.25\nwhole = huge as.ceil Int\nshow_msg(\"{f} {n} {bin_rat} {shown} {nearest} {read} {bad} {whole}\")\n";
    assert_eq!(shows(script), ["4 5 ~4.99 0.1 0.1000000000000000055511151231257827 12.50 0.0 2"]);
    assert!(refusal("x = ~0.1 as Decimal\nshow_msg(\"{x}\")\n").contains("nothing says which exact number it becomes"));
    assert!(
        refusal("x = exactly 2.5\ny = x as Int ?? 0\nshow_msg(\"{y}\")\n")
            .contains("nothing says how it becomes a whole one")
    );
}

#[test]
fn d127_operations_on_the_new_number_types() {
    let script = "pot = exactly 10.00\nshare = pot div.floor 3\nleft = pot rem.floor 3\nr = exactly 2.25\nroot = sqrt(r)\nsquare = r ** 2\nsize = abs(-r)\nlow = min(r, 1.5)\nmid = lerp(r, to: 4.25, by: 0.5)\nshow_msg(\"{share} {left} {root} {square} {size} {low} {mid}\")\n";
    assert_eq!(shows(script), ["3 1.00 1.5 5.0625 2.25 1.5 3.250"]);
    assert!(refusal("x = 4\ny = sqrt(x)\nshow_msg(\"{y}\")\n").contains("`sqrt` takes"));
}

// trace: D107, D115, D120
#[test]
fn d243_a_big_whole_number_takes_units_and_limits() {
    let script = "mut x[min.clamp: 0, max.clamp: 1000] <- 5\nx <- x * 1000\nbig = 99999999999999999999\ny[max.clamp: 7] = big\nmut gold <- 250 * 1 cents\ngold <- gold + 2 dollars\nw = gold to cents\nmore = gold > 3 dollars\nshow_msg(\"{x} {y} {gold} {w} {more}\")\ngroup.unit money\n    _::cents base\n    _::dollars = 100 cents\nend\n";
    assert_eq!(shows(script), ["1000 7 450 cents 450 true"]);
    assert!(refusal("h[min: 0] = -5\nshow_msg(\"{h}\")\n").contains("below its type's `min: 0`"));
}

// trace: D146, D157, D158
#[test]
fn d146_d157_d158_return_for_each_and_eq_are_the_words() {
    let script = "proc twice(n : Int) -> Int\n    return n * 2\nend\nmut total <- 0\nfor_each n in {1, 2}\n    if n not_eq 2\n        total <- total + twice(n)\n    end\nend\nsame = total eq 2\nshow_msg(\"{total} {same}\")\n";
    assert_eq!(shows(script), ["2 true"]);
    // `each` alone is a name, now that `for_each` is one keyword; `for` is a keyword again, for counting (D172).
    assert_eq!(shows("each = 2\nshow_msg(\"{each}\")\n"), ["2"]);
    assert!(!refusal("for <- 1\n").is_empty());
    // `ret`, `incl` and `use` are plain names again.
    assert_eq!(shows("ret = 1\nincl = 2\nuse = 3\nshow_msg(\"{ret} {incl} {use}\")\n"), ["1 2 3"]);
    let old = "proc one -> Int\n    ret 1\nend\n";
    assert!(refusal(old).contains("comes after the end of this line's statement"), "{}", refusal(old));
    assert!(!refusal("a <- 1\nb <- a == 1\n").is_empty());
    assert!(!refusal("a <- 1\nb <- a != 1\n").is_empty());
    let failing = "proc pick(n : Int) -> Int ! {low}\n    if n < 0\n        fail low\n    else\n        return n\n    end\nend\nv = pick(-1) otherwise\n    case low\n        instead 7\nend\nshow_msg(\"{v}\")\n";
    assert_eq!(shows(failing), ["7"]);
}

// trace: D131, Unio D42
#[test]
fn d131_a_handler_missing_a_case_after_question_marks_is_named_as_a_handler() {
    let script = "proc load(name : Text) -> Int ! {not_found, broken}\n    if name eq \"cave\"\n        fail not_found\n    elif name eq \"ruin\"\n        fail broken\n    else\n        return 3\n    end\nend\n\ngroup.handler load_failed\n    handles {load}\n    _::start_over\n        case not_found\n            instead 1\n    end\nend\n\nlevel = load(\"cave\") ?? _::start_over\nshow_msg(\"{level}\")\n";
    assert!(refusal(script).contains("this handler has no `case` for `broken`"), "{}", refusal(script));
    let included =
        script.replace("load(\"cave\") ?? _::start_over", "load(\"cave\") otherwise\n    include _::start_over\nend");
    assert!(refusal(&included).contains("this `otherwise` has no `case` for `broken`"), "{}", refusal(&included));
}

// trace: D147
#[test]
fn d147_underscore_reads_what_the_change_changes() {
    let name = "mut score <- 5\nscore <- _ * _ + 1\nshow_msg(\"{score}\")\n";
    assert_eq!(shows(name), ["26"]);
    // A position is worked out once, before the value, so `bump` growing the list doesn't move it.
    let once = "mut g <- {3}\nproc bump -> Int\n    g |> add(9)\n    return 1\nend\ng[pos: g'len] <- bump() + _\nshow_msg(\"{g}\")\n";
    assert_eq!(shows(once), ["{4, 9}"]);
    // A key's value is read as a lookup is, so it may be missing.
    let counts = "mut d <- {:}\nd[key: \"a\"] <- (_ ?? 0) + 1\nd[key: \"a\"] <- (_ ?? 0) + 1\nn = d[key: \"a\"] ?? 0\nshow_msg(\"{n}\")\n";
    assert_eq!(shows(counts), ["2"]);
    let bare = "mut d <- {:}\nd[key: \"a\"] <- _ + 1\n";
    assert!(refusal(bare).contains("this can fail with `missing`"), "{}", refusal(bare));
    // Through a way into a part of a part.
    let deep = "record P\n    hp : Int\nend\nmut ps <- {{P{hp: 1}}, {P{hp: 5}}}\nps[pos: 2][pos: 1]'hp <- _ * 10\nv = ps[pos: 2][pos: 1]'hp\nshow_msg(\"{v}\")\n";
    assert_eq!(shows(deep), ["50"]);
    let making = "y = _ + 1\nshow_msg(\"{y}\")\n";
    assert!(refusal(making).contains("`_` is the value of what a `<-` changes"), "{}", refusal(making));
}

// trace: D148, D149
#[test]
fn d148_d149_measuring_is_written_to_and_maths_before_it_is_bracketed() {
    assert_eq!(shows("total = 2 secs + 500 ms\nms = total to ms\nshow_msg(\"{ms} {total to secs}\")\n"), ["2500 2.5"]);
    let bare = "a = 2 secs\nb = 500 ms\nc = a + b to ms\n";
    let refused = refusal(bare);
    assert!(refused.contains("c = (a + b) to ms"), "{refused}");
}

// trace: D17. A check failing in an instruction made of a whole loop points at its maths, as it did when they were two.
#[test]
fn d17_a_fused_instruction_points_at_its_maths() {
    let sum = "proc total(xs : List<BinRat>) -> BinRat\n    mut sum <- 10.0 ** 308.0\n    for_each x in xs\n        sum <- _ + x\n    end\n    return sum\nend\nc = total({1.0, 10.0 ** 308.0})\nshow_msg(\"{c}\")\n";
    assert!(refusal(sum).contains("test.lohk:4:16"), "{}", refusal(sum));
}

// trace: D243. Maths and a call, or a return, in one instruction grow past 64 bits as they would apart.
#[test]
fn d243_fused_instructions_grow_too() {
    let call = "proc down(n : Int) -> Int\n    if n < -9223372036854775806\n        return n\n    else\n        return down(n - 3)\n    end\nend\na = down(-9223372036854775800)\nshow_msg(\"{a}\")\n";
    assert_eq!(shows(call), ["-9223372036854775809"]);
    let sum = "proc add(a : Int, b : Int) -> Int\n    return a + b\nend\nc = add(9223372036854775807, 1)\nd = add(c, -1)\nshow_msg(\"{c} {d}\")\n";
    assert_eq!(shows(sum), ["9223372036854775808 9223372036854775807"]);
}

// trace: D107, D115, D243. An `Int`'s limits may be past 64 bits.
#[test]
fn d243_a_limit_past_64_bits() {
    let clamped = "mut x[max.clamp: 100000000000000000000] <- 5\nx <- x * 100000000000000000000\nshow_msg(\"{x}\")\n";
    assert_eq!(shows(clamped), ["100000000000000000000"]);
    let checked =
        "mut y[max: 100000000000000000000] <- 1\ny <- y * 10000000000\nshow_msg(\"{y}\")\ny <- y * 100000000000\n";
    assert!(refusal(checked).contains("above its type's `max: 100000000000000000000`"), "{}", refusal(checked));
    let written = "z[max: 100000000000000000000] = 200000000000000000000\nshow_msg(\"{z}\")\n";
    assert!(refusal(written).contains("this is above its type's `max: 100000000000000000000`"), "{}", refusal(written));
    let crossed = "w[min: 100000000000000000000, max: 5] = 7\nshow_msg(\"{w}\")\n";
    assert!(refusal(crossed).contains("lowest edge is above its highest"), "{}", refusal(crossed));
    let same = "a[max: 100000000000000000000] = 5\nb[max: 100000000000000000000] = a\nshow_msg(\"{b}\")\n";
    assert_eq!(shows(same), ["5"]);
}

// trace: D161. Generic procedures: one copy per set of types, every value's holders counted right, and what a type
// parameter can do, or a host's call to one, left undecided.
#[test]
fn d161_generic_procedures_fill_in_their_types_at_each_call() {
    let nested = "proc wrap<?Item: any.type>(a : ?Item) -> List<?Item>\n    return {a, a}\nend\nproc twice<?Item: any.type>(a : ?Item) -> List<List<?Item>>\n    inner = wrap(a)\n    return {inner, wrap(a)}\nend\nnames = twice(\"Ann\")\nnumbers = twice(4)\nshow_msg(\"{names} {numbers}\")\n";
    assert_eq!(shows(nested), ["{{\"Ann\", \"Ann\"}, {\"Ann\", \"Ann\"}} {{4, 4}, {4, 4}}"]);
    let failing = "proc pick<?Item: any.type>(items : List<?Item>, spot : Int) -> ?Item ! {missing}\n    if spot > items'len\n        fail missing\n    else\n        return items[pos: spot]\n    end\nend\nmut held <- {\"a\", \"b\"}\nfirst = pick(held, 1) ?? \"none\"\nheld[pos: 1] <- \"z\"\nlater = pick(held, 5) ?? \"none\"\nshow_msg(\"{first} {later} {held}\")\n";
    assert_eq!(shows(failing), ["a none {\"z\", \"b\"}"]);
    let from_result = "proc first<?Item: any.type>(items : List<?Item>) -> Maybe<?Item>\n    for_each item in items\n        return Maybe.some{value: item}\n    end\n    return Maybe.none\nend\nempty = {}\ntop = first(empty)\nshown = top ?? \"nobody\"\nshow_msg(shown)\n";
    assert_eq!(shows(from_result), ["nobody"]);
    let recursive = "proc count<?Item: any.type>(items : List<?Item>, n : Int) -> Int\n    if n eq 0\n        return items'len\n    else\n        return count(items, n - 1)\n    end\nend\nc = count({\"a\"}, 3)\nshow_msg(\"{c}\")\n";
    assert_eq!(shows(recursive), ["1"]);
    // Maths on a type parameter with no requirement is refused (D166).
    let maths = "proc both<?Item: any.type>(a : ?Item, b : ?Item) -> ?Item\n    return a + b\nend\nx = both(1, 2)\nshow_msg(\"{x}\")\n";
    let refused = refusal(maths);
    assert!(refused.contains("`?Item` has no requirement that allows `+`"), "{refused}");
    let unused = "proc keep<?Item: any.type, ?Other: any.type>(a : ?Item) -> ?Item\n    return a\nend\nx = keep(1)\nshow_msg(\"{x}\")\n";
    assert!(refusal(unused).contains("`?Other` isn't in `keep`'s parameters or result"), "{}", refusal(unused));
    let outside = "proc keep(x : ?Item) -> ?Item\n    return x\nend\n";
    assert!(refusal(outside).contains("`?Item` isn't one of this procedure's type parameters"), "{}", refusal(outside));
    let twice = "proc keep<?Item: any.type, ?Item: any.type>(a : ?Item) -> ?Item\n    return a\nend\nx = keep(1)\nshow_msg(\"{x}\")\n";
    assert!(refusal(twice).contains("two type parameters are named `?Item`"), "{}", refusal(twice));
    let growing = "proc grow<?Item: any.type>(a : ?Item, n : Int) -> Int\n    if n eq 0\n        return 0\n    else\n        return grow({a}, n - 1)\n    end\nend\ng = grow(1, 20000)\nshow_msg(\"{g}\")\n";
    assert!(refusal(growing).contains("nested more than 100 deep"), "{}", refusal(growing));
}

// trace: D161. A host's call to a generic procedure stops as not designed yet; its instances keep every value's
// holders right.
#[test]
fn d161_a_host_calls_no_generic_procedure_and_instances_keep_their_counts() {
    let source = "proc pair<?Item: any.type>(a : ?Item) -> List<?Item>\n    return {a, a}\nend\nproc names -> Int\n    both = pair(\"Bo\")\n    return both'len\nend\n";
    let doors = Doors::new();
    let Ok(mut script) = Script::load("generic.lohk", source, &doors, LIMITS) else {
        panic!("the script didn't load");
    };
    let called = script.call_values("pair", &[lohk::Argument { label: None, value: lohk::Value::Int(1) }]);
    assert!(
        matches!(&called, Err(Error::Refused(messages)) if messages.text().contains("a generic procedure")),
        "{called:?}"
    );
    assert!(matches!(script.call_values("names", &[]), Ok(lohk::Called::Finished(lohk::Value::Int(2)))));
    assert_eq!(script.audit(), Ok(()));
}

// trace: D164. Methods: `proc`s inside a record or `one_of`, called only with a dot, two types sharing a name.
#[test]
fn d164_methods_are_procs_inside_their_type_called_with_a_dot() {
    let script = "record Enemy\n    name : Text\n    hp : Int\n\n    proc is_alive(enemy : Enemy) -> Bool\n        return enemy'hp > 0\n    end\n\n    proc hurt(enemy : Enemy, by : Int) -> Enemy\n        return Enemy{name: enemy'name, hp: enemy'hp - by}\n    end\n\n    proc size(enemy : Enemy) -> Int\n        return enemy'hp div.floor 10\n    end\nend\n\none_of Tree\n    leaf\n    node{left : Tree, right : Tree}\n\n    proc size(of : Tree) -> Int\n        match of\n            case leaf\n                return 1\n            case node{left, right}\n                return 1 + (left |> size) + (right |> size);\n        end\n    end\nend\n\ngoblin = Enemy{name: \"Goblin\", hp: 30}\nforest = Tree.node{left: Tree.leaf, right: Tree.leaf}\na = goblin |> hurt(30) |> is_alive;\nb = Enemy{name: \"Ghost\", hp: 50} |> size\nc = forest |> size\nshow_msg(\"{a} {b} {c}\")\n";
    assert_eq!(shows(script), ["false 5 3"]);
    let plain = "record Enemy\n    hp : Int\n\n    proc twice(enemy : Enemy) -> Int\n        return enemy'hp * 2\n    end\nend\ng = Enemy{hp: 4}\nx = twice(g)\nshow_msg(\"{x}\")\n";
    assert!(
        refusal(plain).contains("`x = g |> twice`") && refusal(plain).contains("a method is called with `|>`"),
        "{}",
        refusal(plain)
    );
    let wrong_first = "record Enemy\n    hp : Int\n\n    proc hp_of(x : Int) -> Int\n        return x\n    end\nend\n";
    assert!(refusal(wrong_first).contains("isn't a value of `Enemy`"), "{}", refusal(wrong_first));
    let twice = "record Enemy\n    hp : Int\n\n    proc size(e : Enemy) -> Int\n        return e'hp\n    end\n\n    proc size(e : Enemy) -> Int\n        return e'hp\n    end\nend\n";
    assert!(refusal(twice).contains("`Enemy` has two methods named `size`"), "{}", refusal(twice));
    let late = "record Enemy\n    hp : Int\n\n    proc size(e : Enemy) -> Int\n        return e'hp\n    end\n    name : Text\nend\n";
    assert!(refusal(late).contains("a field comes after a method"), "{}", refusal(late));
    let source = "record Enemy\n    hp : Int\n\n    proc size(e : Enemy) -> Int\n        return e'hp\n    end\nend\n";
    let Ok(mut loaded) = Script::load("methods.lohk", source, &Doors::new(), LIMITS) else {
        panic!("the script didn't load");
    };
    // trace: D226. A host calls a method by its type and name, the value first.
    let called = loaded.call_values(
        "Enemy.size",
        &[lohk::Argument { label: None, value: lohk::Value::Record(vec![lohk::Value::Int(9)]) }],
    );
    assert!(matches!(&called, Ok(Called::Finished(lohk::Value::Int(9)))), "{called:?}");
}

// trace: D165. A method whose first parameter is `mut` changes the mutable variable it's called on, and only that.
#[test]
fn d165_a_mut_first_parameter_changes_the_variable_it_is_called_on() {
    let kept = "record Spot\n    x : Int\n    y : Int\n\n    proc nudge(mut spot : Spot, by : Int)\n        spot'x <- _ + by\n        if spot'x > 10\n            return\n        else\n            spot'y <- _ + 1\n        end\n    end\nend\n\nmut here <- Spot{x: 1, y: 1}\nhere |> nudge(5)\nhere |> nudge(5)\nshow_msg(\"{here'x} {here'y}\")\nkept = here\nhere |> nudge(1)\nshow_msg(\"{here'x} {kept'x}\")\n";
    assert_eq!(shows(kept), ["11 2", "12 11"]);
    let top_level = "record Bag\n    items : List<Text>\n\n    proc put(mut bag : Bag, item : Text)\n        bag'items |> add(item)\n    end\nend\n\nmut bag1 <- Bag{items: {}}\nproc fill\n    bag1 |> put(\"a\")\n    bag1 |> put(\"b\")\nend\nfill()\nkept = bag1\nbag1 |> put(\"c\")\nshow_msg(\"{bag1'items} {kept'items}\")\n";
    assert_eq!(shows(top_level), ["{\"a\", \"b\", \"c\"} {\"a\", \"b\"}"]);
    let immutable = "record Spot\n    x : Int\n\n    proc nudge(mut spot : Spot)\n        spot'x <- 2\n    end\nend\nhere = Spot{x: 1}\nhere |> nudge\nshow_msg(\"{here'x}\")\n";
    assert!(refusal(immutable).contains("`mut here <- Spot{x: 1}`"), "{}", refusal(immutable));
    let unchanged = "record Spot\n    x : Int\n\n    proc nudge(mut spot : Spot)\n        show_msg(\"{spot'x}\")\n    end\nend\nmut here <- Spot{x: 1}\nhere |> nudge\n";
    assert!(refusal(unchanged).contains("proc nudge(spot : Spot)"), "{}", refusal(unchanged));
    let reaching = "record Bag\n    items : List<Text>\n\n    proc put(mut bag : Bag, item : Text)\n        bag'items |> add(item)\n        peek()\n    end\nend\n\nmut bag1 <- Bag{items: {}}\nproc peek\n    show_msg(\"{bag1'items}\")\nend\nbag1 |> put(\"a\")\n";
    assert!(refusal(reaching).contains("`put` reaches `bag1` itself"), "{}", refusal(reaching));
    // trace: D225. Any procedure's parameter can be `mut`.
    let elsewhere = "proc bump(mut n : Int)\n    n <- n + 1\nend\nmut x <- 1\nbump(x)\nshow_msg(\"{x}\")\n";
    assert_eq!(shows(elsewhere), ["2"]);
}

// trace: D166, D167. Requirements: none lets any type in, to be kept, passed, compared and shown; `Number` adds maths
// and ordering, checked at each call; ones listing methods, and meeting them, wait on how they're written.
#[test]
fn d166_d167_requirements_on_type_parameters() {
    let script = "proc spread<?Item: Number>(a : ?Item, b : ?Item) -> ?Item\n    return max(a, b) - min(a, b) + abs(a - a)\nend\nproc same<?Item: any.type>(a : ?Item, b : ?Item) -> Bool\n    show_msg(\"{a}\")\n    return a eq b\nend\nx = spread(3, 9)\ny = spread(2.5, 4.5)\nbig = 10\nz = spread(big, big)\nw = same({1}, {1})\nshow_msg(\"{x} {y} {z} {w}\")\n";
    assert_eq!(shows(script), ["{1}", "6 2.0 0 true"]);
    let text = "proc spread<?Item: Number>(a : ?Item, b : ?Item) -> ?Item\n    return max(a, b)\nend\nx = spread(\"a\", \"b\")\nshow_msg(x)\n";
    assert!(
        refusal(text).contains("must be a `Number`, but this call fills it in with text in quotes"),
        "{}",
        refusal(text)
    );
    let unit = "proc spread<?Item: Number>(a : ?Item, b : ?Item) -> ?Item\n    return max(a, b)\nend\nx = spread(2 secs, 3 secs)\nshow_msg(\"{x}\")\n";
    assert!(refusal(unit).contains("must be a `Number`"), "{}", refusal(unit));
    let unknown = "proc best<?Item: Scored>(a : ?Item) -> ?Item\n    return a\nend\nx = best(1)\nshow_msg(\"{x}\")\n";
    assert!(refusal(unknown).contains("there's no requirement named `Scored`"), "{}", refusal(unknown));
}

// trace: D168. A requirement lists methods' first lines, `?Self` the type meeting it; a type meets it by saying so
// and having each, the same; a generic calls them on its type parameter's values.
#[test]
fn d168_requirements_list_methods_a_type_meeting_them_has() {
    let head = "requirement Scored\n    proc score(item : ?Self) -> Int\nend\n\n";
    let best = "proc best<?Thing: Scored>(things : List<?Thing>) -> Int\n    mut top <- 0\n    for_each thing in things\n        top <- max(_, thing |> score)\n    end\n    return top\nend\n";
    let player = "record Player\n    meets {Scored}\n    kills : Int\n\n    proc score(p : Player) -> Int\n        return p'kills * 10\n    end\nend\n\n";
    let script =
        format!("{head}{player}{best}a = best({{Player{{kills: 3}}, Player{{kills: 5}}}})\nshow_msg(\"{{a}}\")\n");
    assert_eq!(shows(&script), ["50"]);
    let missing = format!("{head}record Player\n    meets {{Scored}}\n    kills : Int\nend\n");
    assert!(refusal(&missing).contains("`Player` meets `Scored`, but has no method `score`"), "{}", refusal(&missing));
    let differs = format!(
        "{head}record Player\n    meets {{Scored}}\n    kills : Int\n\n    proc score(p : Player) -> BinRat\n        return 1.0\n    end\nend\n"
    );
    assert!(refusal(&differs).contains("it gives a number written with a point"), "{}", refusal(&differs));
    let unmet = format!(
        "{head}{best}record Rock\n    weight : Int\n\n    proc score(r : Rock) -> Int\n        return r'weight\n    end\nend\na = best({{Rock{{weight: 3}}}})\nshow_msg(\"{{a}}\")\n"
    );
    assert!(
        refusal(&unmet).contains("must meet `Scored`, but this call fills it in with a `Rock`"),
        "{}",
        refusal(&unmet)
    );
}

// trace: D172. `for` counts, with `range`'s words and no brackets; `for_each` goes through items.
#[test]
fn d172_for_counts_and_for_each_goes_through_items() {
    let counting = "mut total <- 0\nfor round from 1 to 3\n    total <- _ + round\nend\nfor n from 10 to 0 step_by -5\n    show_msg(\"{n}\")\nend\nfor unused i from 0 before 0\n    show_msg(\"never\")\nend\nshow_msg(\"{total}\")\n";
    assert_eq!(shows(counting), ["10", "5", "0", "6"]);
    // A bare `to` on a `for` line ends the first number; measuring there is bracketed.
    let names = "size = 2\nfor i from size to size + 1\n    show_msg(\"{i}\")\nend\n";
    assert_eq!(shows(names), ["2", "3"]);
    let through = "mut total <- 0\nfor_each i in range(from: 1, to: 3, step_by: 2)\n    total <- _ + i\nend\nshow_msg(\"{total}\")\n";
    let refused = refusal(through);
    assert!(refused.contains("`for` counts from one number to another"), "{refused}");
    assert!(refused.contains("for i from 1 to 3 step_by 2"), "{refused}");
    assert!(!refused.contains("never"), "only the loop's first line is refused: {refused}");
    let python = "names <- {\"a\"}\nfor n in names\n    show_msg(n)\nend\n";
    assert!(refusal(python).contains("for_each n in names"), "{}", refusal(python));
    let zero = "for i from 1 to 3 step_by 0\n    show_msg(\"{i}\")\nend\n";
    assert!(refusal(zero).contains("this `for` counts by 0"), "{}", refusal(zero));
    let away = "for i from 5 to 3\n    show_msg(\"{i}\")\nend\n";
    assert!(refusal(away).contains("counts by 1 from 5, away from its end, 3"), "{}", refusal(away));
    let unseen = "n = 0\nfor i from 1 to n\n    show_msg(\"{i}\")\nend\n";
    assert!(refusal(unseen).contains("check failed"), "{}", refusal(unseen));
    let unused = "for i from 1 to 2\n    show_msg(\"x\")\nend\n";
    assert!(refusal(unused).contains("as `for unused i`"), "{}", refusal(unused));
    assert_eq!(shows("for unused i from 1 to 2\n    show_msg(\"x\")\nend\n"), ["x", "x"]);
    let changed = "for i from 1 to 2\n    i <- 5\nend\n";
    assert!(refusal(changed).contains("`i` can't be given a new value"), "{}", refusal(changed));
}

/// A list made by a generic call that nothing has said the item type of yet, changed at a place before a later line
/// says it (D5, D62, D161).
const LATER_LINE: &str = "proc empty<?T: any.type> -> List<?T>\n    items = {}\n    return items\nend\n\nrecord Spot\n    hits : Int\nend\n\nmut grid <- empty()\ngrid |> add({{1, 2}, {3, 4}})\nmut plane <- grid[pos: 1]\nplane[pos: 2][pos: 1] <- 9\nshow_msg(\"{plane}\")\nmut spots <- empty()\nspots |> add({Spot{hits: 0}})\nmut row <- spots[pos: 1]\nrow[pos: 1]'hits <- 5\nshow_msg(\"{row}\")\n\nproc marked(n : Int) -> List<Int>\n    mut lists <- empty()\n    lists |> add({0, 0, 0})\n    mut marks <- lists[pos: 1]\n    marks[offset: n] <- 1\n    return marks\nend\n";

// trace: D5, D62
#[test]
fn d5_a_change_at_a_place_works_out_its_type_from_a_later_line() {
    assert_eq!(shows(LATER_LINE), ["{{1, 2}, {9, 4}}", "{Spot{hits: 5}}"]);
    // Through the host, from the text and from a compiled file.
    let doors = {
        let mut doors = Doors::new();
        let added = doors.add("show_msg", |_: String| {});
        assert!(added.is_ok());
        doors
    };
    let Ok(mut script) = Script::load("later.lohk", LATER_LINE, &doors, LIMITS) else { panic!("didn't load") };
    let called = script.call::<Vec<i64>>("marked", (1,));
    assert!(matches!(called, Ok(lohk::Called::Finished(ref marks)) if marks == &[0, 1, 0]), "{called:?}");
    let Ok(bytes) = lohk::build(&[("later.lohk", LATER_LINE)], &doors) else { panic!("didn't build") };
    let Ok(mut compiled) = Script::load_compiled(&bytes, "later.lohk", &doors, LIMITS) else { panic!("didn't load") };
    let called = compiled.call::<Vec<i64>>("marked", (2,));
    assert!(matches!(called, Ok(lohk::Called::Finished(ref marks)) if marks == &[0, 0, 1]), "{called:?}");
    // What the later line says is held to the same rules as a type known on the change's own line.
    let empty = "proc empty<?T: any.type> -> List<?T>\n    items = {}\n    return items\nend\n\n";
    let text = format!(
        "{empty}mut words <- empty()\nmut word <- words[pos: 1]\nword[pos: 1] <- \"x\"\nwords |> add(\"ab\")\nshow_msg(word)\n"
    );
    assert!(refusal(&text).contains("`word` is text in quotes"), "{}", refusal(&text));
    let deeper = format!(
        "{empty}mut words <- empty()\nwords |> add(\"ab\")\nmut word <- words[pos: 1]\nword[pos: 1][pos: 1] <- 2\nshow_msg(\"{{word}}\")\n"
    );
    assert!(refusal(&deeper).contains("this is text in quotes"), "{}", refusal(&deeper));
    let unsettled =
        format!("{empty}grid = empty()\nmut cell <- grid[pos: 1]\ncell[pos: 1] <- 3\nshow_msg(\"{{cell}}\")\n");
    assert!(refusal(&unsettled).contains("this value's type can't be worked out"), "{}", refusal(&unsettled));
}

// trace: D179
#[test]
fn d179_a_bare_path_is_refused_with_underscore_as_the_fix() {
    let script = format!("{LOADERS}{GROUP}a = load_level(\"x\") ?? ::start_over\nshow_msg(\"{{a}}\")\n");
    let refused = refusal(&script);
    assert!(refused.contains("something always stands on its left"), "{refused}");
    assert!(refused.contains("a = load_level(\"x\") ?? _::start_over"), "{refused}");
    let member = GROUP.replace("    _::give_up", "    ::give_up");
    let refused = refusal(&format!("{LOADERS}{member}a = 1\nshow_msg(\"{{a}}\")\n"));
    assert!(refused.contains("    _::give_up"), "{refused}");
    let unit = "group.unit money\n    ::cents base\nend\nx = 1 cents\nshow_msg(\"{x}\")\n";
    assert!(refusal(unit).contains("    _::cents base"), "{}", refusal(unit));
}

// trace: D180
#[test]
fn d180_a_statement_holding_a_slide_ends_with_a_semicolon() {
    let doubled = "proc doubled(n : Int) -> Int\n    return n * 2\nend\n\n";
    assert_eq!(
        shows(&format!("{doubled}x = 3\n    |> doubled\n    |> doubled\n    |> doubled;\nshow_msg(\"{{x}}\")\n")),
        ["24"]
    );
    // trace: D233. Two or more `|>` end with `;`; one needs none.
    let missing = refusal(&format!("{doubled}x = 3 |> doubled |> doubled |> doubled\nshow_msg(\"{{x}}\")\n"));
    assert!(missing.contains("`x = 3 |> doubled |> doubled |> doubled;`"), "{missing}");
    let split = refusal(&format!(
        "{doubled}x = 3\n    |> doubled\n    |> doubled\n    |> doubled\ny = 1\nshow_msg(\"{{x}} {{y}}\")\n"
    ));
    assert!(split.contains("`    |> doubled;`"), "{split}");
    let plain = refusal("x = 3;\nshow_msg(\"{x}\")\n");
    assert!(plain.contains("`x = 3`") && plain.contains("a `;` marks where one with two or more `|>` ends"), "{plain}");
    let single = "record Bag\n    n : Int\n\n    proc count(bag : Bag) -> Int\n        return bag'n\n    end\nend\n\nbag = Bag{n: 2}\nc = bag |> count;\nshow_msg(\"{c}\")\n";
    assert!(refusal(single).contains("`c = bag |> count`"), "{}", refusal(single));
    let two = refusal(&format!("{doubled}x = 3 |> doubled |> doubled |> doubled; y = 2\nshow_msg(\"{{x}}\")\n"));
    assert!(two.contains("two statements never share a line"), "{two}");
}

// trace: D182
#[test]
fn d182_a_handler_that_can_jump_is_marked_with_a_caret() {
    let with = |line: &str| format!("{LOADERS}{GROUP}{line}\nshow_msg(\"{{a}}\")\n");
    let star = refusal(&with(
        "proc give\n    a = load_level(\"x\") ?? level_failed::*give_up\n    show_msg(\"{a}\")\nend\n\na = 1",
    ));
    assert!(star.contains("?? level_failed::^give_up`"), "{star}");
    // A message names the handler as the script wrote it, with its group or with `_` (D179).
    let named = refusal(&with("a = load_level(\"x\") ?? level_failed::give_up"));
    assert!(
        named.contains(
            "`level_failed::give_up` can `return`, `break` or `fail`, so it's marked `level_failed::^give_up`"
        ),
        "{named}"
    );
    let power = refusal("x = 2 ^ 3\nshow_msg(\"{x}\")\n");
    assert!(power.contains("a power is written `**`"), "{power}");
}

// trace: D181
#[test]
fn d181_a_split_slide_holds_comment_lines_but_not_blank_ones() {
    let doubled = "proc doubled(n : Int) -> Int\n    return n * 2\nend\n\n";
    let commented = format!(
        "{doubled}x = 3\n    |> doubled\n    // twice more\n    // and once again\n    |> doubled\n    |> doubled;\nshow_msg(\"{{x}}\")\n"
    );
    assert_eq!(shows(&commented), ["24"]);
    let blank =
        refusal(&format!("{doubled}x = 3\n    |> doubled\n\n    |> doubled\n    |> doubled;\nshow_msg(\"{{x}}\")\n"));
    assert!(blank.contains("this blank line is inside a split slide"), "{blank}");
}

/// What a script shows, or the text of why it stopped, loaded the usual way or plainly, with none of the compiler's
/// shortcuts, under a step limit.
fn both_ways(source: &str, steps: u64) -> (String, String) {
    let one = |plain: bool| {
        let shown = Arc::new(Mutex::new(Vec::new()));
        let mut doors = Doors::new();
        let into = Arc::clone(&shown);
        let added = doors.add("show_msg", move |text: String| {
            into.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(text);
        });
        assert!(added.is_ok());
        let limits = Limits { steps, memory: 1 << 20 };
        let loaded = if plain {
            Script::load_plainly("sum.lohk", source, &doors, limits)
        } else {
            Script::load("sum.lohk", source, &doors, limits)
        };
        match loaded {
            Ok(_) => shown.lock().unwrap_or_else(std::sync::PoisonError::into_inner).join("\n"),
            Err(Error::Stopped(message)) => message.text(),
            Err(other) => other.to_string(),
        }
    };
    (one(false), one(true))
}

// trace: D17, D14, D140
#[test]
fn d17_a_summing_loop_runs_and_stops_as_its_two_instructions_would() {
    let sum = "values = {0.5, 1.5, 2.0}\nmut total <- 0.0\nfor_each value in values\n    total <- total + value\nend\nshow_msg(\"{total}\")\n";
    let (fast, plain) = both_ways(sum, 1_000);
    assert_eq!(fast, "4.0");
    assert_eq!(fast, plain);
    let overflow = "big = 10.0 ** 308.0\nvalues = {1.0, big, big, 2.0}\nmut total <- 0.0\nfor_each value in values\n    total <- total + value\nend\nshow_msg(\"{total}\")\n";
    let (fast, plain) = both_ways(overflow, 1_000);
    assert!(fast.contains("line 5") && fast.contains("isn't a real number"), "{fast}");
    assert_eq!(fast, plain);
    // Out of steps partway through the list, at the same pass either way.
    let long = "mut values <- {}\nfor i from 1 to 50\n    values |> add(0.5)\nend\nmut total <- 0.0\nfor_each value in values\n    total <- total + value\nend\nshow_msg(\"{total}\")\n";
    for steps in [60, 75, 99, 100, 101, 102] {
        let (fast, plain) = both_ways(long, steps);
        assert_eq!(fast, plain, "with {steps} steps");
    }
}

// trace: D14, D15. A list written as an empty `[]` that later holds lists frees them with itself, and frees an item
// it replaces: built and dropped 100 times, or replaced 20,000 times, it stays far inside a 1 MB cap.
#[test]
fn d14_an_empty_list_frees_the_lists_it_comes_to_hold() {
    let built = "proc grid -> List<List<Int>>\n    mut cells <- {}\n    for unused cell from 1 to 1000\n        cells |> add({})\n    end\n    for i from 1 to 1000\n        cells[pos: i] |> add(i)\n    end\n    return cells\nend\nmut total <- 0\nfor unused round from 1 to 100\n    cells = grid()\n    total <- total + cells'len\nend\nshow_msg(\"{total}\")\n";
    let (fast, plain) = both_ways(built, 10_000_000);
    assert_eq!(fast, "100000");
    assert_eq!(fast, plain);
    let replaced = "mut cells <- {}\ncells |> add({0})\nfor i from 1 to 20000\n    cells[pos: 1] <- {i, i}\nend\nshow_msg(\"{cells'len}\")\n";
    let (fast, plain) = both_ways(replaced, 10_000_000);
    assert_eq!(fast, "1");
    assert_eq!(fast, plain);
}

// trace: D95, D14. `eq` and `not_eq` against a case with nothing inside, on either side, give what the general
// comparison gives, and a script runs out of steps at the same place either way.
#[test]
fn d95_comparing_with_a_case_that_carries_nothing_counts_as_the_general_comparison() {
    let cases = "one_of State\n    healthy\n    sick{days : Int}\n    dead\nend\nmut states <- {}\nfor i from 1 to 30\n    if i rem.floor 3 eq 0\n        states |> add(State.healthy)\n    elif i rem.floor 3 eq 1\n        states |> add(State.sick{days: i})\n    else\n        states |> add(State.dead)\n    end\nend\nmut well <- 0\nmut alive <- 0\nmut sick <- 0\nfor_each state in states\n    if state eq State.healthy\n        well <- well + 1\n    end\n    if State.dead not_eq state\n        alive <- alive + 1\n    end\n    if state eq State.sick{days: 4}\n        sick <- sick + 1\n    end\nend\nshow_msg(\"{well} {alive} {sick}\")\n";
    let (fast, plain) = both_ways(cases, 1_000_000);
    assert_eq!(fast, "10 20 1");
    assert_eq!(fast, plain);
    let mut stopped = 0;
    for steps in (100..800).step_by(7) {
        let (fast, plain) = both_ways(cases, steps);
        assert_eq!(fast, plain, "with {steps} steps");
        stopped += usize::from(fast != "10 20 1");
    }
    // Some of those limits stop it partway, and some let it finish.
    assert!(stopped > 0 && stopped < 100, "{stopped} stopped");
}

// trace: D235, D237, D239. `=` makes a name for good, `<-` makes and changes a `mut` one, and each used for the other is
// refused with the line put right wherever there's one way to put it right.
#[test]
fn d237_equals_makes_and_an_arrow_changes() {
    let made = "mut tries <- 0\ntries <- _ + 1\nbest = {3, 12, 7}\nshow_msg(\"{tries} {best'len}\")\n";
    assert_eq!(shows(made), ["1 3"]);
    // trace: D235. Nothing to change: said, with no fix.
    let none = refusal("score = 1\nscroe <- score + 5\nshow_msg(\"{score}\")\n");
    assert!(none.contains("there's no variable `scroe` to change") && !none.contains("fix:"), "{none}");
    assert!(none.contains("A new one is made with `=`, as `scroe = score + 5`."), "{none}");
    // A `mut` name made with `=`: with `<-` when it's changed, and without `mut` when it isn't.
    let changed = refusal("mut hp = 10\nhp <- _ - 1\nshow_msg(\"{hp}\")\n");
    assert!(changed.contains("`mut hp <- 10`"), "{changed}");
    let never = refusal("mut hp = 10\nshow_msg(\"{hp}\")\n");
    assert!(never.contains("`hp = 10`") && !never.contains("never changed"), "{never}");
    let plain = refusal("mut hp <- 10\nhp = 9\nshow_msg(\"{hp}\")\n");
    assert!(plain.contains("`hp <- 9`"), "{plain}");
    let part = refusal("mut xs <- {1}\nxs[pos: 1] = 9\nshow_msg(\"{xs}\")\n");
    assert!(part.contains("`xs[pos: 1] <- 9`"), "{part}");
    let unused = refusal("unused kept <- 5\n");
    assert!(unused.contains("`unused kept = 5`"), "{unused}");
    let again = refusal("hp = 1\nhp = 2\nshow_msg(\"{hp}\")\n");
    assert!(again.contains("`hp` already exists"), "{again}");
    let fixed = refusal("hp = 1\nhp <- 2\nshow_msg(\"{hp}\")\n");
    assert!(fixed.contains("`mut hp <- 1`"), "{fixed}");
}

// trace: D236. A name never used and a `mut` never changed wait until nothing else is refused.
#[test]
fn d236_never_used_and_never_changed_wait() {
    let both = refusal("mut score <- 1\nscroe <- score + 5\nspare = 2\n");
    assert!(both.contains("no variable `scroe`"), "{both}");
    assert!(!both.contains("never changed") && !both.contains("never used"), "{both}");
    let alone = refusal("mut score <- 1\nspare = score\n");
    assert!(alone.contains("`score = 1`") && alone.contains("`spare` is never used"), "{alone}");
}

// trace: D240, D241. `exactly` marks a number that must be exact, only in front of one written out.
#[test]
fn d240_exactly_goes_in_front_of_a_number() {
    assert_eq!(shows("a = exactly 5\nb = -exactly 0.10\nshow_msg(\"{a} {b}\")\n"), ["5 -0.10"]);
    let bare = refusal("gold = 4.99\nshow_msg(\"{gold}\")\n");
    assert!(bare.contains("`4.99` can't be stored exactly; it becomes 4.990000000000000213…"), "{bare}");
    assert!(bare.contains("Write `~4.99` if close is enough, or `exactly 4.99`"), "{bare}");
    let name = refusal("x = 5\ny = exactly x\nshow_msg(\"{y}\")\n");
    assert!(name.contains("only in front of a number written out"), "{name}");
    assert!(refusal("y = exactly -5\nshow_msg(\"{y}\")\n").contains("`y = -exactly 5`"));
    assert!(refusal("y = exactly ~0.1\nshow_msg(\"{y}\")\n").contains("never both"));
}

// trace: D244, D119, D227. An exact number takes a unit as any other does, and one written beside it is exact too.
#[test]
fn d244_units_on_exact_numbers() {
    let money = "group.unit money\n    _::cents base\n    _::dollars = 100 cents\nend\nprice = exactly 4.99 dollars\n";
    let sums = "a = price * 3\nb = price + 0.01 dollars\nc = price + 50 cents\nd = price / exactly 2.5 dollars\ne = price > 4 dollars\nf = price to cents\ng = price div.floor 3\nh = max(price, 5 dollars)\nshow_msg(\"{a} {b} {c} {d} {e} {f} {g} {h}\")\n";
    assert_eq!(
        shows(&format!("{money}{sums}")),
        ["14.97 dollars 5.00 dollars 549.00 cents 1.996 true 499.00 1 dollars 5 dollars"]
    );
    let generic = "proc left_in<?U: time>(left : Decimal[unit: ?U]) -> Decimal\n    return left to secs\nend\nx = left_in(exactly 1500 ms)\nshow_msg(\"{x}\")\n";
    assert_eq!(shows(generic), ["1.5"]);
    let mixed = refusal(&format!("{money}x = price + 1.0 px\nshow_msg(\"{{x}}\")\n"));
    assert!(mixed.contains("units of different groups"), "{mixed}");
}

// trace: D246. Units cancel, and a unit with no fixed size is refused at the call that fills it in.
#[test]
fn d246_units_cancel_and_bare_frames_are_refused() {
    let rates = "fps = 60.0 frames per secs\na = 90.0 frames / fps\nb = 2.0 px per frames * fps\nc = 120.0 px per secs / fps\nd = fps / fps\ne = 90 frames / 60 frames per secs\nshow_msg(\"{a} {b} {c} {d} {e}\")\n";
    let shown = refusal(rates);
    // `90 / 60` leaves a remainder, as any two whole numbers' `/` would.
    assert!(shown.contains("leaves a remainder"), "{shown}");
    let rates = rates.replace("90 frames / 60", "120 frames / 60");
    assert_eq!(shows(&rates), ["1.5 secs 120.0 px per secs 2.0 px per frames 1.0 2 secs"]);
    let show_wait = "proc show_wait<?U: time>(left : BinRat[unit: ?U])\n    show_msg(\"{left to secs} seconds left\")\nend\nproc outer<?U: time>(left : BinRat[unit: ?U])\n    show_wait(left)\nend\n";
    assert_eq!(shows(&format!("{show_wait}outer(1500.0 ms)\n")), ["1.5 seconds left"]);
    let bare = refusal(&format!("{show_wait}outer(90.0 frames)\n"));
    assert!(bare.contains("a frame has no fixed length, so `show_wait` can't turn it into seconds"), "{bare}");
    assert!(bare.contains("7 | outer(90.0 frames)"), "refused at the call: {bare}");
    assert!(refusal("x = 3.0 tiles to px\nshow_msg(\"{x}\")\n").contains("have no fixed size"));
}

/// The line a refusal's `fix:` gives, or the whole refusal when it gives none.
fn fix_of(script: &str) -> String {
    let refused = refusal(script);
    let fix = refused.lines().find_map(|line| line.trim().strip_prefix("fix:")).map(str::trim);
    fix.map_or(refused.clone(), |fix| fix.trim_matches('`').trim().to_owned())
}

// trace: D262, D265, D266. A type goes by its name, after a spaced ` : ` or `->`, with a number's unit before its limits.
#[test]
fn d262_a_type_is_written_by_its_name() {
    let fix = |line: &str| fix_of(&format!("{line}\nend\n"));
    assert_eq!(fix("proc a(hp: Int)"), "proc a(hp : Int)");
    assert_eq!(fix("proc a(hp Int, who Enemy)"), "proc a(hp : Int, who Enemy)");
    assert_eq!(fix("proc a(hp : Int) Int"), "proc a(hp : Int) -> Int");
    assert_eq!(fix("proc a Maybe<Int>"), "proc a -> Maybe<Int>");
    assert_eq!(
        fix("proc a(hp `0`, who Enemy) `{0.0 px per secs}`[len: 3]"),
        "proc a(hp : Int, who : Enemy) -> Array<BinRat[unit: px per secs]>[len: 3]"
    );
    assert_eq!(fix("proc a(speed : Float)"), "proc a(speed : BinRat)");
    assert_eq!(fix("proc a(n : HugeInt)"), "proc a(n : Int)");
    assert_eq!(
        fix("proc a(left : BinRat[min: 0.0, max: 9.0, unit: secs])"),
        "proc a(left : BinRat[unit: secs, min: 0.0, max: 9.0])"
    );
    assert_eq!(fix_of("record A\n    b List<Text>\nend\n"), "b : List<Text>");
    assert!(refusal("proc a(unused stock : Dict<Text, Int>)\nend\n").contains("labels each one"));
    assert!(refusal("proc a(unused stock : List<of: Text>)\nend\n").contains("as `List<Text>`"));
    assert!(refusal("proc a(n `0)\nend\n").contains("not in backticks"));
    assert_eq!(fix_of("hp : Int[min: 0] = 30\n"), "hp[min: 0] = 30");
    assert_eq!(fix_of("record A\n    hp : Int\nend\nunused a = A{hp : 3}\n"), "unused a = A{hp: 3}");
}

// trace: D263. `'` reads a part of a value, and `.` makes something more exact; one written for the other is refused.
#[test]
fn d263_an_apostrophe_reads_a_part_and_a_dot_narrows() {
    let made = "record Spot\n    x : Int\nend\nrecord Enemy\n    name : Text\n    spot : Spot\nend\nmut goblin <- Enemy{name: \"Gob\", spot: Spot{x: 1}}\nmut foes <- {goblin}\n";
    assert_eq!(shows(&format!("{made}goblin'spot'x <- _ + 1\nfoes[pos: 1]'spot'x <- 5\nshow_msg(\"{{goblin'name}} {{goblin'spot'x}} {{goblin'name'len.bytes}} {{foes}}\")\n")).len(), 1);
    let fix = |line: &str| fix_of(&format!("{made}goblin'spot'x <- 4\nfoes |> add(goblin)\n{line}\n"));
    assert_eq!(fix("unused x = goblin.spot.x + 1"), "unused x = goblin'spot'x + 1");
    assert_eq!(fix("goblin.spot'x <- 4"), "goblin'spot'x <- 4");
    assert_eq!(fix("foes[pos: 1].spot.x <- 4"), "foes[pos: 1]'spot'x <- 4");
    assert_eq!(fix("show_msg(\"{goblin.name} {foes'len}\")"), "show_msg(\"{goblin'name} {foes'len}\")");
    assert_eq!(fix("unused n = goblin'name'len'bytes"), "unused n = goblin'name'len.bytes");
    assert_eq!(fix("unused m = Maybe'some{value: 1}"), "unused m = Maybe.some{value: 1}");
    assert!(refusal("unused a = 'hi'\n").contains("text goes in double quotes"));
}

// trace: D255. `_` splits a number into groups of three digits, and is only spelling.
#[test]
fn d255_a_number_is_split_in_threes() {
    assert_eq!(
        shows(
            "a = 1_000_000\nb = exactly 1_250_000.50\nc = -9_000_000_000_000_000_000_000\nd = 12_345.5\nshow_msg(\"{a} {b} {c} {d}\")\n"
        ),
        ["1000000 1250000.50 -9000000000000000000000 12345.5"]
    );
    assert_eq!(fix_of("unused a = 10_00_000\n"), "unused a = 1_000_000");
    assert_eq!(fix_of("unused a = ~1000_000.1 + 1_0_0.5\n"), "unused a = ~1_000_000.1 + 1_0_0.5");
    assert_eq!(fix_of("unused a = 1_000_\n"), "unused a = 1_000");
    assert!(refusal("unused a = 0.000_001\n").contains("behind a number's point"));
    assert_eq!(shows("mut hp[max: 1_000] <- 5\nhp <- (\"1_000\" as Int ?? 7)\nshow_msg(\"{hp}\")\n"), ["7"]);
}

// trace: D268 to D271. A comment after code in a bracket, how lines in brackets are indented, and commas.
#[test]
fn d268_to_d271_lists_over_several_lines() {
    let split = "both = {\n    {\n        1, // one\n        2\n        // the last\n    },\n    {3}\n}\nshow_msg(\"{both}\")\n";
    assert_eq!(shows(split), ["{{1, 2}, {3}}"]);
    assert_eq!(
        shows("proc a(n : List<Int>) -> Int\n    return n'len\nend\nx = a({\n    1,\n    2\n})\nshow_msg(\"{x}\")\n"),
        ["2"]
    );
    let lined = refusal("both = {\n    1,\n    2\n    }\nshow_msg(\"{both}\")\n");
    assert!(lined.contains("fix:     `}`") && lined.contains("lines up"), "{lined}");
    let deeper = refusal("both = {\n    {\n    1\n    }\n}\nshow_msg(\"{both}\")\n");
    assert!(deeper.contains("fix:     `        1`") && deeper.contains("one level, 4 spaces, deeper"), "{deeper}");
    assert_eq!(fix_of("both = {1, 2,}\n"), "both = {1, 2}");
    assert_eq!(fix_of("both = {\n    1,\n    2, // two\n}\n"), "2 // two");
    assert_eq!(fix_of("both = {\n    1 // one\n    2\n}\n"), "1, // one");
    assert_eq!(fix_of("both = {\"a\" \"b\"}\n"), "both = {\"a\", \"b\"}");
    assert_eq!(fix_of("proc a(b : Int c : Int)\nend\n"), "proc a(b : Int, c : Int)");
}

// trace: D257, D258. `as` leaves a unit alone, and text can be read as any kind of number.
#[test]
fn d257_d258_as_changes_the_type_of_number_and_nothing_else() {
    assert_eq!(
        shows(
            "a = 90.0 px per secs as.floor Int\nb = exactly 2.50 secs as BinRat ?? 0.0 secs\nc = 2 secs as Text\nd = ~0.1 secs as.shown Decimal\nshow_msg(\"{a} {b} {c} {d}\")\n"
        ),
        ["90 px per secs 2.5 secs 2 secs 0.1 secs"]
    );
    let unit = refusal("a = 5 as BinRat[unit: secs]\nshow_msg(\"{a}\")\n");
    assert!(unit.contains("leaves a value's unit alone") && unit.contains("`count * 1 secs`"), "{unit}");
    let limit = refusal("a = \"5\" as Int[min: 0] ?? 0\nshow_msg(\"{a}\")\n");
    assert!(limit.contains("no limit goes after it") && limit.contains("`hp[min: 0] = answer as Int ?? 0`"), "{limit}");
    assert!(refusal("a = 2.5 secs as Int\nshow_msg(\"{a}\")\n").contains("nothing says how it becomes a whole one"));
    let read = "for_each t in {\"5\", \"-0.75\", \" 0.1 \", \"fast\", \"1_000\", \"\", \"12345678901234567890.5\"}\n    n = t as BinRat ?? 9.0\n    show_msg(\"{n}\")\nend\n";
    assert_eq!(shows(read), ["5.0", "-0.75", "~0.1", "9.0", "9.0", "9.0", "~12345678901234567000.0"]);
    let huge = format!(
        "n = \"1{}\" as BinRat otherwise\n    case not_a_number\n        instead 1.0\nend\nshow_msg(\"{{n}}\")\n",
        "0".repeat(400)
    );
    assert_eq!(shows(&huge), ["1.0"]);
}

// trace: D259. `handles` lists a conversion as `as` with its type.
#[test]
fn d259_a_handler_group_lists_a_conversion() {
    let group = |handles: &str, line: &str| {
        format!(
            "group.handler bad\n    handles {{{handles}}}\n    _::zero\n        case not_a_number\n            instead 0.0\n    end\nend\n{line}\nshow_msg(\"{{n}}\")\n"
        )
    };
    assert_eq!(shows(&group("as BinRat", "n = \"x\" as BinRat ?? _::zero")), ["0.0"]);
    let other = refusal(&group("as Decimal", "n = \"x\" as BinRat ?? _::zero"));
    assert!(other.contains("no handler group handles `as BinRat`"), "{other}");
    let never = refusal(&group("as BinRat, as Text", "n = \"x\" as BinRat ?? _::zero"));
    assert!(never.contains("`as Text` can't fail, so `bad` has nothing to handle for it"), "{never}");
    let rounded = refusal(&group("as BinRat, as.floor Int", "n = \"x\" as BinRat ?? _::zero"));
    assert!(rounded.contains("`as.floor Int` can't fail"), "{rounded}");
}

// trace: D272. `clamp` stops only when `low:` is above `high:`, and one written so is refused.
#[test]
fn d272_a_clamp_needs_its_ends_in_order() {
    let what = "`clamp` can't fit anything between `low: 0` and `high: -5`";
    let late = refusal(
        "mut most <- 5\nmost <- _ - 10\nshow_msg(\"{clamp(50, low: 0, high: most)}\")\n"
            .replace(
                "show_msg(\"{clamp(50, low: 0, high: most)}\")",
                "x = clamp(50, low: 0, high: most)\nshow_msg(\"{x}\")",
            )
            .as_str(),
    );
    assert!(
        late.contains(what) && late.contains("`low:` has to be at most `high:`") && late.contains("check failed"),
        "{late}"
    );
    let written = refusal("x = clamp(50, low: 0, high: -5)\nshow_msg(\"{x}\")\n");
    assert!(written.contains(what) && written.starts_with("refused"), "{written}");
    let exact = refusal(
        "mut most <- exactly 0.5\nmost <- _ - 1\nx = clamp(exactly 5, low: 0, high: most)\nshow_msg(\"{x}\")\n",
    );
    assert!(exact.contains("between `low: 0` and `high: -0.5`"), "{exact}");
    assert!(refusal("x = clamp(1.0 secs, low: 2.0 secs, high: 1.5 secs)\nshow_msg(\"{x}\")\n").starts_with("refused"));
    let point = refusal("mut most <- 0.5\nmost <- _ - 1.0\nx = clamp(5.0, low: 0.0, high: most)\nshow_msg(\"{x}\")\n");
    assert!(point.contains("between `low: 0.0` and `high: -0.5`"), "{point}");
    let big =
        refusal("mut most <- 10 ** 30\nmost <- _ - 1\nx = clamp(5, low: 10 ** 30, high: most)\nshow_msg(\"{x}\")\n");
    assert!(big.contains("`high: 999999999999999999999999999999`"), "{big}");
}

// trace: D282. A record's `defaults` line gives the fields that can be left out, each record made having its own.
#[test]
fn d282_a_record_can_leave_out_what_has_a_default() {
    let bag = "best = 7\nrecord Bag<?Item: any.type>\n    defaults {items: {}, size: best}\n    items : List<?Item>\n    size : Int[min: 0]\n    name : Text\nend\n";
    assert_eq!(
        shows(&format!(
            "{bag}mut a <- Bag{{name: \"a\"}}\na'items |> add(1)\nmut b <- Bag{{name: \"b\", size: 2}}\nb'items |> add(\"x\")\nshow_msg(\"{{a}} {{b}}\")\n"
        )),
        ["Bag{items: {1}, size: 7, name: \"a\"} Bag{items: {\"x\"}, size: 2, name: \"b\"}"]
    );
    let without = refusal(&format!("{bag}unused a = Bag{{size: 1}}\n"));
    assert!(without.contains("`Bag` is built without `name`"), "{without}");
    let record = |defaults: &str| {
        format!(
            "record A\n    defaults {{{defaults}}}\n    n : Int[min: 0]\n    next : Maybe<A>\nend\nunused a = A{{n: 1, next: Maybe.none}}\n"
        )
    };
    assert!(refusal(&record("m: 1")).contains("`m` isn't one of `A`'s fields"));
    assert!(refusal(&record("n: 1, n: 2")).contains("`n` has two defaults"));
    assert!(refusal(&record("n: 1 + 1")).contains("never a calculation or a call"));
    assert!(refusal(&record("n: \"a\"")).contains("`n`"));
    assert!(refusal(&record("n: -1")).contains("below"));
    let endless = refusal(&record("next: Maybe.some{value: A{n: 2}}"));
    assert!(endless.contains("needs itself, so it would never end"), "{endless}");
    let late = refusal("record A\n    n : Int\n    defaults {n: 1}\nend\n");
    assert!(late.contains("starts with its `meets` and `defaults` lines"), "{late}");
}

// trace: D283. `break name` leaves the loop that makes that name, freeing what every loop on the way holds.
#[test]
fn d283_a_break_can_name_its_loop() {
    let nested = "mut seen <- 0\nfor y from 1 to 100\n    row = {\"row {y}\"}\n    for_each text at pos p in row\n        while true\n            seen <- _ + 1\n            kept = \"{text} {p}\"\n            if y eq 3\n                show_msg(kept)\n                break y\n            elif y eq 2\n                break text\n            else\n                break p\n            end\n        end\n        show_msg(\"never\")\n    end\nend\nshow_msg(\"{seen}\")\n";
    assert_eq!(shows(nested), ["row 3 1", "3"]);
    let (fast, plain) = both_ways(nested, 10_000);
    assert_eq!(fast, plain);
    let unknown = refusal("for y from 1 to 2\n    show_msg(\"{y}\")\n    break x\nend\n");
    assert!(unknown.contains("no loop around this `break` makes `x`"), "{unknown}");
    assert!(refusal("y = 1\nwhile y < 2\n    break y\nend\n").contains("makes `y`"));
    assert!(
        refusal("for unused y from 1 to 2\n    while true\n        break y\n    end\nend\n")
            .contains("marked `unused`")
    );
    // Naming the loop uses its name.
    assert_eq!(shows("for y from 1 to 2\n    while true\n        break y\n    end\nend\nshow_msg(\"out\")\n"), ["out"]);
    let handler = "group.handler gone\n    _::out\n        case not_an_int\n            for_each z in {1}\n                break z\n            end\n            instead 4\n    end\n    _::far\n        case not_an_int\n            break y\n    end\nend\nfor y from 1 to 2\n    n = \"x\" as Int ?? gone::out\n    show_msg(\"{n} {y}\")\nend\n";
    assert_eq!(shows(handler), ["4 1", "4 2"]);
    let outside = refusal(&handler.replace("?? gone::out", "?? gone::^far"));
    assert!(outside.contains("no loop around this `break` makes `y`"), "{outside}");
}

// trace: D267, D275. Maths on numbers does the same maths on their units, written one way with `times` and `per`.
#[test]
fn d267_d275_units_follow_the_maths() {
    let work = "group.unit force\n    _::newtons base\nend\ngroup.unit length\n    _::metres base\nend\na = 3.0 newtons times metres\nb = 2.0 metres * 3.0 newtons\nc = a + b\nd = c / 3.0 metres\nshow_msg(\"{a} {b} {c} {d}\")\n";
    assert_eq!(shows(work), ["3.0 newtons times metres 6.0 newtons times metres 9.0 newtons times metres 3.0 newtons"]);
    let powers = "a = (4.0 px) ** 2\nb = (4.0 secs) ** -1\nc = (3 px) ** 3\nd = (exactly 1.5 px) ** 2\ne = (7 px) ** 0\nshow_msg(\"{a} {b} {c} {d} {e}\")\n";
    assert_eq!(shows(powers), ["16.0 px times px 0.25 per secs 27 px times px times px 2.25 px times px 1"]);
    // Two of one group meet in one unit, the finer over the line and the coarser under it, where nothing is lost.
    let meet = "a = 2 secs * 500 ms\nb = 90.0 px per mins / 2.0 secs\nd = 7 secs div.floor 2000 ms\nshow_msg(\"{a} {b} {d}\")\n";
    assert_eq!(shows(meet), ["1000000 ms times ms 2700.0 px per mins per mins 3"]);
    let kept = "c = 6 px per secs / 3 ms\nshow_msg(\"{c}\")\n";
    assert_eq!(shows(kept), ["2 px per ms per secs"]);
    let two_ways = refusal("x = 4.0 px ** 2\nshow_msg(\"{x}\")\n");
    assert!(
        two_ways.contains("4.0 px times px\n") && two_ways.contains("(4.0 px) ** 2") && !two_ways.contains("fix:"),
        "{two_ways}"
    );
    let rate = refusal("x = 9.0 px per secs ** 2\nshow_msg(\"{x}\")\n");
    assert!(rate.contains("9.0 px per secs per secs\n") && rate.contains("(9.0 px per secs) ** 2"), "{rate}");
    assert_eq!(
        fix_of("proc a(x : BinRat[unit: px per secs ** 2])\nend\n"),
        "proc a(x : BinRat[unit: px per secs per secs])"
    );
    assert!(
        refusal("x = 9.0 px per secs times secs\nshow_msg(\"{x}\")\n")
            .contains("`secs` is multiplied and divided by here")
    );
    assert!(
        refusal("mut n <- 2\nn <- _ + 1\nx = (4.0 px) ** n\nshow_msg(\"{x}\")\n")
            .contains("raised to a whole number written out")
    );
    assert!(refusal("x = sqrt(4.0 px)\nshow_msg(\"{x}\")\n").contains("isn't a unit multiplied by itself"));
    assert!(refusal("x = (4.0 px) ** 9\nshow_msg(\"{x}\")\n").contains("more than 8 units"));
    assert!(refusal("x = 2.0 px * 3.0 px\ny = x + 1.0 px\nshow_msg(\"{y}\")\n").contains("1.0 px times px"));
    // A generic's units follow too, and what cancels leaves a plain number.
    let generic = "proc area<?U: any.unit>(a : BinRat[unit: ?U], b : BinRat[unit: ?U]) -> BinRat[unit: ?U times ?U]\n    return a * b\nend\nproc rate<?U: any.unit>(a : BinRat[unit: ?U]) -> BinRat[unit: ?U per secs]\n    return a / 2.0 secs\nend\nroom = area(2.0 px, 3.0 px)\npace = rate(3.0 px)\nbare = rate(3.0 secs) + 1.0\nroot = sqrt(area(2.0 secs, 8.0 secs))\nshow_msg(\"{room} {pace} {bare} {root}\")\n";
    assert_eq!(shows(generic), ["6.0 px times px 1.5 px per secs 2.5 4.0 secs"]);
}

// trace: D267. Values with units multiplied and divided at random, measured at the end in the groups' base units, against the
// same maths on plain numbers in those units.
#[test]
fn d267_maths_on_units_agrees_with_maths_in_base_units() {
    // Each unit with its group, 0 for time, 1 for distance and 2 for mass, and its size in the group's base unit.
    const UNITS: [(&str, usize, f64); 7] = [
        ("ms", 0, 1.0),
        ("secs", 0, 1000.0),
        ("mins", 0, 60_000.0),
        ("px", 1, 1.0),
        ("grams", 2, 1.0),
        ("kilograms", 2, 1000.0),
        ("stones", 2, 6350.0),
    ];
    const BASE: [&str; 3] = ["ms", "px", "grams"];
    let mut state = 0x5eed_u64;
    let mut below = |most: usize| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap_or(0) % most
    };
    let mut script =
        "group.unit weight\n    _::grams base\n    _::kilograms\n    _::stones = 6350 grams\nend\nmut wrong <- 0\n"
            .to_owned();
    for round in 0..300 {
        let (mut left, mut plain, mut powers) = (String::new(), String::new(), [0i32; 3]);
        for part in 0..2 + below(4) {
            let (unit, group, size) = UNITS[below(UNITS.len())];
            let amount = 1 + below(64);
            let dividing = part > 0 && below(2) == 0;
            // One side is now and then a rate of two units, or in brackets of its own.
            let (per, per_group, per_size) = UNITS[below(UNITS.len())];
            let rate = per_group != group && below(3) == 0;
            let (value, worth) = if rate {
                (format!("{amount}.0 {unit} per {per}"), format!("({amount}.0 * {size:?} / {per_size:?})"))
            } else {
                (format!("{amount}.0 {unit}"), format!("({amount}.0 * {size:?})"))
            };
            let sign = if dividing { -1 } else { 1 };
            powers[group] += sign;
            if rate {
                powers[per_group] -= sign;
            }
            let operator = match (part, dividing) {
                (0, _) => "",
                (_, true) => " / ",
                _ => " * ",
            };
            left = format!("{left}{operator}{value}");
            plain = format!("{plain}{operator}{worth}");
        }
        let mut unit = String::new();
        for (group, power) in powers.iter().enumerate() {
            for _ in 0..(*power).max(0) {
                unit = if unit.is_empty() { BASE[group].to_owned() } else { format!("{unit} times {}", BASE[group]) };
            }
        }
        for (group, power) in powers.iter().enumerate() {
            for _ in 0..(-power).max(0) {
                unit = format!("{unit} per {}", BASE[group]).trim_start().to_owned();
            }
        }
        let measured = if unit.is_empty() { left.clone() } else { format!("({left}) to {unit}") };
        let _ = write!(
            script,
            "got{round} = {measured}\nwant{round} = {plain}\nif abs(got{round} / want{round} - 1.0) > ~0.000000001\n    show_msg(\"{left}: {{got{round}}} {{want{round}}}\")\n    wrong <- _ + 1\nend\n"
        );
    }
    script.push_str("show_msg(\"{wrong}\")\n");
    assert_eq!(shows(&script), ["0"]);
}

// trace: D273, D274. A unit whose name is a prefix and an earlier unit needs no number, and a script makes its own prefixes.
#[test]
fn d273_d274_a_prefix_says_how_many() {
    let group = |lines: &str, rest: &str| format!("group.unit weight\n    _::grams base\n{lines}end\n{rest}");
    let all = group(
        "    _::micrograms\n    _::centigrams\n    _::megagrams\n    _::gigagrams\n    _::kibigrams\n    _::mebigrams\n    _::gibigrams\n    _::kilokilograms = 2 grams\n",
        "a = 1 mebigrams + 0 gibigrams\nb = 1 gigagrams to megagrams\nc = 5 centigrams to micrograms\nd = 1 kilokilograms to grams\nshow_msg(\"{a} {b} {c} {d}\")\n",
    );
    assert_eq!(shows(&all), ["1 mebigrams 1000 50000 2"]);
    let unsaid = refusal(&group("    _::pounds\n", ""));
    assert!(unsaid.contains("nothing says how many `pounds` is"), "{unsaid}");
    assert!(refusal(&group("    _::kilotons\n", "")).contains("nothing says how many `kilotons` is"));
    let own = "group.prefix mine\n    _::dozen = 12\n    _::half = exactly 0.5\nend\n";
    assert_eq!(
        shows(&format!(
            "{own}{}",
            group("    _::dozengrams\n    _::halfdozengrams\n", "a = 3 halfdozengrams to grams\nshow_msg(\"{a}\")\n")
        )),
        ["18"]
    );
    assert!(
        refusal("group.prefix mine\n    _::kilo = 1024\nend\n")
            .contains("the prefix `kilo` is made twice, or is one of Lohk's own")
    );
    assert!(refusal("group.prefix mine\n    _::none = 0\nend\n").contains("can't be 0"));
    assert!(
        refusal("group.prefix mine\n    _::dozen = 6 + 6\nend\n").contains("dozen")
            || refusal("group.prefix mine\n    _::dozen = 6 + 6\nend\n").contains("comes after the end")
    );
    assert!(refusal("a = 3 kilopx\nshow_msg(\"{a}\")\n").contains("there's no unit named `kilopx`"));
}

// trace: D284. A name has English letters only, for good, and text can be in any language.
#[test]
fn d284_names_have_english_letters() {
    assert_eq!(shows("hello = \"สวัสดี\"\nshow_msg(hello)\n"), ["สวัสดี"]);
    let refused = refusal("เลือด = 30\n");
    assert!(refused.contains("plain English letters") && !refused.contains("for now"), "{refused}");
}

// trace: D248 to D250, D262. `as` turns a value into another type, with the way after a dot where there's more than one, in
// brackets next to maths.
#[test]
fn d248_as_turns_one_type_into_another() {
    let old =
        |line: &str| fix_of(&format!("lives = 3\nspeed = 2.5\n{line}\nshow_msg(\"{{x}} {{lives}} {{speed}}\")\n"));
    assert_eq!(old("x = be.BinRat(lives)"), "x = lives as BinRat");
    assert_eq!(old("x = speed * be.BinRat(lives)"), "x = speed * (lives as BinRat)");
    assert_eq!(old("x = be.Int.floor(speed + 1.0)"), "x = (speed + 1.0) as.floor Int");
    assert_eq!(old("x = be.Int(\"5\") ?? 0"), "x = \"5\" as Int ?? 0");
    assert_eq!(old("x = lives as BinRat * speed"), "x = (lives as BinRat) * speed");
    let both = refusal("lives = 3\nspeed = 2.5\nx = speed * lives as BinRat\nshow_msg(\"{x}\")\n");
    assert!(both.contains("speed * (lives as BinRat)") && both.contains("(speed * lives) as BinRat"), "{both}");
    assert!(!both.contains("fix:"), "{both}");
    assert!(refusal("x = 3 as.floor Int\nshow_msg(\"{x}\")\n").contains("`as.floor` doesn't fit here"));
    assert!(refusal("x = 3 as Int\nshow_msg(\"{x}\")\n").contains("so `as` does nothing"));
    assert!(refusal("x = 3 as.up Int\nshow_msg(\"{x}\")\n").contains("there's no `as.up`"));
    let measured = refusal("t = 2 secs\nx = t to ms as Text\nshow_msg(x)\n");
    assert!(measured.contains("x = (t to ms) as Text"), "{measured}");
}

// trace: D208. A `\\` note after a line that makes a name gives its type, and is checked.
#[test]
fn d208_a_type_note_gives_the_name_type_and_is_checked() {
    assert_eq!(shows("hp = 10 \\\\ Int\nshow_msg(\"{hp}\")\n"), ["10"]);
    let stale = refusal("hp = 10.0 \\\\ Int\nshow_msg(\"{hp}\")\n");
    assert!(stale.contains("hp = 10.0 \\\\ BinRat"), "{stale}");
    // trace: D239. An empty list's note gives what its first use puts in it.
    let worked_out =
        "empty = {}\nmut later <- {} \\\\ List<Text>\nlater |> add(\"a\")\nshow_msg(\"{empty'len} {later}\")\n";
    assert_eq!(shows(worked_out), ["0 {\"a\"}"]);
    let on_a_change = refusal("mut hp <- 1\nhp <- 2 \\\\ Int\nshow_msg(\"{hp}\")\n");
    assert!(on_a_change.contains("after a line that makes a name"), "{on_a_change}");
}

// trace: D218, D219, D220, D221. Units to be filled in: limited to a group at each call, a span with its point
// written `?U.point`, never a rate, and measured in a named unit only where the group is known.
#[test]
fn d218_to_d221_units_to_be_filled_in() {
    let cooldown = "proc cooldown<?U: time>(left : BinRat[unit: ?U], dt : BinRat[unit: ?U]) -> BinRat[unit: ?U]\n    return left - dt\nend\n";
    assert_eq!(shows(&format!("{cooldown}x = cooldown(2.0 secs, 500.0 ms)\nshow_msg(\"{{x}}\")\n")).len(), 1);
    let outside = refusal(&format!("{cooldown}x = cooldown(2.0 px, 1.0 px)\nshow_msg(\"{{x}}\")\n"));
    assert!(
        outside.contains("`cooldown`'s `?U` must be a unit of `time`, but this call fills it in with `px`"),
        "{outside}"
    );
    let midpoint = "proc midpoint<?Dist: distance>(a : BinRat[unit: ?Dist.point], b : BinRat[unit: ?Dist.point]) -> BinRat[unit: ?Dist.point]\n    return a + (b - a) / 2.0\nend\nm = midpoint(2.0 px.point, 6.0 px.point)\nshow_msg(\"{m}\")\n";
    assert_eq!(shows(midpoint), ["4.0 px.point"]);
    let biggest = "proc biggest<?U: any.unit>(a : BinRat[unit: ?U], b : BinRat[unit: ?U]) -> BinRat[unit: ?U]\n    if a > b\n        return a\n    else\n        return b\n    end\nend\n";
    let point = refusal(&format!("{biggest}x = biggest(2.0 px.point, 3.0 px.point)\nshow_msg(\"{{x}}\")\n"));
    assert!(point.contains("a point, but a unit to be filled in here is a span"), "{point}");
    let rate = refusal(&format!("{biggest}x = biggest(2.0 px per secs, 3.0 px per secs)\nshow_msg(\"{{x}}\")\n"));
    assert!(rate.contains("a unit to be filled in here is one unit by itself"), "{rate}");
    let any = refusal(
        "proc shown<?U: any.unit>(left : BinRat[unit: ?U])\n    show_msg(\"{left to secs}\")\nend\nshown(2.0 secs)\n",
    );
    assert!(any.contains("a value in `?U` isn't measured in `secs`") && any.contains("takes any unit"), "{any}");
    let other_group = refusal(
        "proc shown<?U: time>(left : BinRat[unit: ?U])\n    show_msg(\"{left to px}\")\nend\nshown(2.0 secs)\n",
    );
    assert!(other_group.contains("`?U` is a unit of `time`"), "{other_group}");
    let bare = refusal("proc biggest<?U>(a : BinRat[unit: ?U]) -> BinRat[unit: ?U]\n    return a\nend\n");
    assert!(bare.contains("proc biggest<?U: any.unit>(a : BinRat[unit: ?U]) -> BinRat[unit: ?U]"), "{bare}");
    let as_type = refusal("proc odd<?U: any.unit>(a : ?U)\n    show_msg(\"x\")\nend\n");
    assert!(as_type.contains("`?U` stands for a unit"), "{as_type}");
    let as_unit = refusal("proc odd<?Item: any.type>(a : BinRat[unit: ?Item])\n    show_msg(\"x\")\nend\n");
    assert!(as_unit.contains("`?Item` stands for a type, so it can't be a unit"), "{as_unit}");
}

// trace: D222. Generic records and `one_of`s: their types worked out from their values or written, a requirement
// checked where one is made, one holding itself, one over a unit with a method, compared and kept in a list.
#[test]
fn d222_generic_records_and_one_ofs() {
    let tree = "one_of Tree<?T: any.type>\n    leaf\n    node{left : Tree<?T>, value : ?T, right : Tree<?T>}\n\n    proc size(tree : Tree<?T>) -> Int\n        match tree\n            case leaf\n                return 0\n            case node{left, right}\n                return 1 + (left |> size) + (right |> size);\n        end\n    end\nend\n";
    let pair = "record Pair<?A: any.type, ?B: any.type>\n    first : ?A\n    second : ?B\nend\n";
    let uses = "small = Tree.node{left: Tree.leaf, value: \"x\", right: Tree.node{left: Tree.leaf, value: \"y\", right: Tree.leaf}}\nn = small |> size\npairs = {Pair{first: 1, second: \"a\"}, Pair{first: 2, second: \"b\"}}\nsame = (pairs[pos: 1]) eq Pair{first: 1, second: \"a\"}\nshow_msg(\"{n} {pairs} {same}\")\n";
    assert_eq!(
        shows(&format!("{tree}\n{pair}\n{uses}")),
        ["2 {Pair{first: 1, second: \"a\"}, Pair{first: 2, second: \"b\"}} true"]
    );
    let timer = "record Timer<?U: time>\n    left : BinRat[unit: ?U]\n\n    proc tick(mut timer : Timer<?U>, dt : BinRat[unit: ?U])\n        timer'left <- _ - dt\n    end\nend\n\nmut t <- Timer{left: 2.0 secs}\nt |> tick(0.5 secs)\nshow_msg(\"{t} {t'left}\")\n";
    assert_eq!(shows(timer), ["Timer{left: 1.5 secs} 1.5 secs"]);
    let boxed = "record Box<?N: Number>\n    value : ?N\nend\n\nb = Box{value: \"x\"}\nshow_msg(\"{b'value}\")\n";
    assert!(
        refusal(boxed).contains("`Box`'s `?N` takes `Number`, but the record is filled in with text in quotes"),
        "{}",
        refusal(boxed)
    );
    let unsaid = "one_of Result<?Value: any.type>\n    ok{value : ?Value}\n    failed{reason : Text}\nend\n\nlost = Result.failed{reason: \"lost\"}\nshow_msg(\"{lost}\")\n";
    // trace: D239. Nothing here ever needs `?Value`, so nothing has to say it.
    assert_eq!(shows(unsaid), ["Result.failed{reason: \"lost\"}"]);
    let counted = refusal(&format!("{pair}\nproc odd(bad : Pair<Int>)\n    show_msg(\"{{bad'first}}\")\nend\n"));
    assert!(counted.contains("`Pair` takes 2 types in `< >`, as `Pair<Enemy, Enemy>`"), "{counted}");
}

// trace: D223, D224, D225. What a `mut` parameter is lent: a mutable variable or a part of one, taken out and put
// back, left as it was when the call fails, never reached otherwise during the call, and never a value made there.
#[test]
fn d223_to_d225_lending() {
    let enemy = "record Enemy\n    name : Text\n    hp : Int\n\n    proc hit_hard(mut enemy : Enemy, amount : Int) ! {too_much}\n        enemy'hp <- _ - amount\n        if enemy'hp < 0\n            fail too_much\n        end\n    end\nend\n\n";
    let places = format!(
        "{enemy}mut party <- {{Enemy{{name: \"Gob\", hp: 30}}, Enemy{{name: \"Orc\", hp: 50}}}}\nparty[pos: 2] |> hit_hard(60) ?? ignore\nparty[pos: 1] |> hit_hard(10) ?? ignore\nshow_msg(\"{{party}}\")\n"
    );
    assert_eq!(shows(&places), ["{Enemy{name: \"Gob\", hp: 20}, Enemy{name: \"Orc\", hp: 50}}"]);
    let fixed = format!(
        "{enemy}party = {{Enemy{{name: \"Gob\", hp: 30}}}}\nparty[pos: 1] |> hit_hard(1) ?? ignore\nshow_msg(\"{{party}}\")\n"
    );
    assert!(
        refusal(&fixed).contains("`party` can't be given a new value") || refusal(&fixed).contains("mut party"),
        "{}",
        refusal(&fixed)
    );
    let swap = "record Enemy\n    hp : Int\nend\n\nproc swap_hp(mut a : Enemy, mut b : Enemy)\n    old = a'hp\n    a'hp <- b'hp\n    b'hp <- old\nend\n\nmut goblin <- Enemy{hp: 3}\n";
    let twice = refusal(&format!("{swap}swap_hp(goblin, goblin)\nshow_msg(\"{{goblin'hp}}\")\n"));
    assert!(twice.contains("`goblin` is lent to `swap_hp`, so nothing else in this call can reach it"), "{twice}");
    let made = refusal(&format!("{swap}swap_hp(goblin, Enemy{{hp: 4}})\nshow_msg(\"{{goblin'hp}}\")\n"));
    assert!(made.contains("`swap_hp` changes its `b`, so it's given a mutable variable or a part of one"), "{made}");
    let heal = "record Enemy\n    hp : Int\nend\n\nproc heal(mut target : Enemy, potion : Int)\n    target'hp <- _ + potion\nend\n\nmut goblin <- Enemy{hp: 3}\n";
    let reads = refusal(&format!("{heal}heal(goblin, goblin'hp)\nshow_msg(\"{{goblin'hp}}\")\n"));
    assert!(reads.contains("`goblin` is lent to `heal`, so nothing else in this call can reach it"), "{reads}");
    let reaching = format!(
        "{heal}proc peek -> Int\n    return goblin'hp\nend\nproc heal_more(mut target : Enemy)\n    target'hp <- _ + peek()\nend\nheal_more(goblin)\nshow_msg(\"{{goblin'hp}}\")\n"
    );
    assert!(
        refusal(&reaching).contains("`heal_more` reaches `goblin` itself, so it can't be lent it"),
        "{}",
        refusal(&reaching)
    );
}

// trace: D227. A unit never changes which number types mix: an `Int` with a unit goes into a `BinRat` with one only
// written out, its own unit or another of its group, with the `.0` as the fix.
#[test]
fn d227_an_int_with_a_unit_goes_into_a_bin_rat_only_written_out() {
    let pause = "proc pause(time : BinRat[unit: secs])\n    show_msg(\"{time}\")\nend\n\n";
    let same = refusal(&format!("{pause}pause(2 secs)\n"));
    assert!(same.contains("`pause(2.0 secs)`") && same.contains("don't mix quietly, unit or not"), "{same}");
    let other = refusal(&format!("{pause}pause(2000 ms)\n"));
    assert!(other.contains("`pause(2000.0 ms)`"), "{other}");
    assert_eq!(shows(&format!("{pause}pause(2.0 secs)\npause((2 as BinRat) * 1.0 secs)\n")), ["2.0 secs", "2.0 secs"]);
}

/// trace: D241, D242. Checks that fail while a script runs describe a built-in type as the ones before it runs do.
#[test]
fn d241_failed_checks_describe_types_by_how_they_are_written() {
    let message = refusal("mut n <- 10.0 ** 300.0\nn <- _ * n\n");
    assert!(message.contains("too big, or isn't a real number"), "{message}");
}

/// trace: D243. Everything a script does with whole numbers works the same past 64 bits, and going back below them.
#[test]
fn d243_whole_numbers_of_any_size() {
    let script = "mut score <- 9223372036854775807\nscore <- _ + 1\nup = score\nscore <- _ - 1\nshow_msg(\"{up} {score}\")\nbig = 2 ** 100\nneg = -big\nleft = big rem.floor 1000\ndown = neg div.floor 7\ncut = neg div.trunc 7\nsize = abs(neg)\nlow = min(big, 5)\nhigh = max(neg, 5)\nheld = clamp(big, low: 0, high: 9)\nshow_msg(\"{neg} {left} {down} {cut} {size} {low} {high} {held}\")\nsame = big eq 2 ** 100\nmore = 5 < big\nless = neg < 5\ndiffer = big not_eq neg\nshow_msg(\"{same} {more} {less} {differ}\")\n";
    assert_eq!(
        shows(script),
        [
            "9223372036854775808 9223372036854775807",
            "-1267650600228229401496703205376 376 -181092942889747057356671886483 -181092942889747057356671886482 1267650600228229401496703205376 5 5 9",
            "true true true true"
        ]
    );
    let held = "big = 2 ** 70\nfor i from big to big + 1\n    show_msg(\"{i}\")\nend\nfor i from big before big - 5 step_by -3\n    show_msg(\"{i}\")\nend\nmut counts <- {:}\ncounts[key: big] <- 7\ncounts[key: 2 ** 70] <- 8\ncounts[key: 3] <- 9\nfound = counts[key: 2 ** 70] ?? 0\nlist = {big, 1}\nalike = list eq {2 ** 70, 1}\nshow_msg(\"{found} {counts} {alike}\")\n";
    assert_eq!(
        shows(held),
        [
            "1180591620717411303424",
            "1180591620717411303425",
            "1180591620717411303424",
            "1180591620717411303421",
            "8 {1180591620717411303424: 8, 3: 9} true"
        ]
    );
    let turned = "read = \" -123456789012345678901234567890 \" as Int ?? 0\nbad = \"12x\" as Int ?? 7\nspeed = 10.0 ** 30.0\nwhole = speed as.floor Int\nback = (2 ** 70) as BinRat\nprice = exactly 0.5 * 2 ** 70\nroom = (2 ** 70 * 1 dozens) to each\nshow_msg(\"{read} {bad} {whole} {back} {price} {room}\")\ngroup.unit packs\n    _::each base\n    _::dozens = 12 each\nend\n";
    assert_eq!(
        shows(turned),
        [
            "-123456789012345678901234567890 7 1000000000000000019884624838656 ~1180591620717411300000.0 590295810358705651712.0 14167099448608935641088"
        ]
    );
}

/// trace: D14, D243. Numbers nothing uses any more are let go, so a loop making them stays within its memory cap, and
/// one that keeps growing ends at it.
#[test]
fn d243_unused_big_numbers_are_let_go() {
    let loops = "mut n <- 2 ** 200\nkept = n\nfor unused i from 1 to 50000\n    n <- _ + 1\nend\nn <- _ - kept\nshow_msg(\"{n}\")\n";
    assert_eq!(shows(loops), ["50000"]);
    let grows = "mut n <- 3\nwhile true\n    n <- _ * n\nend\n";
    let why = refusal(grows);
    assert!(why.contains("limit reached"), "{why}");
}

/// trace: D43, D252, D253. A word and its kinds, declared with `kinds`; `fam` is refused with it as the fix, and is an
/// ordinary name otherwise. A comparison is a value anywhere.
#[test]
fn d252_kinds_holds_a_word_and_its_kinds() {
    let spawn = "kinds.proc spawn\n    spawn(name : Text)\n        show_msg(\"A {name}\")\n    end\n    spawn.boss(name : Text)\n        show_msg(\"The boss {name}\")\n    end\nend\nspawn(\"rat\")\nspawn.boss(\"rat\")\nfam = 5 > 3\nshow_msg(\"{fam}\")\n";
    assert_eq!(shows(spawn), ["A rat", "The boss rat", "true"]);
    let old = refusal(&spawn.replace("kinds.proc", "fam.proc"));
    assert!(old.contains("fix:     `kinds.proc spawn`"), "{old}");
}
