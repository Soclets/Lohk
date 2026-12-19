//! Small scripts run through a host, each checking what one decision makes a script show (D79 to D105).

use std::sync::{Arc, Mutex};

use wax::{Called, Doors, Error, Limits, Script};

const LIMITS: Limits = Limits { steps: 1_000_000, memory: 1 << 20 };

/// What a script shows through `show_msg`, or the first line of why it stopped or was refused.
fn run(source: &str) -> Result<Vec<String>, String> {
    let shown = Arc::new(Mutex::new(Vec::new()));
    let mut doors = Doors::new();
    let into = Arc::clone(&shown);
    doors
        .add("show_msg", move |text: String| into.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(text))
        .map_err(|message| message.text())?;
    match Script::load("test.wax", source, &doors, LIMITS) {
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
    let script = "found : Maybe<Int> = Maybe.some{value: 3}\nvalue : _ = found ?? crash\nshow_msg(\"{value}\")\n";
    assert_eq!(shows(script), ["3"]);
    let none = "found : Maybe<Int> = Maybe.none\nvalue : _ = found ?? crash\nshow_msg(\"{value}\")\n";
    assert!(refusal(none).contains("this `Maybe` is `none`"), "{}", refusal(none));
    let ignored = "found : Maybe<Int> = Maybe.none\nvalue : _ = found ?? ignore\nshow_msg(\"{value}\")\n";
    assert!(refusal(ignored).contains("`?? ignore`"), "{}", refusal(ignored));
}

// trace: D80
#[test]
fn d80_instead_is_the_last_line_of_its_case() {
    let script = "proc pick(n : Int) -> Int ! {low}\n    if n < 1\n        fail low\n    else\n        return n\n    end\nend\nvalue : _ = pick(0) otherwise\n    case low\n        instead 1\n        show_msg(\"after\")\nend\nshow_msg(\"{value}\")\n";
    assert!(refusal(script).contains("this line can never run"), "{}", refusal(script));
}

// trace: D82
#[test]
fn d82_a_written_type_leaves_out_what_the_value_shows() {
    assert_eq!(shows("board : Array[len: 3] = {all: 0}\nshow_msg(\"{board}\")\n"), ["{0, 0, 0}"]);
    assert!(refusal("bag : List[len.max: 2] = {}\nshow_msg(\"{bag}\")\n").contains("leaves out what it holds"));
}

// trace: D83, D86, D105
#[test]
fn d83_d86_d105_names_and_dictionaries() {
    assert!(refusal("all : _ = 3\nshow_msg(\"{all}\")\n").contains("a name can't be `all`"));
    let stock = "stock : Dict<key: Text, value: Int> = {\"a\": 1, \"b\": 2}\n";
    assert_eq!(
        shows(&format!("{stock}for_each count at key unused item in stock\n    show_msg(\"{{count}}\")\nend\n")),
        ["1", "2"]
    );
    let by_place = format!("{stock}for_each count at pos place in stock\n    show_msg(\"{{count}} {{place}}\")\nend\n");
    assert!(refusal(&by_place).contains("for_each count at key place in stock"), "{}", refusal(&by_place));
    let leaving = "proc first(event : Maybe<Int>) -> Int\n    match event\n        case some{value}\n            return value\n        case none\n    end\n    return 0\nend\nfound : Maybe<Int> = Maybe.none\nn : _ = first(found)\nshow_msg(\"{n}\")\n";
    assert!(refusal(leaving).contains("follows a `match` that can leave"), "{}", refusal(leaving));
}

// trace: D87
#[test]
fn d87_arguments_go_in_their_declared_order() {
    let heal = "proc heal(hp : Int, amount : Int, times : Int) -> Int\n    labels {amount as by, times as times}\n    return hp + amount * times\nend\n";
    let wrong = format!("{heal}value : _ = heal(10, times: 2, by: 5)\nshow_msg(\"{{value}}\")\n");
    assert!(refusal(&wrong).contains("value : _ = heal(10, by: 5, times: 2)"), "{}", refusal(&wrong));
    let any = heal.replace("labels {", "labels.any_order {");
    assert_eq!(shows(&format!("{any}value : _ = heal(10, times: 2, by: 5)\nshow_msg(\"{{value}}\")\n")), ["20"]);
}

// trace: D89, D90, D93, D96
#[test]
fn d89_to_d96_refusals() {
    assert!(
        refusal("words : _ = \"a b\" |> split(by: \"\")\nshow_msg(\"{words}\")\n")
            .contains("splits a text by an empty text")
    );
    let running = "proc pieces(by : Text) -> List<Text>\n    return \"a b\" |> split(by: by)\nend\nwords : _ = pieces(\"\")\nshow_msg(\"{words}\")\n";
    assert!(refusal(running).contains("check failed"), "{}", refusal(running));
    let partway = "record Shop\n    stock : List<Text>\nend\nmut shops : Dict<key: Text, value: Shop> = {\"north\": Shop{stock: {}}}\nshops[key: \"north\"].stock |> add(\"Key\")\nshow_msg(\"{shops}\")\n";
    assert!(refusal(partway).contains("through a `Dict`'s key"), "{}", refusal(partway));
    assert!(refusal("one_of Nothing\nend\n").contains("has no cases"));
    assert!(refusal("a : _ = \"x\" < \"y\"\nshow_msg(\"{a}\")\n").contains("aren't put in order"));
}

// trace: D95, D100
#[test]
fn d95_d100_bigger_values_compare_and_show_as_written() {
    let script = "record Spot\n    x : Int\n    y : Float\nend\na : _ = Spot{x: 1, y: ~0.1}\nb : _ = Spot{x: 1, y: ~0.1}\nsame : _ = a eq b\nstock : Dict<key: Text, value: Int> = {\"a\": 1, \"b\": 2}\nagain : Dict<key: Text, value: Int> = {\"b\": 2, \"a\": 1}\nalike : _ = stock eq again\nlist : _ = {a, b}\nquote : _ = \"say \\\"hi\\\" \\{x}{tab}\"\nquotes : _ = {quote}\nshow_msg(\"{same} {alike} {list} {quotes}\")\n";
    assert_eq!(shows(script), ["true true {Spot{x: 1, y: ~0.1}, Spot{x: 1, y: ~0.1}} {\"say \\\"hi\\\" \\{x}{tab}\"}"]);
}

// trace: D99
#[test]
fn d99_a_range_is_a_list() {
    assert_eq!(
        shows("rounds : _ = range(from: 10, before: 0, step_by: -3)\nshow_msg(\"{rounds} {rounds.len}\")\n"),
        ["{10, 7, 4, 1} 4"]
    );
    assert!(
        refusal("huge : _ = range(from: 1, to: 9223372036854775807)\nshow_msg(\"{huge.len}\")\n")
            .contains("ran out of memory")
    );
}

// trace: D101
#[test]
fn d101_be_bool_reads_true_or_false() {
    assert_eq!(
        shows("a : _ = be.Bool(\"true\") ?? false\nb : _ = be.Bool(\"yes\") ?? false\nshow_msg(\"{a} {b}\")\n"),
        ["true false"]
    );
    assert!(refusal("a : _ = be.Bool(1)\nshow_msg(\"{a}\")\n").contains("no conversion from"));
}

// trace: D103, D104
#[test]
fn d103_d104_settings_and_defaults_from_plain_values() {
    let script = "max_items : _ = 2\nstarting : _ = {\"Gem\"}\none_of Color\n    red\n    blue\nend\nproc spawn(kind : Text, color : Color, loot : List<Text>)\n    labels {color as color, loot as loot}\n    defaults {color: Color.red, loot: starting}\n    show_msg(\"{kind} {color} {loot}\")\nend\nbag : List<Text>[len.max: max_items] = {\"a\"}\nspawn(\"orc\")\nshow_msg(\"{bag}\")\n";
    assert_eq!(shows(script), ["orc Color.red {\"Gem\"}", "{\"a\"}"]);
    assert!(
        refusal("mut limit : _ = 2\nbag : List<Text>[len.max: limit] = {}\nshow_msg(\"{bag}\")\n")
            .contains("is a mutable variable")
    );
}

/// Two procedures that fail as the handler tests' handlers expect.
const LOADERS: &str = "proc load_level(name : Text) -> Int ! {not_found, broken}\n    if name eq \"forest\"\n        fail not_found\n    elif name eq \"swamp\"\n        fail broken\n    else\n        return 7\n    end\nend\n\nproc load_save(slot : Text) -> Int ! {not_found, broken}\n    if slot eq \"slot1\"\n        fail not_found\n    elif slot eq \"slot2\"\n        fail broken\n    else\n        return 2\n    end\nend\n\n";

const GROUP: &str = "group.handler level_failed\n    handles {load_level, load_save}\n    _::start_over\n        case not_found\n            instead 1\n        case broken\n            instead 1\n    end \\\\ _::start_over\n    _::start_at(level : Int)\n        labels {level as level}\n        case not_found\n            instead level\n        case broken\n            instead level\n    end\n    _::give_up\n        case not_found\n            return\n        case broken\n            return\n    end\nend \\\\ group.handler level_failed\n\n";

// trace: D97, D98, D110, Unio D42, D43, D44
#[test]
fn d110_handlers_are_used_as_if_their_cases_were_written_at_the_call() {
    let script = format!(
        "{LOADERS}{GROUP}proc try_both\n    lost : _ = load_level(\"swamp\") ?? _::^give_up\n    show_msg(\"never {{lost}}\")\nend\n\na : _ = load_level(\"forest\") ?? _::start_over\nb : _ = load_save(\"slot1\") ?? level_failed::start_at(level: 3)\nc : _ = load_level(\"cave\") otherwise\n    include _::start_over\nend\nd : _ = load_level(\"swamp\") otherwise\n    include _::start_at(level: 9)\nend\nshow_msg(\"{{a}} {{b}} {{c}} {{d}}\")\ntry_both()\nshow_msg(\"after\")\n"
    );
    assert_eq!(shows(&script), ["1 3 7 9", "after"]);
}

// trace: D98, D110, Unio D42
#[test]
fn d110_handler_refusals() {
    let with = |line: &str| format!("{LOADERS}{GROUP}{line}\nshow_msg(\"{{a}}\")\n");
    assert!(refusal(&with("a : _ = load_level(\"x\") ?? _::give_up")).contains("::^give_up"));
    assert!(refusal(&with("a : _ = load_level(\"x\") ?? _::^start_over")).contains("takes no `^`"));
    assert!(refusal(&with("a : _ = load_level(\"x\") ?? _::begin_again")).contains("has `_::begin_again`"));
    assert!(
        refusal(&with("a : _ = load_level(\"x\") ?? level_failed::begin_again"))
            .contains("has no handler `level_failed::begin_again`")
    );
    let one_line = refusal(&with("a : _ = load_level(\"x\") otherwise level_failed::start_over"));
    assert!(one_line.contains("a : _ = load_level(\"x\") ?? level_failed::start_over"), "{one_line}");
    let twice =
        with("a : _ = load_level(\"x\") otherwise\n    include _::start_over\n    case broken\n        instead 2\nend");
    assert!(refusal(&twice).contains("handled twice"), "{}", refusal(&twice));
    let second = GROUP.replace("group.handler level_failed", "group.handler save_failed");
    let both = format!("{LOADERS}{GROUP}{second}a = load_level(\"x\") ?? _::start_over\nshow_msg(\"{{a}}\")\n");
    assert!(refusal(&both).contains("could be"), "{}", refusal(&both));
    assert!(refusal("fam.handler level_failed\nend\n").contains("`group.handler`"));
}

// trace: D107, D128
#[test]
fn d107_d128_ranged_numbers_are_checked_where_values_land() {
    let script = "mut hp : Int[min.clamp: 0, max.clamp: 100] = 100\nhp = hp - 150\nlow : _ = hp\nhp = hp + 500\nrecord Stats\n    level : Int[min.clamp: 1, max.clamp: 10]\nend\nstats : _ = Stats{level: 50}\nproc volume(v : Int[min.clamp: 0, max.clamp: 100]) -> Int\n    return v\nend\nloud : _ = volume(170)\nshow_msg(\"{low} {hp} {stats.level} {loud}\")\n";
    assert_eq!(shows(script), ["0 100 10 100"]);
    let hard = "mut gold : Int[min: 0] = 10\nproc spend(amount : Int)\n    gold = gold - amount\nend\nspend(20)\nshow_msg(\"{gold}\")\n";
    assert!(refusal(hard).contains("this value is below its type's `min: 0`"), "{}", refusal(hard));
    assert!(refusal("gold : Int[min: 0] = -5\nshow_msg(\"{gold}\")\n").contains("below its type's `min: 0`"));
    let argument = "proc volume(v : Int[min: 0, max: 100])\n    show_msg(\"{v}\")\nend\nvolume(150)\n";
    assert!(refusal(argument).contains("above its type's `max: 100`"), "{}", refusal(argument));
    let floats = "speed : Float[min.clamp: 0.0, max.clamp: 12.5] = 20.0\nshow_msg(\"{speed}\")\n";
    assert_eq!(shows(floats), ["12.5"]);
}

// trace: D107, D108, D109, D114
#[test]
fn d108_d109_d114_maths() {
    let script = "x : _ = 3\nsquare : _ = x ** 2\narea : _ = 2 * x ** 2\nroot : _ = 2.0 ** 0.5\nangle : _ = atan2(y: 1.0, x: 1.0)\nwave : _ = sin(1.0)\nfar : _ = abs(-7)\nlow : _ = min(3.5, 2.5)\nhigh : _ = max(2, 9)\nheld : _ = clamp(150, low: 0, high: 100)\npart : _ = lerp(0.0, to: 10.0, by: 0.25)\nshow_msg(\"{square} {area} {root} {pi} {angle} {wave} {far} {low} {high} {held} {part}\")\n";
    assert_eq!(
        shows(script),
        ["9 18 ~1.4142135623730951 ~3.141592653589793 ~0.7853981633974483 ~0.8414709848078965 7 2.5 9 100 2.5"]
    );
    assert!(refusal("big : _ = 2 ** 70\nshow_msg(\"{big}\")\n").contains("too big for an `Int`"));
    assert!(refusal("half : _ = 2 ** -1\nshow_msg(\"{half}\")\n").contains("negative power"));
    assert!(refusal("x : _ = asin(2.0)\nshow_msg(\"{x}\")\n").contains("from -1 to 1"));
    assert!(refusal("pi : _ = 3.0\nshow_msg(\"{pi}\")\n").contains("one of Wax's own words"));
    assert!(refusal("mixed : _ = min(1, 2.0)\nshow_msg(\"{mixed}\")\n").contains("one type"));
    assert!(refusal("x : _ = newln\nshow_msg(x)\n").contains("{newln}"));
}

#[test]
fn d112_d120_d122_units_convert_where_exact_and_measure_with_in() {
    // trace: D227. An `Int` with a unit goes into a `Float` with one only written out.
    let script = "total : _ = 2 secs + 500 ms\nseconds : _ = total to secs\nwait_for : Float[unit: secs] = 2500.0 ms\nspeed : _ = 120.0 px per secs\nstep : _ = speed * 0.5 secs\nshow_msg(\"{total} {seconds} {total to ms} {wait_for} {step}\")\n";
    assert_eq!(shows(script), ["2500 ms 2.5 2500 2.5 secs 60.0 px"]);
    assert!(refusal("x : _ = 2 secs + 3 px\nshow_msg(\"{x}\")\n").contains("units of different groups"));
    assert!(refusal("x : _ = 2 secs\ny : _ = x to px\nshow_msg(\"{y}\")\n").contains("isn't measured in `px`"));
    assert!(refusal("x : Int[unit: secs] = 1500 ms\nshow_msg(\"{x}\")\n").contains("isn't always an integer"));
    assert!(refusal("x : Float[unit: secs] = 2.0\nshow_msg(\"{x}\")\n").contains("2.0 secs"));
}

#[test]
fn d113_angles_take_units_and_a_radian_is_180_over_pi_degrees() {
    let script = "up : _ = sin(90 degs)\nside : _ = cos(0.5 turns)\naim : _ = atan2(y: 3.0 px, x: 3.0 px)\nhalf : _ = 0.5 turns\nshow_msg(\"{up} {side} {aim} {aim to degs} {half to rads}\")\n";
    assert_eq!(shows(script), ["1.0 -1.0 ~0.7853981633974483 rads 45.0 ~3.141592653589793"]);
    assert!(refusal("x : _ = 2 degs + 1 rads\nshow_msg(\"{x}\")\n").contains("isn't always an integer"));
    assert!(refusal("x : _ = sin(2 secs)\nshow_msg(\"{x}\")\n").contains("angle"));
}

#[test]
fn d121_points_and_spans() {
    let script = "mut x : Float[unit: px.point] = 100.0 px.point\nx = x + 5.0 px\ngap : _ = x - 40.0 px.point\nshow_msg(\"{x} {gap}\")\n";
    assert_eq!(shows(script), ["105.0 px.point 65.0 px"]);
    assert!(refusal("a : _ = 1.0 px.point\nb : _ = a + a\nshow_msg(\"{b}\")\n").contains("point"));
}

#[test]
fn d123_a_script_declares_its_own_units() {
    let script = "group.unit money\n    _::cents base\n    _::dollars = 100 cents\nend\nprice : _ = 3 dollars + 50 cents\nshow_msg(\"{price} {price to dollars}\")\n";
    assert_eq!(shows(script), ["350 cents 3.5"]);
    let inexact = "group.unit length\n    _::m base\n    _::ft = ~0.3048 m\nend\nlong : Int[unit: m] = 10 ft\nshow_msg(\"{long}\")\n";
    assert!(refusal(inexact).contains("isn't always an integer"));
    let two_bases =
        "group.unit money\n    _::cents base\n    _::dollars base\nend\nx : _ = 1 cents\nshow_msg(\"{x}\")\n";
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
        let text = |message: wax::Message| message.text();
        doors.add("show_msg", push.clone()).map_err(text)?;
        doors.add_unit_group("money", &[("cents", "base"), ("dollars", "100 cents")]).map_err(text)?;
        doors
            .add("wait", move |seconds: f64| push(format!("waited {seconds}")))
            .and_then(|door| door.units([Some("secs")]))
            .map_err(text)?;
        doors.add("now", || 1.5).and_then(|door| door.result_unit("secs")).map_err(text)?;
        doors.add("pay", |cents: i64| cents).and_then(|door| door.units([Some("cents")])).map_err(text)?;
        match Script::load("test.wax", source, &doors, LIMITS) {
            Ok(_) => Ok(shown.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()),
            Err(Error::Refused(messages)) => Err(messages.text()),
            Err(other) => Err(other.to_string()),
        }
    };
    assert_eq!(
        run(
            "wait(500.0 ms)\nstarted : _ = now()\nshow_msg(\"{started}\")\npaid : _ = pay(2 dollars)\nshow_msg(\"{paid}\")\n"
        ),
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
    let script = "a : _ = atan2(y: 0.0, x: 0.0)\nb : _ = atan2(y: 1.0, x: 1.0) - 0.5\nc : _ = asin(1.0)\nd : _ = atan2(y: -0.0, x: -1.0)\ne : _ = atan2(y: 0.0 px, x: 0.0 px)\nshow_msg(\"{a} {b} {c} {d} {e}\")\n";
    assert_eq!(shows(script), ["0.0 ~0.2853981633974483 ~1.5707963267948966 ~3.141592653589793 0.0 rads"]);
}

#[test]
fn d115_huge_int_never_overflows() {
    let script = "mut cookies : HugeInt = 0\nclicks : _ = 9223372036854775807\ncookies = cookies + clicks\ncookies = cookies * clicks\nbest : _ = be.Int(cookies) ?? 0\nsmall : HugeInt = 42\nback : _ = be.Int(small) ?? 0\nbig : HugeInt = 2\npower : _ = big ** 100\nread : _ = be.HugeInt(\"123456789012345678901234567890\") ?? 0\nwritten : HugeInt = 100000000000000000000000\nshow_msg(\"{cookies} {best} {back} {power} {read} {written}\")\n";
    assert_eq!(
        shows(script),
        [
            "85070591730234615847396907784232501249 0 42 1267650600228229401496703205376 123456789012345678901234567890 100000000000000000000000"
        ]
    );
    assert!(refusal("x : _ = 100000000000000000000000\nshow_msg(\"{x}\")\n").contains("too big for an `Int`"));
    assert!(refusal("x : HugeInt = 2\ny : _ = x + 0.5\nshow_msg(\"{y}\")\n").contains("can't mix"));
    assert!(refusal("x : HugeInt = 7\ny : _ = x / 2\nshow_msg(\"{y}\")\n").contains("leaves a remainder"));
}

#[test]
fn d116_d119_d124_d125_decimals_are_exact_and_keep_their_places() {
    let script = "mut gold : Decimal = 0.0\nprice : Decimal = 4.99\ngold = gold + price * 3\nhalf : _ = 0.5 + gold\na : Decimal = 1.50\nb : _ = a + 1.50\nsame : _ = b eq 3.0\nten : Decimal = 10.0\nthird : _ = ten / 3\nshow_msg(\"{gold} {half} {b} {same} {third} {third, places: 2}\")\n";
    assert_eq!(shows(script), ["14.97 15.47 3.00 true 3.333333333333333333333333333333333 3.33"]);
    assert!(refusal("x : Decimal = ~0.1\nshow_msg(\"{x}\")\n").contains("takes no `~`"));
    assert!(refusal("x : Decimal = 1.5\ny : Float = 2.0\nz : _ = x + y\nshow_msg(\"{z}\")\n").contains("can't mix"));
    let exact = "x : HugeDecimal = 0.1\ny : _ = x + 0.2\nz : _ = x * x * x\nshow_msg(\"{y} {z}\")\n";
    assert_eq!(shows(exact), ["0.3 0.001"]);
    assert!(
        run("x : HugeDecimal = 1.0\ny : _ = x / 3\nshow_msg(\"{y}\")\n")
            .err()
            .unwrap_or_default()
            .contains("no exact decimal answer")
    );
}

#[test]
fn d126_converting_between_number_types() {
    let script = "price : Decimal = 4.99\nf : _ = be.Int.floor(price) ?? 0\nn : _ = be.Int.nearest(price) ?? 0\nfloat : _ = be.Float(price) ?? 0.0\nshown : _ = be.Decimal.shown(~0.1)\nnearest : _ = be.Decimal.nearest(~0.1)\nread : _ = be.Decimal(\" 12.50 \") ?? 0.0\nbad : _ = be.Decimal(\"twelve\") ?? 0.0\nhuge : HugeDecimal = 1.25\nback : _ = be.Decimal(huge) ?? 0.0\nwhole : _ = be.HugeInt.ceil(huge)\nshow_msg(\"{f} {n} {float} {shown} {nearest} {read} {bad} {back} {whole}\")\n";
    assert_eq!(shows(script), ["4 5 ~4.99 0.1 0.1000000000000000055511151231257827 12.50 0.0 1.25 2"]);
    assert!(refusal("x : _ = be.Decimal(~0.1)\nshow_msg(\"{x}\")\n").contains("needs to say which `Decimal`"));
    assert!(
        refusal("x : Decimal = 2.5\ny : _ = be.Int(x) ?? 0\nshow_msg(\"{y}\")\n")
            .contains("needs to say how the fraction goes")
    );
}

#[test]
fn d127_operations_on_the_new_number_types() {
    let script = "pot : Decimal = 10.00\nshare : _ = pot div.floor 3\nleft : _ = pot rem.floor 3\nr : Decimal = 2.25\nroot : _ = sqrt(r)\nsquare : _ = r ** 2\nsize : _ = abs(-r)\nlow : _ = min(r, 1.5)\nmid : _ = lerp(r, to: 4.25, by: 0.5)\nh : HugeDecimal = 2.25\nhroot : _ = sqrt(h)\nshow_msg(\"{share} {left} {root} {square} {size} {low} {mid} {hroot}\")\n";
    assert_eq!(shows(script), ["3 1.00 1.5 5.0625 2.25 1.5 3.250 1.5"]);
    assert!(
        run("h : HugeDecimal = 2.0\nr : _ = sqrt(h)\nshow_msg(\"{r}\")\n")
            .err()
            .unwrap_or_default()
            .contains("no exact decimal answer")
    );
    assert!(refusal("x : HugeInt = 4\ny : _ = sqrt(x)\nshow_msg(\"{y}\")\n").contains("`sqrt` takes"));
}

// trace: D107, D115, D120
#[test]
fn d115_a_huge_int_takes_units_and_limits() {
    let script = "mut x : HugeInt[min.clamp: 0, max.clamp: 1000] = 5\nx = x * 1000\nbig : HugeInt = 99999999999999999999\ny : HugeInt[max.clamp: 7] = big\nproc cap(v : HugeInt[min.clamp: 10]) -> HugeInt\n    return v\nend\nz : _ = cap(3)\nmut gold : HugeInt[unit: cents] = 250 cents\ngold = gold + 2 dollars\nw : _ = gold to cents\nmore : _ = gold > 3 dollars\nshow_msg(\"{x} {y} {z} {gold} {w} {more}\")\ngroup.unit money\n    _::cents base\n    _::dollars = 100 cents\nend\n";
    assert_eq!(shows(script), ["1000 7 10 450 cents 450 true"]);
    assert!(refusal("h : HugeInt[min: 0] = -5\nshow_msg(\"{h}\")\n").contains("below its type's `min: 0`"));
    assert!(refusal("d : Decimal[min: 0] = 5\nshow_msg(\"{d}\")\n").contains("isn't decided yet"));
}

// trace: D146, D157, D158
#[test]
fn d146_d157_d158_return_for_each_and_eq_are_the_words() {
    let script = "proc twice(n : Int) -> Int\n    return n * 2\nend\nmut total : _ = 0\nfor_each n in {1, 2}\n    if n not_eq 2\n        total = total + twice(n)\n    end\nend\nsame : _ = total eq 2\nshow_msg(\"{total} {same}\")\n";
    assert_eq!(shows(script), ["2 true"]);
    // `each` alone is a name, now that `for_each` is one keyword; `for` is a keyword again, for counting (D172).
    assert_eq!(shows("each : _ = 2\nshow_msg(\"{each}\")\n"), ["2"]);
    assert!(!refusal("for = 1\n").is_empty());
    // `ret`, `incl` and `use` are plain names again.
    assert_eq!(shows("ret : _ = 1\nincl : _ = 2\nuse : _ = 3\nshow_msg(\"{ret} {incl} {use}\")\n"), ["1 2 3"]);
    let old = "proc one -> Int\n    ret 1\nend\n";
    assert!(refusal(old).contains("comes after the end of this line's statement"), "{}", refusal(old));
    assert!(!refusal("a = 1\nb = a == 1\n").is_empty());
    assert!(!refusal("a = 1\nb = a != 1\n").is_empty());
    let failing = "proc pick(n : Int) -> Int ! {low}\n    if n < 0\n        fail low\n    else\n        return n\n    end\nend\nv : _ = pick(-1) otherwise\n    case low\n        instead 7\nend\nshow_msg(\"{v}\")\n";
    assert_eq!(shows(failing), ["7"]);
}

// trace: D131, Unio D42
#[test]
fn d131_a_handler_missing_a_case_after_question_marks_is_named_as_a_handler() {
    let script = "proc load(name : Text) -> Int ! {not_found, broken}\n    if name eq \"cave\"\n        fail not_found\n    elif name eq \"ruin\"\n        fail broken\n    else\n        return 3\n    end\nend\n\ngroup.handler load_failed\n    handles {load}\n    _::start_over\n        case not_found\n            instead 1\n    end\nend\n\nlevel : _ = load(\"cave\") ?? _::start_over\nshow_msg(\"{level}\")\n";
    assert!(refusal(script).contains("this handler has no `case` for `broken`"), "{}", refusal(script));
    let included =
        script.replace("load(\"cave\") ?? _::start_over", "load(\"cave\") otherwise\n    include _::start_over\nend");
    assert!(refusal(&included).contains("this `otherwise` has no `case` for `broken`"), "{}", refusal(&included));
}

// trace: D147
#[test]
fn d147_underscore_reads_what_the_change_changes() {
    let name = "mut score : _ = 5\nscore = _ * _ + 1\nshow_msg(\"{score}\")\n";
    assert_eq!(shows(name), ["26"]);
    // A position is worked out once, before the value, so `bump` growing the list doesn't move it.
    let once = "mut g : _ = {3}\nproc bump -> Int\n    g |> add(9)\n    return 1\nend\ng[pos: g.len] = bump() + _\nshow_msg(\"{g}\")\n";
    assert_eq!(shows(once), ["{4, 9}"]);
    // A key's value is read as a lookup is, so it may be missing.
    let counts = "mut d : Dict<key: Text, value: Int> = {:}\nd[key: \"a\"] = (_ ?? 0) + 1\nd[key: \"a\"] = (_ ?? 0) + 1\nn : _ = d[key: \"a\"] ?? 0\nshow_msg(\"{n}\")\n";
    assert_eq!(shows(counts), ["2"]);
    let bare = "mut d : Dict<key: Text, value: Int> = {:}\nd[key: \"a\"] = _ + 1\n";
    assert!(refusal(bare).contains("this can fail with `missing`"), "{}", refusal(bare));
    // Through a way into a part of a part.
    let deep = "record P\n    hp : Int\nend\nmut ps : _ = {{P{hp: 1}}, {P{hp: 5}}}\nps[pos: 2][pos: 1].hp = _ * 10\nv : _ = ps[pos: 2][pos: 1].hp\nshow_msg(\"{v}\")\n";
    assert_eq!(shows(deep), ["50"]);
    let making = "y : _ = _ + 1\nshow_msg(\"{y}\")\n";
    assert!(refusal(making).contains("`_` is the value of what an `=` changes"), "{}", refusal(making));
}

// trace: D148, D149
#[test]
fn d148_d149_measuring_is_written_to_and_maths_before_it_is_bracketed() {
    assert_eq!(
        shows("total : _ = 2 secs + 500 ms\nms : _ = total to ms\nshow_msg(\"{ms} {total to secs}\")\n"),
        ["2500 2.5"]
    );
    let bare = "a : _ = 2 secs\nb : _ = 500 ms\nc : _ = a + b to ms\n";
    let refused = refusal(bare);
    assert!(refused.contains("c : _ = (a + b) to ms"), "{refused}");
}

// trace: D17. A check failing in an instruction made of two points at its maths, as it did when they were two.
#[test]
fn d17_a_fused_instruction_points_at_its_maths() {
    let call = "proc down(n : Int) -> Int\n    if n < -9223372036854775806\n        return n\n    else\n        return down(n - 3)\n    end\nend\na : _ = down(-9223372036854775800)\nshow_msg(\"{a}\")\n";
    assert!(refusal(call).contains("test.wax:5:21"), "{}", refusal(call));
    let sum = "proc add(a : Int, b : Int) -> Int\n    return a + b\nend\nc : _ = add(9223372036854775807, 1)\nshow_msg(\"{c}\")\n";
    assert!(refusal(sum).contains("test.wax:2:12"), "{}", refusal(sum));
}

// trace: D115, D107. A `HugeInt`'s limits may be past an `Int`'s range.
#[test]
fn d115_a_huge_int_limit_past_an_int() {
    let clamped =
        "mut x : HugeInt[max.clamp: 100000000000000000000] = 5\nx = x * 100000000000000000000\nshow_msg(\"{x}\")\n";
    assert_eq!(shows(clamped), ["100000000000000000000"]);
    let checked = "mut y : HugeInt[max: 100000000000000000000] = 1\ny = y * 10000000000\nshow_msg(\"{y}\")\ny = y * 100000000000\n";
    assert!(refusal(checked).contains("above its type's `max: 100000000000000000000`"), "{}", refusal(checked));
    let written = "z : HugeInt[max: 100000000000000000000] = 200000000000000000000\nshow_msg(\"{z}\")\n";
    assert!(refusal(written).contains("this is above its type's `max: 100000000000000000000`"), "{}", refusal(written));
    let crossed = "w : HugeInt[min: 100000000000000000000, max: 5] = 7\nshow_msg(\"{w}\")\n";
    assert!(refusal(crossed).contains("lowest edge is above its highest"), "{}", refusal(crossed));
    let same =
        "a : HugeInt[max: 100000000000000000000] = 5\nb : HugeInt[max: 100000000000000000000] = a\nshow_msg(\"{b}\")\n";
    assert_eq!(shows(same), ["5"]);
}

// trace: D161. Generic procedures: one copy per set of types, every value's holders counted right, and what a type
// parameter can do, or a host's call to one, left undecided.
#[test]
fn d161_generic_procedures_fill_in_their_types_at_each_call() {
    let nested = "proc wrap<?Item: any.type>(a : ?Item) -> List<?Item>\n    return {a, a}\nend\nproc twice<?Item: any.type>(a : ?Item) -> List<List<?Item>>\n    inner : _ = wrap(a)\n    return {inner, wrap(a)}\nend\nnames : _ = twice(\"Ann\")\nnumbers : _ = twice(4)\nshow_msg(\"{names} {numbers}\")\n";
    assert_eq!(shows(nested), ["{{\"Ann\", \"Ann\"}, {\"Ann\", \"Ann\"}} {{4, 4}, {4, 4}}"]);
    let failing = "proc pick<?Item: any.type>(items : List<?Item>, spot : Int) -> ?Item ! {missing}\n    if spot > items.len\n        fail missing\n    else\n        return items[pos: spot]\n    end\nend\nmut held : _ = {\"a\", \"b\"}\nfirst : _ = pick(held, 1) ?? \"none\"\nheld[pos: 1] = \"z\"\nlater : _ = pick(held, 5) ?? \"none\"\nshow_msg(\"{first} {later} {held}\")\n";
    assert_eq!(shows(failing), ["a none {\"z\", \"b\"}"]);
    let from_result = "proc first<?Item: any.type>(items : List<?Item>) -> Maybe<?Item>\n    for_each item in items\n        return Maybe.some{value: item}\n    end\n    return Maybe.none\nend\nempty : List<Text> = {}\ntop : Maybe<Text> = first(empty)\nshown : _ = top ?? \"nobody\"\nshow_msg(shown)\n";
    assert_eq!(shows(from_result), ["nobody"]);
    let recursive = "proc count<?Item: any.type>(items : List<?Item>, n : Int) -> Int\n    if n eq 0\n        return items.len\n    else\n        return count(items, n - 1)\n    end\nend\nc : _ = count({\"a\"}, 3)\nshow_msg(\"{c}\")\n";
    assert_eq!(shows(recursive), ["1"]);
    // Maths on a type parameter with no requirement is refused (D166).
    let maths = "proc both<?Item: any.type>(a : ?Item, b : ?Item) -> ?Item\n    return a + b\nend\nx : _ = both(1, 2)\nshow_msg(\"{x}\")\n";
    let refused = refusal(maths);
    assert!(refused.contains("`?Item` has no requirement that allows `+`"), "{refused}");
    let unused = "proc keep<?Item: any.type, ?Other: any.type>(a : ?Item) -> ?Item\n    return a\nend\nx : _ = keep(1)\nshow_msg(\"{x}\")\n";
    assert!(refusal(unused).contains("`?Other` isn't in `keep`'s parameters or result"), "{}", refusal(unused));
    let outside = "x : ?Item = 3\nshow_msg(\"{x}\")\n";
    assert!(refusal(outside).contains("`?Item` isn't one of this procedure's type parameters"), "{}", refusal(outside));
    let twice = "proc keep<?Item: any.type, ?Item: any.type>(a : ?Item) -> ?Item\n    return a\nend\nx : _ = keep(1)\nshow_msg(\"{x}\")\n";
    assert!(refusal(twice).contains("two type parameters are named `?Item`"), "{}", refusal(twice));
    let growing = "proc grow<?Item: any.type>(a : ?Item, n : Int) -> Int\n    if n eq 0\n        return 0\n    else\n        return grow({a}, n - 1)\n    end\nend\ng : _ = grow(1, 20000)\nshow_msg(\"{g}\")\n";
    assert!(refusal(growing).contains("nested more than 100 deep"), "{}", refusal(growing));
}

// trace: D161. A host's call to a generic procedure stops as not designed yet; its instances keep every value's
// holders right.
#[test]
fn d161_a_host_calls_no_generic_procedure_and_instances_keep_their_counts() {
    let source = "proc pair<?Item: any.type>(a : ?Item) -> List<?Item>\n    return {a, a}\nend\nproc names -> Int\n    both : _ = pair(\"Bo\")\n    return both.len\nend\n";
    let doors = Doors::new();
    let Ok(mut script) = Script::load("generic.wax", source, &doors, LIMITS) else {
        panic!("the script didn't load");
    };
    let called = script.call_values("pair", &[wax::Argument { label: None, value: wax::Value::Int(1) }]);
    assert!(
        matches!(&called, Err(Error::Refused(messages)) if messages.text().contains("a generic procedure")),
        "{called:?}"
    );
    assert!(matches!(script.call_values("names", &[]), Ok(wax::Called::Finished(wax::Value::Int(2)))));
    assert_eq!(script.audit(), Ok(()));
}

// trace: D164. Methods: `proc`s inside a record or `one_of`, called only with a dot, two types sharing a name.
#[test]
fn d164_methods_are_procs_inside_their_type_called_with_a_dot() {
    let script = "record Enemy\n    name : Text\n    hp : Int\n\n    proc is_alive(enemy : Enemy) -> Bool\n        return enemy.hp > 0\n    end\n\n    proc hurt(enemy : Enemy, by : Int) -> Enemy\n        return Enemy{name: enemy.name, hp: enemy.hp - by}\n    end\n\n    proc size(enemy : Enemy) -> Int\n        return enemy.hp div.floor 10\n    end\nend\n\none_of Tree\n    leaf\n    node{left : Tree, right : Tree}\n\n    proc size(of : Tree) -> Int\n        match of\n            case leaf\n                return 1\n            case node{left, right}\n                return 1 + (left |> size) + (right |> size);\n        end\n    end\nend\n\ngoblin : _ = Enemy{name: \"Goblin\", hp: 30}\nforest : _ = Tree.node{left: Tree.leaf, right: Tree.leaf}\na : _ = goblin |> hurt(30) |> is_alive;\nb : _ = Enemy{name: \"Ghost\", hp: 50} |> size\nc : _ = forest |> size\nshow_msg(\"{a} {b} {c}\")\n";
    assert_eq!(shows(script), ["false 5 3"]);
    let plain = "record Enemy\n    hp : Int\n\n    proc twice(enemy : Enemy) -> Int\n        return enemy.hp * 2\n    end\nend\ng : _ = Enemy{hp: 4}\nx : _ = twice(g)\nshow_msg(\"{x}\")\n";
    assert!(
        refusal(plain).contains("`x : _ = g |> twice`") && refusal(plain).contains("a method is called with `|>`"),
        "{}",
        refusal(plain)
    );
    let wrong_first = "record Enemy\n    hp : Int\n\n    proc hp_of(x : Int) -> Int\n        return x\n    end\nend\n";
    assert!(refusal(wrong_first).contains("isn't a value of `Enemy`"), "{}", refusal(wrong_first));
    let twice = "record Enemy\n    hp : Int\n\n    proc size(e : Enemy) -> Int\n        return e.hp\n    end\n\n    proc size(e : Enemy) -> Int\n        return e.hp\n    end\nend\n";
    assert!(refusal(twice).contains("`Enemy` has two methods named `size`"), "{}", refusal(twice));
    let late = "record Enemy\n    hp : Int\n\n    proc size(e : Enemy) -> Int\n        return e.hp\n    end\n    name : Text\nend\n";
    assert!(refusal(late).contains("a field comes after a method"), "{}", refusal(late));
    let source = "record Enemy\n    hp : Int\n\n    proc size(e : Enemy) -> Int\n        return e.hp\n    end\nend\n";
    let Ok(mut loaded) = Script::load("methods.wax", source, &Doors::new(), LIMITS) else {
        panic!("the script didn't load");
    };
    // trace: D226. A host calls a method by its type and name, the value first.
    let called = loaded.call_values(
        "Enemy.size",
        &[wax::Argument { label: None, value: wax::Value::Record(vec![wax::Value::Int(9)]) }],
    );
    assert!(matches!(&called, Ok(Called::Finished(wax::Value::Int(9)))), "{called:?}");
}

// trace: D165. A method whose first parameter is `mut` changes the mutable variable it's called on, and only that.
#[test]
fn d165_a_mut_first_parameter_changes_the_variable_it_is_called_on() {
    let kept = "record Spot\n    x : Int\n    y : Int\n\n    proc nudge(mut spot : Spot, by : Int)\n        spot.x = _ + by\n        if spot.x > 10\n            return\n        else\n            spot.y = _ + 1\n        end\n    end\nend\n\nmut here : _ = Spot{x: 1, y: 1}\nhere |> nudge(5)\nhere |> nudge(5)\nshow_msg(\"{here.x} {here.y}\")\nkept : _ = here\nhere |> nudge(1)\nshow_msg(\"{here.x} {kept.x}\")\n";
    assert_eq!(shows(kept), ["11 2", "12 11"]);
    let top_level = "record Bag\n    items : List<Text>\n\n    proc put(mut bag : Bag, item : Text)\n        bag.items |> add(item)\n    end\nend\n\nmut bag1 : _ = Bag{items: {}}\nproc fill\n    bag1 |> put(\"a\")\n    bag1 |> put(\"b\")\nend\nfill()\nkept : _ = bag1\nbag1 |> put(\"c\")\nshow_msg(\"{bag1.items} {kept.items}\")\n";
    assert_eq!(shows(top_level), ["{\"a\", \"b\", \"c\"} {\"a\", \"b\"}"]);
    let immutable = "record Spot\n    x : Int\n\n    proc nudge(mut spot : Spot)\n        spot.x = 2\n    end\nend\nhere : _ = Spot{x: 1}\nhere |> nudge\nshow_msg(\"{here.x}\")\n";
    assert!(refusal(immutable).contains("`mut here : _ = Spot{x: 1}`"), "{}", refusal(immutable));
    let unchanged = "record Spot\n    x : Int\n\n    proc nudge(mut spot : Spot)\n        show_msg(\"{spot.x}\")\n    end\nend\nmut here : _ = Spot{x: 1}\nhere |> nudge\n";
    assert!(refusal(unchanged).contains("proc nudge(spot : Spot)"), "{}", refusal(unchanged));
    let reaching = "record Bag\n    items : List<Text>\n\n    proc put(mut bag : Bag, item : Text)\n        bag.items |> add(item)\n        peek()\n    end\nend\n\nmut bag1 : _ = Bag{items: {}}\nproc peek\n    show_msg(\"{bag1.items}\")\nend\nbag1 |> put(\"a\")\n";
    assert!(refusal(reaching).contains("`put` reaches `bag1` itself"), "{}", refusal(reaching));
    // trace: D225. Any procedure's parameter can be `mut`.
    let elsewhere = "proc bump(mut n : Int)\n    n = n + 1\nend\nmut x : _ = 1\nbump(x)\nshow_msg(\"{x}\")\n";
    assert_eq!(shows(elsewhere), ["2"]);
}

// trace: D166, D167. Requirements: none lets any type in, to be kept, passed, compared and shown; `Number` adds maths
// and ordering, checked at each call; ones listing methods, and meeting them, wait on how they're written.
#[test]
fn d166_d167_requirements_on_type_parameters() {
    let script = "proc spread<?Item: Number>(a : ?Item, b : ?Item) -> ?Item\n    return max(a, b) - min(a, b) + abs(a - a)\nend\nproc same<?Item: any.type>(a : ?Item, b : ?Item) -> Bool\n    show_msg(\"{a}\")\n    return a eq b\nend\nx : _ = spread(3, 9)\ny : _ = spread(2.5, 4.5)\nbig : HugeInt = 10\nz : _ = spread(big, big)\nw : _ = same({1}, {1})\nshow_msg(\"{x} {y} {z} {w}\")\n";
    assert_eq!(shows(script), ["{1}", "6 2.0 0 true"]);
    let text = "proc spread<?Item: Number>(a : ?Item, b : ?Item) -> ?Item\n    return max(a, b)\nend\nx : _ = spread(\"a\", \"b\")\nshow_msg(x)\n";
    assert!(refusal(text).contains("must be a `Number`, but this call fills it in with `Text`"), "{}", refusal(text));
    let unit = "proc spread<?Item: Number>(a : ?Item, b : ?Item) -> ?Item\n    return max(a, b)\nend\nx : _ = spread(2 secs, 3 secs)\nshow_msg(\"{x}\")\n";
    assert!(refusal(unit).contains("must be a `Number`"), "{}", refusal(unit));
    let unknown =
        "proc best<?Item: Scored>(a : ?Item) -> ?Item\n    return a\nend\nx : _ = best(1)\nshow_msg(\"{x}\")\n";
    assert!(refusal(unknown).contains("there's no requirement named `Scored`"), "{}", refusal(unknown));
}

// trace: D168. A requirement lists methods' first lines, `?Self` the type meeting it; a type meets it by saying so
// and having each, the same; a generic calls them on its type parameter's values.
#[test]
fn d168_requirements_list_methods_a_type_meeting_them_has() {
    let head = "requirement Scored\n    proc score(item : ?Self) -> Int\nend\n\n";
    let best = "proc best<?Thing: Scored>(things : List<?Thing>) -> Int\n    mut top : _ = 0\n    for_each thing in things\n        top = max(_, thing |> score)\n    end\n    return top\nend\n";
    let player = "record Player\n    meets {Scored}\n    kills : Int\n\n    proc score(p : Player) -> Int\n        return p.kills * 10\n    end\nend\n\n";
    let script =
        format!("{head}{player}{best}a : _ = best({{Player{{kills: 3}}, Player{{kills: 5}}}})\nshow_msg(\"{{a}}\")\n");
    assert_eq!(shows(&script), ["50"]);
    let missing = format!("{head}record Player\n    meets {{Scored}}\n    kills : Int\nend\n");
    assert!(refusal(&missing).contains("`Player` meets `Scored`, but has no method `score`"), "{}", refusal(&missing));
    let differs = format!(
        "{head}record Player\n    meets {{Scored}}\n    kills : Int\n\n    proc score(p : Player) -> Float\n        return 1.0\n    end\nend\n"
    );
    assert!(refusal(&differs).contains("it gives `Float`, not `Int`"), "{}", refusal(&differs));
    let unmet = format!(
        "{head}{best}record Rock\n    weight : Int\n\n    proc score(r : Rock) -> Int\n        return r.weight\n    end\nend\na : _ = best({{Rock{{weight: 3}}}})\nshow_msg(\"{{a}}\")\n"
    );
    assert!(
        refusal(&unmet).contains("must meet `Scored`, but this call fills it in with `Rock`"),
        "{}",
        refusal(&unmet)
    );
}

// trace: D172. `for` counts, with `range`'s words and no brackets; `for_each` goes through items.
#[test]
fn d172_for_counts_and_for_each_goes_through_items() {
    let counting = "mut total : _ = 0\nfor round from 1 to 3\n    total = _ + round\nend\nfor n from 10 to 0 step_by -5\n    show_msg(\"{n}\")\nend\nfor unused i from 0 before 0\n    show_msg(\"never\")\nend\nshow_msg(\"{total}\")\n";
    assert_eq!(shows(counting), ["10", "5", "0", "6"]);
    // A bare `to` on a `for` line ends the first number; measuring there is bracketed.
    let names = "size : _ = 2\nfor i from size to size + 1\n    show_msg(\"{i}\")\nend\n";
    assert_eq!(shows(names), ["2", "3"]);
    let through = "mut total : _ = 0\nfor_each i in range(from: 1, to: 3, step_by: 2)\n    total = _ + i\nend\nshow_msg(\"{total}\")\n";
    let refused = refusal(through);
    assert!(refused.contains("`for` counts from one number to another"), "{refused}");
    assert!(refused.contains("for i from 1 to 3 step_by 2"), "{refused}");
    assert!(!refused.contains("never"), "only the loop's first line is refused: {refused}");
    let python = "names = {\"a\"}\nfor n in names\n    show_msg(n)\nend\n";
    assert!(refusal(python).contains("for_each n in names"), "{}", refusal(python));
    let zero = "for i from 1 to 3 step_by 0\n    show_msg(\"{i}\")\nend\n";
    assert!(refusal(zero).contains("this `for` counts by 0"), "{}", refusal(zero));
    let away = "for i from 5 to 3\n    show_msg(\"{i}\")\nend\n";
    assert!(refusal(away).contains("counts by 1 from 5, away from its end, 3"), "{}", refusal(away));
    let unseen = "n : _ = 0\nfor i from 1 to n\n    show_msg(\"{i}\")\nend\n";
    assert!(refusal(unseen).contains("check failed"), "{}", refusal(unseen));
    let unused = "for i from 1 to 2\n    show_msg(\"x\")\nend\n";
    assert!(refusal(unused).contains("as `for unused i`"), "{}", refusal(unused));
    assert_eq!(shows("for unused i from 1 to 2\n    show_msg(\"x\")\nend\n"), ["x", "x"]);
    let changed = "for i from 1 to 2\n    i = 5\nend\n";
    assert!(refusal(changed).contains("`i` can't be given a new value"), "{}", refusal(changed));
}

/// A list made by a generic call that nothing has said the item type of yet, changed at a place before a later line
/// says it (D5, D62, D161).
const LATER_LINE: &str = "proc empty<?T: any.type> -> List<?T>\n    items : List<?T> = {}\n    return items\nend\n\nrecord Spot\n    hits : Int\nend\n\nmut grid : _ = empty()\ngrid |> add({{1, 2}, {3, 4}})\nmut plane : _ = grid[pos: 1]\nplane[pos: 2][pos: 1] = 9\nshow_msg(\"{plane}\")\nmut spots : _ = empty()\nspots |> add({Spot{hits: 0}})\nmut row : _ = spots[pos: 1]\nrow[pos: 1].hits = 5\nshow_msg(\"{row}\")\n\nproc marked(n : Int) -> List<Int>\n    mut lists : _ = empty()\n    lists |> add({0, 0, 0})\n    mut marks : _ = lists[pos: 1]\n    marks[offset: n] = 1\n    return marks\nend\n";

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
    let Ok(mut script) = Script::load("later.wax", LATER_LINE, &doors, LIMITS) else { panic!("didn't load") };
    let called = script.call::<Vec<i64>>("marked", (1,));
    assert!(matches!(called, Ok(wax::Called::Finished(ref marks)) if marks == &[0, 1, 0]), "{called:?}");
    let Ok(bytes) = wax::build(&[("later.wax", LATER_LINE)], &doors) else { panic!("didn't build") };
    let Ok(mut compiled) = Script::load_compiled(&bytes, "later.wax", &doors, LIMITS) else { panic!("didn't load") };
    let called = compiled.call::<Vec<i64>>("marked", (2,));
    assert!(matches!(called, Ok(wax::Called::Finished(ref marks)) if marks == &[0, 0, 1]), "{called:?}");
    // What the later line says is held to the same rules as a type known on the change's own line.
    let empty = "proc empty<?T: any.type> -> List<?T>\n    items : List<?T> = {}\n    return items\nend\n\n";
    let text = format!(
        "{empty}mut words : _ = empty()\nmut word : _ = words[pos: 1]\nword[pos: 1] = \"x\"\nwords |> add(\"ab\")\nshow_msg(word)\n"
    );
    assert!(refusal(&text).contains("`word` is `Text`, which has no items to change"), "{}", refusal(&text));
    let deeper = format!(
        "{empty}mut words : _ = empty()\nwords |> add(\"ab\")\nmut word : _ = words[pos: 1]\nword[pos: 1][pos: 1] = 2\nshow_msg(\"{{word}}\")\n"
    );
    assert!(refusal(&deeper).contains("this is `Text`, which has no items"), "{}", refusal(&deeper));
    let unsettled =
        format!("{empty}grid : _ = empty()\nmut cell : _ = grid[pos: 1]\ncell[pos: 1] = 3\nshow_msg(\"{{cell}}\")\n");
    assert!(refusal(&unsettled).contains("this value's type can't be worked out"), "{}", refusal(&unsettled));
}

