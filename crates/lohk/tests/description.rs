//! A host's description of its doors, a `.d.lohk` file (D189 to D192): written from the doors, it reads back as the
//! same doors, types and unit groups, which is what the language server checks scripts against (D199).

use lohk::{Description, Doors, Lohk, Pause};

/// A person in the world.
#[derive(Lohk, Clone, Debug, PartialEq)]
struct Character {
    name: String,
    hp: i64,
}

#[derive(Lohk, Clone, Debug, PartialEq)]
enum Event {
    Idle,
    Hurt { amount: i64 },
}

#[derive(Lohk, Clone, Copy, Debug)]
enum MoveFailure {
    Blocked,
}

fn game_doors() -> Result<Doors, lohk::Message> {
    let mut doors = Doors::new();
    doors.add_unit_group("money", &[("cents", "base"), ("dollars", "100 cents")])?;
    doors.add_unit_group("weight", &[("grams", "base"), ("kilograms", ""), ("carats", "exactly 0.2 grams")])?;
    doors.add("show_msg", |_text: String| {})?.note("Shows a line of text.")?;
    doors.add("show_msg.same_line", |_text: String| {})?;
    doors.add("rand", |low: i64, _high: i64| low)?.labels(["from", "to"])?;
    doors
        .add("move", |_who: Character, _by: f64| -> Result<(), MoveFailure> { Ok(()) })?
        .units([None, Some("px")])?
        .names(["who", "by"])?
        .labels_after_first(["by"])?
        .note("Moves a character, stopping at walls.\nA wall stops it with `blocked`.")?;
    doors.add("wait", |_seconds: f64| Pause::<()>::new())?.units([Some("secs")])?;
    doors.add("next_event", || Event::Idle)?;
    doors.add("pay", |_amount: i64| {})?.units([Some("cents")])?;
    doors.add_type::<Character>()?;
    Ok(doors)
}

// trace: D189, D190, D191, D192, D195
#[test]
fn d189_to_d192_a_description_writes_every_door_type_and_unit_group_in_lohk() -> Result<(), lohk::Message> {
    let doors = game_doors()?;
    let written = doors.description(&["enemies/*.lohk", "boss.lohk"]);
    let expected = "// Written by the host from its doors each time it builds (D189), so changes made here by hand are lost.\nscripts {\"enemies/*.lohk\", \"boss.lohk\"}\n\n/// A person in the world.\nrecord Character\n    name : Text\n    hp : Int\nend\n\none_of Event\n    idle\n    hurt{amount : Int}\nend\n\ngroup.unit money\n    _::cents base\n    _::dollars = 100 cents\nend\n\ngroup.unit weight\n    _::grams base\n    _::kilograms\n    _::carats = exactly 0.2 grams\nend\n\nkinds.proc show_msg\n    /// Shows a line of text.\n    show_msg(value : Text)\n    end\n    show_msg.same_line(value : Text)\n    end\nend\n\nproc rand(from : Int, to : Int) -> Int\n    labels {from as from, to as to}\nend\n\n/// Moves a character, stopping at walls.\n/// A wall stops it with `blocked`.\nproc move(who : Character, by : BinRat[unit: px]) ! {blocked}\n    labels {by as by}\nend\n\nproc wait(value : BinRat[unit: secs])\n    pauses\nend\n\nproc next_event -> Event\nend\n\nproc pay(value : Int[unit: cents])\nend\n";
    assert_eq!(written, expected);
    Ok(())
}

// trace: D189, D199. Read back, a description is the doors themselves, as a script is checked against them.
#[test]
fn d189_a_description_reads_back_as_the_same_doors_types_and_units() -> Result<(), lohk::Message> {
    let doors = game_doors()?;
    let read = Description::read(&doors.description(&["*.lohk"]))?;
    assert_eq!(read.doors, doors.signatures());
    let mut types = doors.types();
    types.sort_by_key(|host_type| format!("{host_type:?}"));
    let mut read_types = read.types.clone();
    read_types.sort_by_key(|host_type| format!("{host_type:?}"));
    assert_eq!(read_types, types);
    assert_eq!(read.unit_groups, doors.unit_groups());
    assert_eq!(read.scripts, ["*.lohk"]);
    assert!(read.lines.iter().any(|(name, line)| name == "move" && *line == 40));
    Ok(())
}

// trace: D190, D191, D192. What a description holds, and what it doesn't.
#[test]
fn d190_a_description_holds_only_first_lines_types_and_unit_groups() {
    let refused =
        |text: &str| Description::read(text).err().and_then(|message| message.what.clone()).unwrap_or_default();
    assert!(refused("proc show_msg(text : Text)\n").contains("starts with its `scripts { … }` line"));
    assert!(refused("scripts {\"*.lohk\"}\nx = 1\n").contains("only doors, types and unit groups"));
    assert!(
        refused("scripts {\"*.lohk\"}\nproc show_msg(text : Text)\n    show_msg(\"no\")\nend\n")
            .contains("a door has only its description")
    );
    // trace: D213. Every door closes with `end`.
    assert!(refused("scripts {\"*.lohk\"}\nproc hit(amount : Int)\n").contains("no `end`"));
    assert!(refused("scripts {\"*.lohk\"}\nproc hit(who : Goblin)\nend\n").contains("doesn't declare `Goblin`"));
    let Ok(read) = Description::read("scripts {\"enemies/*.lohk\"}\nproc hit(amount : Int)\nend\n") else {
        panic!("a plain description wasn't read")
    };
    assert!(read.covers("enemies/goblin.lohk"));
    assert!(!read.covers("goblin.lohk"));
    assert!(!read.covers("enemies/deep/goblin.lohk"));
}

// trace: D191
#[test]
fn d191_a_description_is_written_to_a_file_ending_in_d_lohk() -> Result<(), lohk::Message> {
    let doors = game_doors()?;
    let folder = std::env::temp_dir().join(format!("lohk-description-{}", std::process::id()));
    std::fs::create_dir_all(&folder).map_err(|error| lohk::Message::internal(error.to_string()))?;
    assert!(doors.write_description(folder.join("game.lohk"), &["*.lohk"]).is_err());
    let path = folder.join("game.d.lohk");
    assert!(doors.write_description(&path, &["*.lohk"]).is_ok());
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(Description::read(&text)?.doors, doors.signatures());
    let _ = std::fs::remove_dir_all(&folder);
    Ok(())
}
