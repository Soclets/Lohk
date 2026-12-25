# Lohk's implementation: progress

Kept by the building session, Wax Ngin1 Claude, for carrying on after a compaction and for answering Tankun. Read this,
`test-status.json` and `git log`. The language was called Wax until 2026-12-25 (D279). How each earlier job went, step by
step, and its draft wordings are in this file's own history, up to 5c68214.

**The one command** for the whole build, lint and test run: `cargo run -q -j 3 --release -p lohk-check-all`. It checks
formatting, lints with warnings as errors, builds, runs the packages' own tests, the fuzzer and the comparison with
Ralph, and every test in `tests/`, from text and from compiled files, and writes `test-status.json`. Push only when its
last line is `everything passed`, or when the only tests failing are ones for what isn't built yet.

**The benchmarks:** `sh bench/run.sh` runs every benchmark on Lohk, Luau, LuaJIT, Node and Python, checks every answer and
writes `bench/RESULTS.md`. `python3 bench/compare.py OLD NEW [ROUNDS] [ONLY]` runs two builds turn about, each a folder with
`lohk-bench` and its `programs/`, and marks what's more than 5% slower (D251). The build from before D254 to D285 is kept in
`target/before-lohk/`; `sh target/now.sh` puts today's in `target/now/`.

## The job of 2026-12-25: Lohk (D254 to D285)

Its prompt is in `design/`. The steps, in order: (1) the name and the new spelling; (2) D257 to D259, D272, D282, D283; (3)
units, D267 and D273 to D275; (4) scripts in several files, D276 to D278, D280, D281; (5) limits on exact numbers, D256, then
D254, measured first; (6) spectral-norm under Luau 0.751 at `-O2` (D264), then all of `bench/run.sh`; (7) a look at x86. Then
the extension packaged and one message to the design session.

**Done:** steps 1 to 7, and the finish is under way.

**What was chosen where the decisions left it open:**

- The crates are `lohk`, `lohk-derive`, `lohk-command`, `lohk-language-server`, `lohk-to-unio`, `lohk-check-all` and `lohk-c`.
- A comment on a line of its own right before a closing bracket is indented like the items, one level deeper than the bracket,
  as one before `end` is.