// trace: D179
#[test]
fn d179_a_bare_path_is_refused_with_underscore_as_the_fix() {
    let script = format!("{LOADERS}{GROUP}a : _ = load_level(\"x\") ?? ::start_over\nshow_msg(\"{{a}}\")\n");
    let refused = refusal(&script);
    assert!(refused.contains("something always stands on its left"), "{refused}");
    assert!(refused.contains("a : _ = load_level(\"x\") ?? _::start_over"), "{refused}");
    let member = GROUP.replace("    _::give_up", "    ::give_up");
    let refused = refusal(&format!("{LOADERS}{member}a = 1\nshow_msg(\"{{a}}\")\n"));
    assert!(refused.contains("    _::give_up"), "{refused}");
    let unit = "group.unit money\n    ::cents base\nend\nx : _ = 1 cents\nshow_msg(\"{x}\")\n";
    assert!(refusal(unit).contains("    _::cents base"), "{}", refusal(unit));
}

// trace: D180
#[test]
fn d180_a_statement_holding_a_slide_ends_with_a_semicolon() {
    let doubled = "proc doubled(n : Int) -> Int\n    return n * 2\nend\n\n";
    assert_eq!(
        shows(&format!("{doubled}x : _ = 3\n    |> doubled\n    |> doubled\n    |> doubled;\nshow_msg(\"{{x}}\")\n")),
        ["24"]
    );
    // trace: D233. Two or more `|>` end with `;`; one needs none.
    let missing = refusal(&format!("{doubled}x : _ = 3 |> doubled |> doubled |> doubled\nshow_msg(\"{{x}}\")\n"));
    assert!(missing.contains("`x : _ = 3 |> doubled |> doubled |> doubled;`"), "{missing}");
    let split = refusal(&format!(
        "{doubled}x : _ = 3\n    |> doubled\n    |> doubled\n    |> doubled\ny : _ = 1\nshow_msg(\"{{x}} {{y}}\")\n"
    ));
    assert!(split.contains("`    |> doubled;`"), "{split}");
    let plain = refusal("x : _ = 3;\nshow_msg(\"{x}\")\n");
    assert!(
        plain.contains("`x : _ = 3`") && plain.contains("a `;` marks where one with two or more `|>` ends"),
        "{plain}"
    );
    let single = "record Bag\n    n : Int\n\n    proc count(bag : Bag) -> Int\n        return bag.n\n    end\nend\n\nbag : _ = Bag{n: 2}\nc : _ = bag |> count;\nshow_msg(\"{c}\")\n";
    assert!(refusal(single).contains("`c : _ = bag |> count`"), "{}", refusal(single));
    let two =
        refusal(&format!("{doubled}x : _ = 3 |> doubled |> doubled |> doubled; y : _ = 2\nshow_msg(\"{{x}}\")\n"));
    assert!(two.contains("two statements never share a line"), "{two}");
}

