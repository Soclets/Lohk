# Getting started with Lohk

Lohk was named Wax until 2026-12-25.

How to run a script, and how to embed Lohk in a Rust program. What Lohk is, and its rules, are in the
[README](../README.md) and the [standard](../standard/README.md).

## Trying it

Lohk needs Rust, at the version [rust-toolchain.toml](../rust-toolchain.toml) names.

Run a script with the test host, which opens `show_msg`, `ask`, `rand` and `wait`, and makes the calls listed in a
`calls.txt` beside the script:

```
cargo run --release -p lohk-command -- run tests/d004_host_calls/program.lohk
```

Check a script without running it:

```
cargo run --release -p lohk-command -- check tests/d004_host_calls/program.lohk
```

Build, lint and test everything, the fuzzer and the comparison with Ralph included:

```
cargo run --release -p lohk-check-all
```

## Using it from a Rust program

```rust
use lohk::{Doors, Limits, Script};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = std::fs::read_to_string("goblin.lohk")?;

    // The doors this script may use: here, only one.
    let mut doors = Doors::new();
    doors.add("show_msg", |text: String| println!("{text}"))?;

    // How many steps one call may take, and how much memory the script may hold.
    let limits = Limits { steps: 1_000_000, memory: 1 << 20 };

    // Loading checks the whole script, then runs its top level.
    let mut goblin = Script::load("goblin.lohk", &source, &doors, limits)?;
    goblin.call::<()>("on_hit", (10,))?;
    Ok(())
}
```

A script can take things out of other files, on its first line:

```
uses {enemies{make_goblin}, mobs{orc{shout}}}
```

Lohk opens no file itself (D11), so the host says where they come from. For a game whose scripts are files in a folder, that's
one line, before loading:

```rust
doors.open_folder("scripts")?;
```

Here `enemies` is `scripts/enemies.lohk` and `orc` is `scripts/mobs/orc.lohk`. A host that keeps its scripts some other way
gives each one's text itself, with `doors.open_files`. A script built into a `.lohkc` file holds every file it uses.

A fuller example, a small game host with records, failures and a door that pauses, is in
[crates/lohk/tests/host.rs](../crates/lohk/tests/host.rs).