- A type still written in backticks, or with no ` : ` or `->`, is refused with the line written the new way as the fix
  (`syntax/backticks.rs`). So are `Float`, `HugeInt`, `HugeDecimal`, a type's unit after its limits, and every `.` and `'`
  that should be the other, all of one expression's at once.
- `break name` counts as using the name, so a counter used only there isn't "never used", and one marked `unused` can't be
  named. A handler's own cases see only the loops inside them.
- `handles` lists `as Int` and the other conversions that can fail; `as.floor Int` and `as Text` can't, and are refused there.
- A record's default can't need itself, as a `Node` whose default is a `Node` left to its defaults.
- **Units:** a message shows several units in the order their groups are declared, Lohk's own first, since D275 leaves it open.
  Two of one group meet in the finer over the line and the coarser under it, where nothing is lost, and stay apart where it
  would be. `(4.0 px) ** 2` takes a whole power written out, on any kind of number, since the answer's unit goes by it. A unit
  that's multiplied and divided by in one, as `px times secs per secs`, is refused. A number's unit is made of at most 8.
- `?U` still stands for one unit by itself, as D218 has it, so neither `px per secs` nor `px times px` fills one in.
- A host's unit can be named with one of Lohk's prefixes too, its size left empty: `("kilograms", "")`.
- `_` behind a number's point stops as not designed yet, as D255 leaves it.
- **Scripts in several files (D276 to D281).** The files are one text for the checker, the compiler and a `.lohkc` file, the
  one the host loads first; a `FilePart` says which lines are whose, and `Message::locate_in` turns a line back into its file's.
  `host/files.rs` reads them, finds circles and orders them; `check/files.rs` keeps a table of names for each file, and
  `take_out` copies what's taken into another's. A script with no `uses` line goes the way it always did.
  - The host's door gives a file's text by its folders and name (`open_files`), or reads a folder (`open_folder`); in C,
    `lohk_doors_open_files` and `lohk_doors_open_folder`. With neither, `uses` is refused. It's asked again each time a script
    that uses files is loaded, so a changed file is seen; a `.lohkc` file holds them all and asks for none.
  - The top folder is the one with the script the host loads. `lohk build` of several scripts takes the nearest folder they're
    all in. An editor takes the nearest folder that has every file on the line.
  - The host calls what the file it loads has: what it makes that isn't `priv`, and what it takes out, by the names there.
  - What a file makes is never "never used" for not being read there, unless it's `priv`. A name taken out and not used isn't
    refused, nor is a file used for nothing taken out by a later line.
  - A type's methods come with its values, wherever the value is from. A word brings its narrowings. A unit group, a prefix
    group, a handler group and a requirement are taken out by name like the rest.
  - A script may be in 1,000 files, and a plain value in 64 variables, one made from another; past either it stops as not built
    yet.
  - The fuzzer splits scripts into files, which must do exactly what they did in one.
- **Limits on exact numbers (D256).** One pulled back takes the limit as it's written, so `[min.clamp: 0]` gives `0`, and
  `[min.clamp: 0.00]` gives `0.00`.
- **D254 is in,** measured first: see the table below. An exact number is a `SmallDecimal`, decimal128 as before, while 34
  digits hold what's in front of its point, and past that a whole number of any size (`Decimal::Grown`), rounded to the nearest
  whole one after each operation, a tie to even. It goes back to a small one when it shrinks. `HugeDecimal` is gone: written in a
  script, it's refused with `Decimal` as the fix.
  - Multiplying two 34-digit numbers and raising one to a power now keep every digit in front, so those two rows do more than they
    did. They're as quick as before because they never ask for memory: fixed-size numbers, put where a freed one was.
  - A number written out with more than 34 digits is refused when any of them behind the point wouldn't be kept.
  - A grown number times, or over, one of at most 19 digits is worked out where it is (`Big::scale_in_place`), gone through once up
    and once down, when it surely stays grown: 40,000 years of interest went from 13.7 ms to 4.7, where Python takes 10.9.
  - A divisor's reciprocal is found by multiplying (`reciprocal_of`), not with a 128-bit division, and a power the quick way does
    has a fixed price a round: working out its size first, which the slow way needs, took as long as the power.
- **Work on big numbers is counted right (D14).** A step is 64 units, and a unit is a 32-bit piece gone through. Multiplying and
  dividing counted the square of both lengths together, so a 420-piece number times a 1-piece one paid for 177,000 units where
  the work is 420. Now it's one length times the other.
- **A hole closed (D14):** a tiny exact number to a huge power, as `0.5 ** 1000000000000`, worked out ten to that power just to
  round it away, and froze its host past its step budget: the build from before this job was still at it after 20 seconds. The
  fuzzer now changes exact numbers over and over.
- **Spectral-norm (D264)** goes from 17.5 ms to 14.7. In the published run it takes 15.5 ms where Luau 0.751 at `-O2` takes
  16.9. Numbers written in a sum of whole numbers are added up beforehand, `at offset j` stays "the position less one" and
  folds into the sums it's in, and a sum of two registers a statement has worked out is read where it is. All three hold for
  any script, since a whole number never overflows (D243), and all are in the compiler: no new instruction. `bench/` runs
  `target/luau-0.751/luau -O2`, its hash checked.
- **x86-64.** Dividing by a number written out is now a multiplication by its reciprocal (`Divisor`): on many such processors a
  division takes 40 to 95 cycles. What only a run there can show is in `bench/X86.md`.
- **Loading.** What a plain script never runs in the reader, checker and compiler is marked `#[cold]`, so a first load brings in
  fewer pages of code. Which functions those are was recorded with a debugger, not guessed.
  What a script keeps only for the debugger is in a box of its own, so making a script copies less.

**Speed, before the job and after** (D251, 2026-12-25: both builds turn about, 7 rounds, the "loading" rows 40). "Least" compares
the quickest time of each, "middle" the middle one. Nothing is more than 5% slower by its middle time. The quickest first load in
a new process jumps by up to 12% from run to run, which is why those rows go by the middle: 0.4 to 3.9% over four runs of 40.