// trace: D182
#[test]
fn d182_a_handler_that_can_jump_is_marked_with_a_caret() {
    let with = |line: &str| format!("{LOADERS}{GROUP}{line}\nshow_msg(\"{{a}}\")\n");
    let star = refusal(&with(
        "proc give\n    a : _ = load_level(\"x\") ?? level_failed::*give_up\n    show_msg(\"{a}\")\nend\n\na : _ = 1",
    ));
    assert!(star.contains("?? level_failed::^give_up`"), "{star}");
    // A message names the handler as the script wrote it, with its group or with `_` (D179).
    let named = refusal(&with("a : _ = load_level(\"x\") ?? level_failed::give_up"));
    assert!(
        named.contains(
            "`level_failed::give_up` can `return`, `break` or `fail`, so it's marked `level_failed::^give_up`"
        ),
        "{named}"
    );
    let power = refusal("x : _ = 2 ^ 3\nshow_msg(\"{x}\")\n");
    assert!(power.contains("a power is written `**`"), "{power}");
}

// trace: D181
#[test]
fn d181_a_split_slide_holds_comment_lines_but_not_blank_ones() {
    let doubled = "proc doubled(n : Int) -> Int\n    return n * 2\nend\n\n";
    let commented = format!(
        "{doubled}x : _ = 3\n    |> doubled\n    // twice more\n    // and once again\n    |> doubled\n    |> doubled;\nshow_msg(\"{{x}}\")\n"
    );
    assert_eq!(shows(&commented), ["24"]);
    let blank = refusal(&format!(
        "{doubled}x : _ = 3\n    |> doubled\n\n    |> doubled\n    |> doubled;\nshow_msg(\"{{x}}\")\n"
    ));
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
            Script::load_plainly("sum.wax", source, &doors, limits)
        } else {
            Script::load("sum.wax", source, &doors, limits)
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
    let sum = "values : List<Float> = {0.5, 1.5, 2.0}\nmut total : _ = 0.0\nfor_each value in values\n    total = total + value\nend\nshow_msg(\"{total}\")\n";
    let (fast, plain) = both_ways(sum, 1_000);
    assert_eq!(fast, "4.0");
    assert_eq!(fast, plain);
    let overflow = "big : _ = 10.0 ** 308.0\nvalues : List<Float> = {1.0, big, big, 2.0}\nmut total : _ = 0.0\nfor_each value in values\n    total = total + value\nend\nshow_msg(\"{total}\")\n";
    let (fast, plain) = both_ways(overflow, 1_000);
    assert!(fast.contains("line 5") && fast.contains("isn't a real number"), "{fast}");
    assert_eq!(fast, plain);
    // Out of steps partway through the list, at the same pass either way.
    let long = "mut values : List<Float> = {}\nfor i from 1 to 50\n    values |> add(0.5)\nend\nmut total : _ = 0.0\nfor_each value in values\n    total = total + value\nend\nshow_msg(\"{total}\")\n";
    for steps in [60, 75, 99, 100, 101, 102] {
        let (fast, plain) = both_ways(long, steps);
        assert_eq!(fast, plain, "with {steps} steps");
    }
}