| Benchmark | Before | After | Least | Middle |
|---|---|---|---|---|
| fib.normal | 29.80 ms | 29.74 ms | −0.2% | −0.9% |
| fib.purpose | 81.79 ms | 81.24 ms | −0.7% | −0.7% |
| nbody.normal | 50.37 ms | 50.59 ms | +0.4% | +0.5% |
| nbody.purpose | 46.95 ms | 46.26 ms | −1.5% | −0.4% |
| spectral.normal | 17.47 ms | 14.72 ms | −15.7% | −15.7% |
| spectral.purpose | 13.66 ms | 13.61 ms | −0.4% | −0.2% |
| fannkuch.normal | 98.50 ms | 97.35 ms | −1.2% | −0.3% |
| fannkuch.purpose | 75.31 ms | 75.03 ms | −0.4% | +1.6% |
| wordcount.normal | 24.70 ms | 23.88 ms | −3.3% | −4.0% |
| wordcount.purpose | 56.00 ms | 55.98 ms | 0.0% | −0.3% |
| textbuild.normal | 318.38 µs | 317.46 µs | −0.3% | −1.8% |
| textbuild.purpose | 275.46 µs | 275.25 µs | −0.1% | −0.8% |
| trees.normal | 99.70 ms | 98.86 ms | −0.8% | +0.6% |
| trees.purpose | 77.92 ms | 80.29 ms | +3.0% | −0.7% |
| nbody.ceil | 46.52 ms | 46.27 ms | −0.5% | −0.6% |
| factorial.normal | 1.32 ms | 1.33 ms | +0.6% | −0.3% |
| idle.normal | 1.40 ms | 1.42 ms | +1.6% | +1.0% |
| money.normal | 98.36 ms | 67.87 ms | −31.0% | −30.9% |
| savings.normal | 66.28 ms | 53.59 ms | −19.1% | −19.6% |
| money.binrat | 9.59 ms | 8.23 ms | −14.1% | −14.8% |
| pandemic | 1060.46 ms | 1051.57 ms | −0.8% | −0.9% |
| patrol, the same text again | 169 ns | 166 ns | −1.8% | −3.8% |
| patrol, a text of its own | 4.74 µs | 4.95 µs | +4.6% | +3.7% |
| patrol, a compiled file | 537 ns | 551 ns | +2.6% | −0.9% |
| patrol, the same file again | 138 ns | 126 ns | −8.7% | −10.6% |
| patrol, a signed file | 39.23 µs | 39.12 µs | −0.3% | −0.6% |
| patrol, resuming | 19 ns | 19 ns | 0.0% | 0.0% |
| patrol, a call | 41 ns | 41 ns | 0.0% | 0.0% |
| a 10,000-line script | 5.56 ms | 5.57 ms | +0.1% | −0.3% |
| a door call through C | 7 ns | 7 ns | +1.2% | +0.8% |
| decimal add 6 | 35.43 ms | 35.63 ms | +0.6% | +0.2% |
| decimal add 34 | 35.72 ms | 35.61 ms | −0.3% | −0.1% |
| decimal multiply 6 | 18.60 ms | 19.19 ms | +3.2% | +2.5% |
| decimal multiply 34 | 37.00 ms | 33.70 ms | −8.9% | −7.4% |
| decimal divide 6 | 54.96 ms | 50.88 ms | −7.4% | −6.8% |
| decimal divide 34 | 71.07 ms | 59.74 ms | −15.9% | −15.6% |
| decimal power 6 | 76.87 ms | 63.31 ms | −17.6% | −16.4% |
| decimal power 34 | 194.11 ms | 178.76 ms | −7.9% | −8.1% |
| decimal show 6 | 37.25 ms | 36.41 ms | −2.3% | −0.8% |
| decimal show 34 | 66.06 ms | 64.86 ms | −1.8% | −1.6% |
| hugeint add 18 | 7.13 ms | 7.05 ms | −1.1% | +3.9% |
| hugeint add 300 | 72.73 ms | 72.96 ms | +0.3% | +0.2% |
| hugeint add 3000 | 76.80 ms | 76.74 ms | −0.1% | −0.1% |
| hugeint multiply 18 | 69.26 ms | 69.01 ms | −0.4% | −1.2% |
| hugeint multiply 300 | 83.11 ms | 82.17 ms | −1.1% | −1.2% |
| hugeint multiply 3000 | 52.49 ms | 52.40 ms | −0.2% | +0.4% |
| hugeint divide 18 | 119.34 ms | 114.64 ms | −3.9% | −4.6% |
| hugeint divide 300 | 155.76 ms | 156.89 ms | +0.7% | +0.4% |
| hugeint divide 3000 | 127.20 ms | 127.17 ms | 0.0% | +0.1% |
| hugeint power 18 | 21.69 ms | 21.38 ms | −1.4% | −0.8% |
| hugeint power 300 | 39.02 ms | 39.49 ms | +1.2% | −0.3% |
| hugeint power 3000 | 20.64 ms | 20.64 ms | 0.0% | −0.1% |
| hugeint show 18 | 134.62 ms | 134.90 ms | +0.2% | +0.6% |
| hugeint show 300 | 120.42 ms | 120.72 ms | +0.2% | +0.1% |
| hugeint show 3000 | 78.77 ms | 78.81 ms | 0.0% | 0.0% |
| loading fib | 58.21 µs | 58.92 µs | +1.2% | +2.5% |
| loading nbody | 242.29 µs | 245.71 µs | +1.4% | +2.0% |
| loading spectral | 111.54 µs | 118.62 µs | +6.4% | +3.3% |
| loading fannkuch | 117.88 µs | 119.58 µs | +1.4% | +1.1% |
| loading wordcount | 75.62 µs | 78.58 µs | +3.9% | +2.5% |
| loading textbuild | 51.83 µs | 58.21 µs | +12.3% | +3.4% |
| loading trees | 97.17 µs | 96.75 µs | −0.4% | +0.8% |

The `decimal` and `hugeint` rows are one operation over and over on numbers of so many digits. "Loading" is each program's first
load in a new process, most of which is the system bringing in pages of code. `interest.normal` is new, with no time before it:
4.6 ms, where Python takes 11.

## What earlier jobs settled, where the decisions leave it open

- An empty `{}`, `{:}` or `Maybe.none` takes what it holds from its first use, whose line a later mismatch points back at
  (`TypeTable::waiting`). A `mut` name made with `=` gets one fix, picked once every change is known.
- `exactly` is a keyword. `be` stays one, so the old form gets its fix.
- `as` next to `to`, and two `as` in a row, need brackets. Maths after an `as` has one fix, since only one placing makes sense;
  maths before it shows both ways, with no fix (D249).
- `to` on an exact number gives an exact number, dividing as its own `/` does. One unit turns into another by itself only where
  the factor ends in tens. A number written beside an exact one with a unit is exact too, as `price + 0.01 dollars`.
- An exact number turns into a whole one without failing, since any size fits. A whole number past a `BinRat`'s range fails its
  check when it's turned into one. Numbers nothing uses count against the memory cap until they're let go, at most an eighth of
  the room left at a time.
- A message shows code of more than one line on lines of its own, under its sentence.

## How it's built

Packages: `crates/lohk` (the library), `crates/lohk-derive` (`#[derive(Lohk)]`), `crates/lohk-command` (the `lohk` command),
`crates/lohk-c` (the C API, the only one with `unsafe`), `crates/lohk-language-server`, `crates/lohk-to-unio` (the translator),
`crates/lohk-check-all` (the one command), `fuzz/`, `bench/`, `editors/vscode/`, and `tools/commit-check` (the SPARK commit
checker).

Inside the library: `syntax/` (lexer, parser, tree; `backticks.rs` reads the old types, for their fixes), `check/` (types, names,
failures, the checked tree; `files.rs` for scripts in several, `units.rs` for units' maths; `cursor.rs` is what the editor's
suggestions ask), `compile/` (8-byte instructions, the compiler, `.lohkc` files; run `make_instruction_file.py` after changing
`Instruction`), `vm/` (the heap, `Dict`s, the run loop, numbers), `host/` (`Doors`, `Script`, `files.rs`, `.d.lohk` files),
`debug.rs` (the debugger), `big.rs`, `decimal.rs`, `wide.rs` and `maths.rs` (numbers of any size and correctly rounded maths,
written here since every candidate crate uses `unsafe`).

What the VM's speed rests on:

- Registers are bare 64-bit slots and instructions are typed, so nothing checks a type while running (D46).
- **Whole numbers of any size (D243).** A script runs in one loop, with 64-bit slots and an overflow check, until a result doesn't
  fit. That instruction is run again in a second copy of the loop (`run_in::<true>`), whose slots can also say where a bigger
  number is kept (`vm/whole.rs`). A script goes back to the first loop once it holds no big number. Tried and dropped: checking
  every instruction's own result for a big number in one loop, which made `spectral` 6 to 12% slower.
- The heap is a list of values reached by handles, with counted holders, copied only when changed while shared (D15). Kept
  whole numbers past 64 bits aren't counted: unused ones are found by looking through every slot (`Machine::widen`).
- Compare-and-jump, maths with a constant, maths and a call or a return, a field of a list's record, joining text, and two or
  three `BinRat` operations are each one instruction, checked as they would be apart. A list item's number fields, and a `mut`
  record's, are kept in registers through a run of plain statements. A small procedure that only gives back a value is written
  out where it's called. The fuzzer compiles every script a second, plain way, and the two must agree.
- **The run loop is sensitive to its own layout.** Rare or big work goes in functions outside it. When `fib` moves with no
  change to its instructions, compare cycles (`/usr/bin/time -l`) and look for a value read right after its neighbour is
  written on the host's stack.
- **Loading is sensitive to where its code is.** `#[cold]` marks what no benchmark's load runs. `TypeTable::resolve` is asked of
  every type, so it has a quick way out; and a checked expression is 80 bytes, which a new kind mustn't grow.
- A step is one jump taken or one call, plus one per 64 units of bulk work (D14): an item copied, a byte joined, or a 32-bit piece
  of a big number gone through. Memory is counted in Lohk's own sizes (D50).

## Benchmarks