// trace: D14, D15. A list written as an empty `[]` that later holds lists frees them with itself, and frees an item
// it replaces: built and dropped 100 times, or replaced 20,000 times, it stays far inside a 1 MB cap.
#[test]
fn d14_an_empty_list_frees_the_lists_it_comes_to_hold() {
    let built = "proc grid -> List<List<Int>>\n    mut cells : List<List<Int>> = {}\n    for unused cell from 1 to 1000\n        cells |> add({})\n    end\n    for i from 1 to 1000\n        cells[pos: i] |> add(i)\n    end\n    return cells\nend\nmut total : _ = 0\nfor unused round from 1 to 100\n    cells : _ = grid()\n    total = total + cells.len\nend\nshow_msg(\"{total}\")\n";
    let (fast, plain) = both_ways(built, 10_000_000);
    assert_eq!(fast, "100000");
    assert_eq!(fast, plain);
    let replaced = "mut cells : List<List<Int>> = {}\ncells |> add({0})\nfor i from 1 to 20000\n    cells[pos: 1] = {i, i}\nend\nshow_msg(\"{cells.len}\")\n";
    let (fast, plain) = both_ways(replaced, 10_000_000);
    assert_eq!(fast, "1");
    assert_eq!(fast, plain);
}

// trace: D95, D14. `eq` and `not_eq` against a case with nothing inside, on either side, give what the general
// comparison gives, and a script runs out of steps at the same place either way.
#[test]
fn d95_comparing_with_a_case_that_carries_nothing_counts_as_the_general_comparison() {
    let cases = "one_of State\n    healthy\n    sick{days : Int}\n    dead\nend\nmut states : List<State> = {}\nfor i from 1 to 30\n    if i rem.floor 3 eq 0\n        states |> add(State.healthy)\n    elif i rem.floor 3 eq 1\n        states |> add(State.sick{days: i})\n    else\n        states |> add(State.dead)\n    end\nend\nmut well : _ = 0\nmut alive : _ = 0\nmut sick : _ = 0\nfor_each state in states\n    if state eq State.healthy\n        well = well + 1\n    end\n    if State.dead not_eq state\n        alive = alive + 1\n    end\n    if state eq State.sick{days: 4}\n        sick = sick + 1\n    end\nend\nshow_msg(\"{well} {alive} {sick}\")\n";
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

// trace: D209, D179. Making a name writes its type, or `_` for the type assumed from the value, in whole or in part;
// a plain `=` only changes a name that exists.
#[test]
fn d209_making_a_name_writes_its_type_or_underscore() {
    let made = "mut tries : _ = 0\ntries = _ + 1\nbest : List<_> = {3, 12, 7}\nshow_msg(\"{tries} {best.len}\")\n";
    assert_eq!(shows(made), ["1 3"]);
    let plain = refusal("tries = 1\nshow_msg(\"{tries}\")\n");
    assert!(plain.contains("`tries : _ = 1`") && plain.contains("changes a mutable variable"), "{plain}");
    assert!(!plain.contains("there's no variable"), "{plain}");
    let untyped = refusal("mut hp = 10\nhp = _ - 1\nshow_msg(\"{hp}\")\n");
    assert!(untyped.contains("`mut hp : _ = 10`"), "{untyped}");
    let misplaced = refusal("proc twice(n : _) -> Int\n    return n * 2\nend\nshow_msg(\"{twice(2)}\")\n");
    assert!(misplaced.contains("`_` stands for a type only where a name is made"), "{misplaced}");
    let again = refusal("hp : _ = 1\nhp : _ = 2\nshow_msg(\"{hp}\")\n");
    assert!(again.contains("`hp` already exists"), "{again}");
}

// trace: D208. A `\\` note after a line that makes a name gives its type, and is checked.
#[test]
fn d208_a_type_note_gives_the_name_type_and_is_checked() {
    assert_eq!(shows("hp : _ = 10 \\\\ Int\nshow_msg(\"{hp}\")\n"), ["10"]);
    let stale = refusal("hp : _ = 10.0 \\\\ Int\nshow_msg(\"{hp}\")\n");
    assert!(stale.contains("`hp : _ = 10.0 \\\\ Float`"), "{stale}");
    let worked_out = "empty : List<_> = {}\nmut later : List<_> = {} \\\\ List<Text>\nlater |> add(\"a\")\nshow_msg(\"{empty.len} {later}\")\n";
    assert!(refusal(worked_out).contains("leaves out what it holds"), "{}", refusal(worked_out));
    let on_a_change = refusal("mut hp : _ = 1\nhp = 2 \\\\ Int\nshow_msg(\"{hp}\")\n");
    assert!(on_a_change.contains("after a line that makes a name"), "{on_a_change}");
}

// trace: D218, D219, D220, D221. Units to be filled in: limited to a group at each call, a span with its point
// written `?U.point`, never a rate, and measured in a named unit only where the group is known.
#[test]
fn d218_to_d221_units_to_be_filled_in() {
    let cooldown = "proc cooldown<?U: time>(left : Float[unit: ?U], dt : Float[unit: ?U]) -> Float[unit: ?U]\n    return left - dt\nend\n";
    assert_eq!(shows(&format!("{cooldown}x : _ = cooldown(2.0 secs, 500.0 ms)\nshow_msg(\"{{x}}\")\n")).len(), 1);
    let outside = refusal(&format!("{cooldown}x : _ = cooldown(2.0 px, 1.0 px)\nshow_msg(\"{{x}}\")\n"));
    assert!(
        outside.contains("`cooldown`'s `?U` must be a unit of `time`, but this call fills it in with `px`"),
        "{outside}"
    );
    let midpoint = "proc midpoint<?Dist: distance>(a : Float[unit: ?Dist.point], b : Float[unit: ?Dist.point]) -> Float[unit: ?Dist.point]\n    return a + (b - a) / 2.0\nend\nm : _ = midpoint(2.0 px.point, 6.0 px.point)\nshow_msg(\"{m}\")\n";
    assert_eq!(shows(midpoint), ["4.0 px.point"]);
    let biggest = "proc biggest<?U: any.unit>(a : Float[unit: ?U], b : Float[unit: ?U]) -> Float[unit: ?U]\n    if a > b\n        return a\n    else\n        return b\n    end\nend\n";
    let point = refusal(&format!("{biggest}x : _ = biggest(2.0 px.point, 3.0 px.point)\nshow_msg(\"{{x}}\")\n"));
    assert!(point.contains("a point, but a unit to be filled in here is a span"), "{point}");
    let rate = refusal(&format!("{biggest}x : _ = biggest(2.0 px per secs, 3.0 px per secs)\nshow_msg(\"{{x}}\")\n"));
    assert!(rate.contains("a rate, but a unit to be filled in here is one unit"), "{rate}");
    let any = refusal(
        "proc shown<?U: any.unit>(left : Float[unit: ?U])\n    show_msg(\"{left to secs}\")\nend\nshown(2.0 secs)\n",
    );
    assert!(any.contains("a value in `?U` isn't measured in `secs`") && any.contains("takes any unit"), "{any}");
    let other_group =
        refusal("proc shown<?U: time>(left : Float[unit: ?U])\n    show_msg(\"{left to px}\")\nend\nshown(2.0 secs)\n");
    assert!(other_group.contains("`?U` is a unit of `time`"), "{other_group}");
    let bare = refusal("proc biggest<?U>(a : Float[unit: ?U]) -> Float[unit: ?U]\n    return a\nend\n");
    assert!(bare.contains("proc biggest<?U: any.unit>(a : Float[unit: ?U]) -> Float[unit: ?U]"), "{bare}");
    let as_type = refusal("proc odd<?U: any.unit>(a : ?U)\n    show_msg(\"x\")\nend\n");
    assert!(as_type.contains("`?U` stands for a unit"), "{as_type}");
    let as_unit = refusal("proc odd<?Item: any.type>(a : Float[unit: ?Item])\n    show_msg(\"x\")\nend\n");
    assert!(as_unit.contains("`?Item` stands for a type, so it can't be a unit"), "{as_unit}");
}

// trace: D222. Generic records and `one_of`s: their types worked out from their values or written, a requirement
// checked where one is made, one holding itself, one over a unit with a method, compared and kept in a list.
#[test]
fn d222_generic_records_and_one_ofs() {
    let tree = "one_of Tree<?T: any.type>\n    leaf\n    node{left : Tree<?T>, value : ?T, right : Tree<?T>}\n\n    proc size(tree : Tree<?T>) -> Int\n        match tree\n            case leaf\n                return 0\n            case node{left, right}\n                return 1 + (left |> size) + (right |> size);\n        end\n    end\nend\n";
    let pair = "record Pair<?A: any.type, ?B: any.type>\n    first : ?A\n    second : ?B\nend\n";
    let uses = "small : _ = Tree.node{left: Tree.leaf, value: \"x\", right: Tree.node{left: Tree.leaf, value: \"y\", right: Tree.leaf}}\nn : _ = small |> size\npairs : List<Pair<Int, Text>> = {Pair{first: 1, second: \"a\"}, Pair{first: 2, second: \"b\"}}\nsame : _ = (pairs[pos: 1]) eq Pair{first: 1, second: \"a\"}\nshow_msg(\"{n} {pairs} {same}\")\n";
    assert_eq!(
        shows(&format!("{tree}\n{pair}\n{uses}")),
        ["2 {Pair{first: 1, second: \"a\"}, Pair{first: 2, second: \"b\"}} true"]
    );
    let timer = "record Timer<?U: time>\n    left : Float[unit: ?U]\n\n    proc tick(mut timer : Timer<?U>, dt : Float[unit: ?U])\n        timer.left = _ - dt\n    end\nend\n\nmut t : _ = Timer{left: 2.0 secs}\nt |> tick(0.5 secs)\nshow_msg(\"{t} {t.left}\")\n";
    assert_eq!(shows(timer), ["Timer{left: 1.5 secs} 1.5 secs"]);
    let boxed = "record Box<?N: Number>\n    value : ?N\nend\n\nb : _ = Box{value: \"x\"}\nshow_msg(\"{b.value}\")\n";
    assert!(
        refusal(boxed).contains("`Box`'s `?N` takes `Number`, but the record is filled in with `Text`"),
        "{}",
        refusal(boxed)
    );
    let unsaid = "one_of Result<?Value: any.type>\n    ok{value : ?Value}\n    failed{reason : Text}\nend\n\nlost : _ = Result.failed{reason: \"lost\"}\nshow_msg(\"{lost}\")\n";
    assert!(refusal(unsaid).contains("`lost`'s type can't be worked out"), "{}", refusal(unsaid));
    let counted =
        refusal(&format!("{pair}\nbad : Pair<Int> = Pair{{first: 1, second: 2}}\nshow_msg(\"{{bad.first}}\")\n"));
    assert!(counted.contains("`Pair` takes 2 types in `< >`, as `Pair<Int, Int>`"), "{counted}");
}

// trace: D223, D224, D225. What a `mut` parameter is lent: a mutable variable or a part of one, taken out and put
// back, left as it was when the call fails, never reached otherwise during the call, and never a value made there.
#[test]
fn d223_to_d225_lending() {
    let enemy = "record Enemy\n    name : Text\n    hp : Int\n\n    proc hit_hard(mut enemy : Enemy, amount : Int) ! {too_much}\n        enemy.hp = _ - amount\n        if enemy.hp < 0\n            fail too_much\n        end\n    end\nend\n\n";
    let places = format!(
        "{enemy}mut party : _ = {{Enemy{{name: \"Gob\", hp: 30}}, Enemy{{name: \"Orc\", hp: 50}}}}\nparty[pos: 2] |> hit_hard(60) ?? ignore\nparty[pos: 1] |> hit_hard(10) ?? ignore\nshow_msg(\"{{party}}\")\n"
    );
    assert_eq!(shows(&places), ["{Enemy{name: \"Gob\", hp: 20}, Enemy{name: \"Orc\", hp: 50}}"]);
    let fixed = format!(
        "{enemy}party : _ = {{Enemy{{name: \"Gob\", hp: 30}}}}\nparty[pos: 1] |> hit_hard(1) ?? ignore\nshow_msg(\"{{party}}\")\n"
    );
    assert!(
        refusal(&fixed).contains("`party` can't be given a new value") || refusal(&fixed).contains("mut party"),
        "{}",
        refusal(&fixed)
    );
    let swap = "record Enemy\n    hp : Int\nend\n\nproc swap_hp(mut a : Enemy, mut b : Enemy)\n    old : _ = a.hp\n    a.hp = b.hp\n    b.hp = old\nend\n\nmut goblin : _ = Enemy{hp: 3}\n";
    let twice = refusal(&format!("{swap}swap_hp(goblin, goblin)\nshow_msg(\"{{goblin.hp}}\")\n"));
    assert!(twice.contains("`goblin` is lent to `swap_hp`, so nothing else in this call can reach it"), "{twice}");
    let made = refusal(&format!("{swap}swap_hp(goblin, Enemy{{hp: 4}})\nshow_msg(\"{{goblin.hp}}\")\n"));
    assert!(made.contains("`swap_hp` changes its `b`, so it's given a mutable variable or a part of one"), "{made}");
    let heal = "record Enemy\n    hp : Int\nend\n\nproc heal(mut target : Enemy, potion : Int)\n    target.hp = _ + potion\nend\n\nmut goblin : _ = Enemy{hp: 3}\n";
    let reads = refusal(&format!("{heal}heal(goblin, goblin.hp)\nshow_msg(\"{{goblin.hp}}\")\n"));
    assert!(reads.contains("`goblin` is lent to `heal`, so nothing else in this call can reach it"), "{reads}");
    let reaching = format!(
        "{heal}proc peek -> Int\n    return goblin.hp\nend\nproc heal_more(mut target : Enemy)\n    target.hp = _ + peek()\nend\nheal_more(goblin)\nshow_msg(\"{{goblin.hp}}\")\n"
    );
    assert!(
        refusal(&reaching).contains("`heal_more` reaches `goblin` itself, so it can't be lent it"),
        "{}",
        refusal(&reaching)
    );
}

// trace: D227. A unit never changes which number types mix: an `Int` with a unit goes into a `Float` with one only
// written out, its own unit or another of its group, with the `.0` as the fix.
#[test]
fn d227_an_int_with_a_unit_goes_into_a_float_only_written_out() {
    let pause = "proc pause(time : Float[unit: secs])\n    show_msg(\"{time}\")\nend\n\n";
    let same = refusal(&format!("{pause}pause(2 secs)\n"));
    assert!(same.contains("`pause(2.0 secs)`") && same.contains("don't mix quietly, units or not"), "{same}");
    let other = refusal(&format!("{pause}pause(2000 ms)\n"));
    assert!(other.contains("`pause(2000.0 ms)`"), "{other}");
    assert_eq!(shows(&format!("{pause}pause(2.0 secs)\npause(be.Float(2) * 1.0 secs)\n")), ["2.0 secs", "2.0 secs"]);
}