`bench/RESULTS.md` has every number and goal, Luau being 0.751 at `-O2` (D264). Judged Normal against Normal (D58), every goal is
met: faster than Luau's and LuaJIT's interpreters on every program (LuaJIT's loading is for reference, D150), than V8
`--jitless` on `fib` and n-body and within twice on word count and text building, than Python on whole and exact numbers; a
compiled file loads within twice LuaJIT's bytecode's time (D171, D176); 10,000 lines load in about 6 ms of 100.

## The extension

`sh editors/vscode/package.sh all` builds a `.vsix` for Apple and Intel Macs, Windows and Linux. The Intel Mac programs run here
under Rosetta; the Windows and Linux ones are built and linked here and were never run. 0.6.0 is packaged and ready, and isn't
installed: installing one into Tankun's VS Code needs their yes, and so does publishing anything under the new name. The tours are
in `editors/vscode/try/`; `tour.wax` holds Tankun's own trials, in the old syntax, and isn't committed.

## Not designed yet: every stop left in the code

- `_` in the digits behind a number's point (D255)
- maths on a point beyond adding or taking away an amount, and a point multiplied or divided by a unit
- an exact number measured in a unit whose size isn't exact, as `rads`
- a named unit filling in a generic type, as `Timer<secs>`
- a `defaults` line for what a case carries
- a `Dict` key that isn't text, a whole number, or true or false
- a `mut` parameter in a handler, and a handler used inside its own cases
- a `///` before a name made inside a block, and a `\r` that doesn't end a line

## Not built yet

- A host calling a generic procedure with types no call in the script fills it in with (D226).
- More than one part of one variable lent to a call (D225).
- A limit on a name whose type only a later line settles, and a `'field`, `??` or `match` on one before it's settled (D239).
- Giving a paused name a whole number past 64 bits in the debugger, whose new values cross as a host's do (D204).
- A `defaults` line on a door or a host's record in a `.d.lohk` (D210, D282), and a host's call leaving out a parameter whose
  default is past 64 bits.
- Bounds that keep the host safe: 10,000 sets of types for one generic procedure, 65,000 top-level names, registers or
  constants, blocks 48 deep, values 160 deep in one statement, values 256 deep crossing to a host, a unit of more than 8 units,
  a script in more than 1,000 files, and a plain value 64 top-level names deep.

## What Ralph can't compare

Ralph has no floats, lists, `for_each` or dividing yet, so the comparison covers whole-number maths, true and false, text,
comparisons, `if`, `while`, `for`, procedures and comments, in one file. Where a whole number passes 64 bits, Unio's program
stops and Lohk's goes on (D243): those scripts are counted apart, once what Ralph showed up to there is the same.

## Draft wordings of this job

No decision gives these. `{…}` is filled in; what follows a dash is the `why`. Earlier jobs' are in this file's history.

**What a value is called:** a whole number, like `5` (`Int`, any size); a number written with a point, like `1.0` (`BinRat`, IEEE
754 binary64); an exact number, like `exactly 4.99` (`Decimal`, IEEE 754 decimal128), which D254 makes less than the whole truth;
text in quotes, like `"hi"` (`Text`, Unicode 17 in UTF-8); true or false (`Bool`); a list, like `{1, 2, 3}` (`List`).

**Types by name (D262, D265, D266, D254)**
- a type is written by its name, not in backticks (fix) — a type goes by its name, after ` : ` for what a name holds and `->` for
  what comes out, as `proc find(name : Text) -> Int`.
- a type has a ` : ` in front of it (fix) / a procedure's result is written after `->` (fix) — a type stands after ` : ` for what a
  name holds, and after `->` for what comes out, as `proc heal(hp : Int, by : Int) -> Int`.
- a type's unit goes before its limits (fix) — the unit comes first in a number type's `[ ]`, as `BinRat[unit: secs, min: 0]`.
- `{name}` is written with what it holds in `< >`, as `{example}` — a type with more than one thing to fill in labels each one, and
  a type with only one doesn't.
- the type of a number written with a point is called `BinRat` (fix, from `Float`) — `BinRat` is short for binary rational: a
  fraction whose bottom number is a power of two, as 1/2 and 3/4.
- an exact number is any size in front of its point, so there's no `HugeDecimal` (fix) — an exact number (`Decimal`) keeps 34
  digits, and past that grows in front of its point, so they share one type.

**`'` and `.` (D263)**
- a part of a value is read with `'`, not `.` (fix) / `'` reads a part of a value, and what's before it here isn't one (fix) —
  `goblin'hp` is a part of `goblin`; `.` only makes something more exact, as `spawn.boss` is a `spawn`.
- this `'` has no value before it — `'` reads a part of a value, as `goblin'hp`; text goes in double quotes, as `"hi"`.

**Layout (D255, D268 to D271)**
- `_` splits a number into groups of three digits (fix) — the groups are counted leftwards from the number's end or its point, as
  `1_000_000`, so every number is split one way.
- a comma is missing here, between two of what's listed (fix) / this comma comes after the last one (fix) — a comma means another
  one is coming, and no comma means that's the last.
- lines inside a bracket go one level, 4 spaces, deeper than the line that opened it (fix) / a closing bracket on its own line lines
  up with the line that opened it, as `end` does (fix)
- this line carries on a statement, so it's indented {n} spaces, one level deeper than the statement's first line (fix)
- a comment on its own line is indented like the line after it, or one level in before `end`, `elif`, `else` or a closing bracket
  (fix)

**`as`, `handles`, `clamp`, `defaults` and `break` (D257 to D259, D272, D282, D283)**
- `as` leaves a value's unit alone, so no unit goes after it — `as` changes the type of number, `to` takes a unit off, as `left to
  secs`, and multiplying puts one on, as `count * 1 secs`.
- `as` changes only the type, so no limit goes after it — a limit goes on the name the value is given, as `hp[min: 0] = answer as
  Int ?? 0`.
- `{written}` can't fail, so `{group}` has nothing to handle for it — `handles { … }` lists what can fail, as `load_level` and `as
  Int`, whose failures the group's handlers deal with.
- `clamp` can't fit anything between `low: {low}` and `high: {high}` — `low:` has to be at most `high:`, so that some number fits.
- a record starts with its `meets` and `defaults` lines — `meets { … }` comes first where a record has both, then `defaults { … }`,
  then its fields.
- `{field}` has two defaults / `{field}` isn't one of `{name}`'s fields
- the default of `{name}`'s `{field}` needs itself, so it would never end — a default that makes the same record gives that field in
  it.
- no loop around this `break` makes `{name}` — `break name` leaves the loop whose first line makes that name, a `for` or a
  `for_each`; a plain `break` leaves the loop it's in.

**Units (D267, D273 to D275)**
- `sqrt` can't take a value in `{unit}`, which isn't a unit multiplied by itself — the root of an area, as `4.0 px times px`, is a
  length, `2.0 px`; a value measured in its unit with `to` is a plain number, which has a plain root.
- `{unit}` is multiplied and divided by here, so it cancels out — a unit is written with what's left of it, as `px` and not `px
  times secs per secs`.
- `{measured} ** {power}` could raise the unit or the whole number — symbols are maths on values, and a unit is written with words.
  It's one of / (both ways)
- a value with a unit is raised to a whole number written out — the answer's unit goes by the power, as `px` to the power of 2 is
  `px times px`, so it has to be known before the script runs.
- only one unit by itself is a point / this is in `{unit}`, but a unit to be filled in here is one unit by itself
- the prefix `{name}` is made twice, or is one of Lohk's own — each prefix is made once; `micro`, `milli`, `centi`, `kilo`, `mega`,
  `giga`, `kibi`, `mebi` and `gibi` are Lohk's own.
- nothing says how many `{name}` is — a unit says how many of an earlier one it is, as `_::dollars = 100 cents`, unless its name
  does, with a prefix in front of an earlier unit, as `_::kilograms` after `_::grams base`.
- a unit's or a prefix's size is a number written out / can't be 0 — a unit is so many of an earlier one, as `_::dollars = 100
  cents`, and a prefix a number, as `_::dozen = 12`.

**Scripts in several files (D276 to D281)**
- this game hands over no other files, so nothing can be used — the game decides what each name on a `uses` line gives, and this one
  opens no way to other files.
- the game has no file `{path}` — names on a `uses` line count from the top folder, the one with the script the game loads, and a
  file in a folder goes in the folder's `{ }`, as `mobs{goblin{Goblin}}`.
- the file `{path}` can't be read: {why} — a script runs only with every file it uses.
- `{name}` is a file and a folder here, so nothing says which is meant — a file and a folder never have the same name, as
  `mobs.lohk` beside `mobs/`.
- `player` uses `enemies`, which uses `player` again / `{name}` uses itself — a file runs after the files it uses, so one of
  them has to come first.
- nothing says what's taken out of `{name}` / a file's names and a folder's files aren't in one `{ }` — a file on a `uses` line has
  what's taken out of it in `{ }`, as `items{make_sword}`, and a folder its files, as `mobs{goblin{Goblin}}`.
- `uses` goes on a script's first line — the files a script uses run before it, so they're listed before anything else, all in one
  `uses { … }`.
- `{file}` makes nothing named `{name}` — a file's `{ }` on a `uses` line lists what's taken out of it, by the names its top level
  makes.
- `{name}` is `priv` in `{file}`, so only that file can use it — `priv` keeps something in the file that makes it.
- `{name}` is already taken out of `{file}` / `{name}` is made in this file too — two of the same name are told apart by giving one
  another name with `as`, as `items{make as make_item}`.
- `{name}` belongs to `{file}`, so only that file can change it / `{name}` is `{file}`'s `{its name}`, so only that file can
  change it — a file sees what it takes out of another as it is now, and changes it by calling a procedure of the file that
  made it.
- `{name}` is a type, so its name here starts with a capital too / `{name}` isn't a type, so its name here has no capital either — a
  capital always means a type.
- `priv` goes in front of something made here, and this line makes nothing — `priv` keeps a name, a procedure, a type or a group in
  its own file, as `priv mut made <- 0`.
- `priv` goes only in front of what's made at the top level — nothing made inside a block can be taken out of its file anyway.
- in an editor, on the `uses` line: `{file}` is refused, so nothing that uses it runs — `{file}.lohk`, line {n}: {its refusal}
- in a message, a line of another file: line {n} of `{file}.lohk` makes it

**Exact numbers (D254, D256)**
- `{digits}` has more digits than an exact number keeps — an exact number (`Decimal`, IEEE 754 decimal128) keeps 34 digits, and past
  that only the ones in front of its point.
- this number's limit has to be an exact number, written out — a number's limits are known while loading, and are of its own type.
