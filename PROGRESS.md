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
  (`syntax/backticks.rs`). So are `Float`, `HugeInt`, a type's unit after its limits, and every `.` and `'` that should be the
  other, all of one expression's at once.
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
- **Work on big numbers is counted right (D14).** A step is 64 units, and a unit is a 32-bit piece gone through. Multiplying and
  dividing counted the square of both lengths together, so a 420-piece number times a 1-piece one paid for 177,000 units where
  the work is 420. Now it's one length times the other.
- **A hole closed:** a tiny exact number to a huge power, as `0.5 ** 1000000000000`, asked its host for more memory than any
  machine has, which ended the host. It was there before this job. The fuzzer now changes exact numbers over and over.
- **Spectral-norm (D264)** goes from 17.5 ms to 14.8 to 15.0, under the 16.1 of Luau 0.751 at `-O2`. Numbers written in a sum of
  whole numbers are added up beforehand, `at offset j` stays "the position less one" and folds into the sums it's in, and a sum of
  two registers a statement has worked out is read where it is. All three hold for any script, since a whole number never
  overflows (D243), and all are in the compiler: no new instruction. `bench/` runs `target/luau-0.751/luau -O2`, its hash checked.
- **x86-64.** Dividing by a number written out is now a multiplication by its reciprocal (`Divisor`): on many such processors a
  division takes 40 to 95 cycles. What only a run there can show is in `bench/X86.md`.
- **Loading.** What a plain script never runs in the reader, checker and compiler is marked `#[cold]`, so a first load brings in
  fewer pages of code. Which functions those are was recorded with a debugger, not guessed.

## The job of 2026-12-22: names, types and numbers (D235 to D253)

- **Names (D237, D239).** `=` makes a name for good, `<-` makes and changes a `mut` one, and only limits are written, right
  after the name. An empty `{}`, `{:}` or `Maybe.none` takes what it holds from its first use, whose line a later mismatch
  points back at (`TypeTable::waiting`). A `mut` name made with `=` gets one fix, picked once every change is known: `<-` if
  it's ever changed, no `mut` if it never is.
- **Types (D245, D247).** The parser reads a plainest value into the type names the checker always had, so the checker
  changed little. Mistakes in one type are refused once, with the whole type put right as the fix.
- **`as` (D248 to D250),** with `be.` refused and its `as` form as the fix.
- **Units (D240, D244, D246).** Units on exact numbers, and units cancelling. Bare `frames` or `tiles` that would need a
  fixed size are refused at the outermost call.
- **Messages (D235, D236, D241, D242).** One place says what a type is called: `TypeTable::describe`, and `host/value.rs`'s
  `plain` for the host's values.
- **D243 is in: one whole number, of any size.** A script runs in the same loop as before, with the same 64-bit slots and the
  same overflow check, until a result doesn't fit. That instruction is then run again in a second copy of the loop
  (`run_in::<true>`), whose slots can also say where a bigger number is kept. How it's built is at the top of
  `vm/whole.rs`. A script goes back to the first loop once it holds no big number. **Two ways tried and dropped:** checking
  every instruction's own result for a big number, in one loop, made `spectral` 6 to 12% slower; and before `run_in` took
  `task` as its last value, `fib` took 15% more cycles, because a call read two neighbouring values on the host's stack at
  once, right after one was written.
- **D252:** `kinds` in place of `fam`, and "kind" kept for that in messages.

**What was chosen where the decisions left it open:**

- `exactly` is a keyword. `be` stays one, so the old form gets its fix.
- Limits on what a list holds stand inside its backticks, as `` `{0[min: 0]}` ``, and the list's own after them.
- `as` next to `to`, and two `as` in a row, need brackets too. Maths after an `as` has one fix, since only one placing makes
  sense; maths before it shows both ways, with no fix (D249).
- A value with a unit is measured before `as` turns it into another type, as `(moved to px) as.floor`.
- `to` on an exact number gives an exact number, dividing as its own `/` does. One unit turns into another by itself only
  where the factor ends in tens. A number written beside an exact one with a unit is exact too, as `price + 0.01 dollars`.
- `div` and `rem` work on whole and exact numbers with units, and rates cancel with rates.
- A message shows code that has backticks on lines of its own, under its sentence.
- **For D243:** an exact number turns into a whole one without failing, since any size fits, so `` price as.floor `0` `` takes
  no `??`; a whole number longer than an exact number's 34 digits is rounded to 34 when it becomes one, as exact maths is; one
  past a `Float`'s range fails its check when it's turned into one; limits may be any size; numbers nothing uses count against
  the memory cap until they're let go, at most an eighth of the room left at a time.

**Speed, before the job and after** (least time of the runs, both builds turn about, 2026-12-22):

| Benchmark | Before | After | Change | Benchmark | Before | After | Change |
|---|---|---|---|---|---|---|---|
| fib.normal | 31.70 ms | 29.91 ms | -5.6% | `Decimal`, add 34 | 62.60 ms | 35.52 ms | -43.3% |
| fib.purpose | 86.47 ms | 82.90 ms | -4.1% | `Decimal`, multiply 6 | 30.57 ms | 18.34 ms | -40.0% |
| nbody.normal | 51.72 ms | 51.24 ms | -0.9% | `Decimal`, multiply 34 | 52.78 ms | 36.85 ms | -30.2% |
| nbody.purpose | 49.20 ms | 46.22 ms | -6.1% | `Decimal`, divide 6 | 71.63 ms | 55.41 ms | -22.6% |
| spectral.normal | 17.59 ms | 17.99 ms | +2.3% | `Decimal`, divide 34 | 85.48 ms | 71.34 ms | -16.5% |
| spectral.purpose | 14.01 ms | 13.67 ms | -2.5% | `Decimal`, power 6 | 87.33 ms | 77.53 ms | -11.2% |
| fannkuch.normal | 96.56 ms | 98.04 ms | +1.5% | `Decimal`, power 34 | 206.02 ms | 193.37 ms | -6.1% |
| fannkuch.purpose | 75.92 ms | 76.08 ms | +0.2% | `Decimal`, show 6 | 37.12 ms | 36.96 ms | -0.4% |
| wordcount.normal | 24.38 ms | 24.88 ms | +2.1% | `Decimal`, show 34 | 67.20 ms | 66.25 ms | -1.4% |
| wordcount.purpose | 56.43 ms | 56.60 ms | +0.3% | `Int` past 64 bits, add 18 | 86.40 ms | 6.60 ms | -92.4% |
| textbuild.normal | 333.0 µs | 321.0 µs | -3.6% | `Int` past 64 bits, add 300 | 94.10 ms | 73.56 ms | -21.8% |
| textbuild.purpose | 287.9 µs | 275.5 µs | -4.3% | `Int` past 64 bits, add 3000 | 88.91 ms | 77.43 ms | -12.9% |
| trees.normal | 102.11 ms | 101.39 ms | -0.7% | `Int` past 64 bits, multiply 18 | 88.60 ms | 69.05 ms | -22.1% |
| trees.purpose | 79.38 ms | 80.76 ms | +1.7% | `Int` past 64 bits, multiply 300 | 82.98 ms | 83.18 ms | +0.2% |
| nbody.ceil | 46.52 ms | 47.10 ms | +1.2% | `Int` past 64 bits, multiply 3000 | 53.09 ms | 53.01 ms | -0.1% |
| factorial.normal | 1.31 ms | 1.33 ms | +1.0% | `Int` past 64 bits, divide 18 | 129.72 ms | 119.16 ms | -8.1% |
| idle.normal | 1.36 ms | 1.40 ms | +3.0% | `Int` past 64 bits, divide 300 | 158.14 ms | 156.27 ms | -1.2% |
| money.normal | 118.11 ms | 98.67 ms | -16.5% | `Int` past 64 bits, divide 3000 | 128.44 ms | 128.45 ms | +0.0% |
| savings.normal | 66.82 ms | 65.41 ms | -2.1% | `Int` past 64 bits, power 18 | 115.17 ms | 21.66 ms | -81.2% |
| money.float | 9.75 ms | 9.55 ms | -2.0% | `Int` past 64 bits, power 300 | 40.29 ms | 39.21 ms | -2.7% |
| pandemic | 1063.19 ms | 1063.78 ms | +0.1% | `Int` past 64 bits, power 3000 | 20.93 ms | 21.01 ms | +0.4% |
| patrol load | 168 ns | 168 ns | +0.0% | `Int` past 64 bits, show 18 | 134.94 ms | 135.54 ms | +0.4% |
| patrol load_fresh | 4.8 µs | 4.8 µs | +0.0% | `Int` past 64 bits, show 300 | 137.69 ms | 120.94 ms | -12.2% |
| patrol load_compiled | 525 ns | 527 ns | +0.4% | `Int` past 64 bits, show 3000 | 80.12 ms | 79.68 ms | -0.6% |
| patrol load_same_file | 133 ns | 133 ns | +0.0% | loading fib | 66.7 µs | 66.7 µs | -0.0% |
| patrol load_signed | 39.6 µs | 39.4 µs | -0.5% | loading nbody | 258.8 µs | 263.9 µs | +2.0% |
| patrol resume | 22 ns | 19 ns | -13.6% | loading spectral | 123.8 µs | 125.9 µs | +1.6% |
| patrol call | 42 ns | 41 ns | -2.4% | loading fannkuch | 129.0 µs | 127.9 µs | -0.8% |
| a 10,000-line script | 5.72 ms | 5.53 ms | -3.4% | loading wordcount | 82.2 µs | 83.3 µs | +1.3% |
| a door call door_call | 9 ns | 7 ns | -13.4% | loading textbuild | 60.2 µs | 59.3 µs | -1.4% |
| `Decimal`, add 6 | 61.67 ms | 35.37 ms | -42.6% | loading trees | 103.5 µs | 106.3 µs | +2.7% |

The `Decimal` and `Int` past 64 bits rows are one operation over and over on numbers of so many digits. "Loading" is each program's own.
What moved most: exact maths goes straight to the arithmetic, and an 18-digit whole number needs nothing kept.

## How it's built

Packages: `crates/wax` (the library), `crates/wax-derive` (`#[derive(Wax)]`), `crates/wax-command` (the `wax` command),
`crates/wax-c` (the C API, the only one with `unsafe`), `crates/wax-language-server`, `crates/wax-to-unio` (the translator),
`crates/wax-check-all` (the one command), `fuzz/`, `bench/`, `editors/vscode/`, and `tools/commit-check` (the SPARK commit
checker).

Inside the library: `syntax/` (lexer, parser, tree), `check/` (types, names, failures, the checked tree; `cursor.rs` is what
the editor's suggestions ask), `compile/` (8-byte instructions, the compiler, `.waxc` files; run `make_instruction_file.py`
after changing `Instruction`), `vm/` (the heap, `Dict`s, the run loop, numbers), `host/` (`Doors`, `Script`, `.d.wax` files),
`debug.rs` (the debugger), `big.rs`, `decimal.rs` and `maths.rs` (numbers of any size and correctly rounded maths, written
here since every candidate crate uses `unsafe`).

What the VM's speed rests on:

- Registers are bare 64-bit slots and instructions are typed, so nothing checks a type while running (D46).
- The heap is a list of values reached by handles, with counted holders, copied only when changed while shared (D15). Kept
  whole numbers past 64 bits aren't counted: unused ones are found by looking through every slot (`Machine::widen`).
- Compare-and-jump, maths with a constant, maths and a call or a return, a field of a list's record, joining text, and two or
  three float operations are each one instruction, checked as they would be apart. A list item's number fields, and a `mut`
  record's, are kept in registers through a run of plain statements. The fuzzer compiles every script a second, plain way,
  and the two must agree.
- **The run loop is sensitive to its own layout.** Rare or big work goes in functions outside it. When `fib` moves with no
  change to its instructions, compare cycles (`/usr/bin/time -l`) and look for a value read right after its neighbour is
  written on the host's stack.
- A step is one jump taken or one call, plus one per 64 units of bulk work (D14). Memory is counted in Wax's own sizes (D50).

## Benchmarks

`bench/RESULTS.md` has every number and goal. Judged Normal against Normal (D58), every goal is met: faster than Luau's and
LuaJIT's interpreters on every program (LuaJIT's loading is for reference, D150), than V8 `--jitless` on `fib` and n-body and
within twice on word count and text building, than Python on whole and exact numbers; a compiled file loads within twice
LuaJIT's bytecode's time (D171, D176); 10,000 lines load in about 6 ms of 100. `fib(32)` against LuaJIT's interpreter is the
closest.

**Not run:** `interest.normal`, `money.huge` and `bignum.hugedecimal`, which hold a `HugeDecimal`, whose type nothing says how to
write. They're kept in the old syntax, and their rows say so.

## The extension

`sh editors/vscode/package.sh all` builds a `.vsix` for Apple and Intel Macs, Windows and Linux. The Intel Mac programs run here
under Rosetta; the Windows and Linux ones are built and linked here and were never run. Installing one into Tankun's VS Code
needs their yes. The tours are in `editors/vscode/try/`; `tour.wax` holds Tankun's own trials, in the old syntax, and isn't
committed.

## Not designed yet: every stop left in the code

- how a `HugeDecimal` is written as a type, and turning a number into one with `as`
- how a group's `handles { … }` lists a conversion, as `be.Int` did, and so any handler reached by a conversion's name
- limits on an exact number, and `as` into a type with a unit or a limit
- an exact number measured in a unit whose size isn't exact, as `rads`
- maths whose answer's unit has no written form, as `px * px`, and maths on points beyond adding or taking away a span
- a named unit filling in a generic type, as `Timer<secs>`
- a `clamp` whose `low:` is more than its `high:`
- a `Dict` key that isn't text, a whole number, or true or false
- a `mut` parameter in a handler, and a handler used inside its own cases
- a comment after code inside an open bracket, a `///` before a name made inside a block, and a `\r` that doesn't end a line

## Not built yet

- A host calling a generic procedure with types no call in the script fills it in with (D226).
- More than one part of one variable lent to a call (D225).
- A limit on a name whose type only a later line settles, and a `.field`, `??` or `match` on one before it's settled (D239).
- Giving a paused name a whole number past 64 bits in the debugger, whose new values cross as a host's do (D204).
- A `defaults` line on a door in a `.d.wax` (D210), and a host's call leaving out a parameter whose default is past 64 bits.
- Bounds that keep the host safe: 10,000 sets of types for one generic procedure, 65,000 top-level names, registers or
  constants, blocks 48 deep, values 160 deep in one statement, and values 256 deep crossing to a host.

## What Ralph can't compare

Ralph has no floats, lists, `for_each` or dividing yet, so the comparison covers whole-number maths, true and false, text,
comparisons, `if`, `while`, `for`, procedures and comments. Where a whole number passes 64 bits, Unio's program stops and Wax's
goes on (D243): those scripts are counted apart, once what Ralph showed up to there is the same.

## Draft wordings of this job

No decision gives these. `{…}` is filled in; code a line under its sentence stands on lines of its own.

**What a value is called** (D241, D242, D243): a whole number, like `5` (`Int`, any size); a number written with a point, like
`1.0` (`Float`, IEEE 754 binary64); an exact number, like `exactly 4.99` (`Decimal`, IEEE 754 decimal128); an exact number of
any size (`HugeDecimal`); text in quotes, like `"hi"` (`Text`, Unicode 17 in UTF-8); true or false (`Bool`); a list, like
`{1, 2, 3}` (`List`), or "a list of at most 3"; an array of exactly 4, like … (`Array`); pairs, like `{"sword": 1}` (`Dict`); a
`Maybe`, like `Maybe.some{value: 5}`; with a unit, "a number written with a point with a unit, like `1.0 secs`"; an `Enemy`.
A value in the script itself: `"five"` is text in quotes (`Text`, …), but `amount` takes a whole number, like `5` (…).

**Names**
- there's no variable `{name}` to change — `name <- value` changes a mutable variable. A new one is made with `=`, as
  `{name} = {value}`.
- a name that never changes is made with `=` (fix) — `=` says what a name is, for good, and `<-` puts a value into one that can
  change, made with `mut`.
- a name made with `mut` takes its value with `<-` (fix) / a change is written with `<-` (fix)
- `<-` puts a value into a name, and nothing is changed here — `<` compares, with a space on each side; `<-`, written together,
  puts a value into a name.
- a name never has its type written (fix) — Wax works a name's type out from its value before the script runs, and checks it
  just as strictly; only a limit is written, right after the name, as `mut hp[min: 0] <- 30`.
- an empty `{}`, or a `Maybe.none`, takes what it holds from its first use, and nothing in the script says it.
- because, pointing back at the first use: line {n} settled that, using it first
- a unit isn't a limit — a name's unit comes from its value, as `left = 2.0 secs`, and only its limits go in `[ ]` after it.

**Types**
- a type is written as its plainest value, not by its name, `{name}` (fix) — a type is written as its plainest value, in
  backticks: 0, 0.0, exactly 0.0, "" or false, `{ }` round what a list or pairs hold, as in / proc find(name `""`, ages `{"": 0}`) `0`
- only the plainest value stands for a type, and this is `{value}` (fix), and the same for text, true or false, and exact numbers
- a type made only of names has no backticks (fix) / a type with a value in it goes in backticks (fix) / a type's backticks go
  round all of it (fix) — only a type that could be taken for a value goes in backticks; a type's own name can't be
- a type has no `:` in front of it (fix) — a type stands right after the name that holds it
- a procedure's result is written right after its `( )`, with no `->` (fix) — a type after a name is what it holds, and a type
  after `( )` is what comes out
- a type's limits go after its backticks (fix) / a type's unit goes after its number (fix) — a type's unit goes inside its
  backticks, and its limits after them
- a list's type shows one item, and pairs' one pair — every item of a list is of one type, so its type shows it once
- this type doesn't say what it holds — a list's type has the plainest value of its items in it, and pairs' one pair
- a whole number is any size, so there's no `HugeInt` (fix) — every whole number (`Int`) can be any size, so they share one type
- this backtick is never closed — a type is written between two backticks, on one line.
- `{type}` has no limits, so it has no `[ ]` / a list has no limit `{limit}` / a list has one limit, and this is a second

**`as`**
- a value is turned into another type with `as` (fix, from `be.`) — `a as b` gives `a` in the form `b`, with the way after a dot
  where there's more than one, as in / guess = answer as `0` ?? 0 / whole = speed as.floor `0`
- {value} is {type}, and nothing says how it becomes a whole one — `as.floor` goes down, `as.ceil` up, `as.trunc` cuts the end
  off, `as.nearest` takes the nearest, halves away from zero, and `as.nearest.even` halves to the even one
- {value} is {type}, and nothing says which exact number it becomes — `as.shown` takes the number it shows, so `~0.1` gives exactly
  `0.1`, and `as.nearest` the exact number nearest to what it holds
- maths next to `as` needs brackets — `as` has no place in maths' order, so nothing says which goes first. It's one of / (both ways)
- two `as` in a row need brackets (fix) / `to` measures a value turned into another type with `as`, without brackets (fix)
- {value} is {type} already, so `as` does nothing — it gives back the same value, so the `as` can go.
- `as.{way}` doesn't fit here: {value}, turned into {type} / {value}, and there's no turning that into {type}
- `{operator}` has a whole number on one side and a number written with a point on the other — a whole number (`Int`) and one written with a point
  (`Float`) don't mix quietly: write the point, as `2.0`, or turn the whole number into one, as in / speed * (lives as `0.0`)

**Numbers and units**
- `{n}` can't be stored exactly (D241's own words), and `{n}` is stored exactly, so it takes no `~`
- a number is written with `exactly` or `~`, never both / a `-` goes in front of `exactly` (fix) / `exactly` goes only in front of a
  number written out — a value already in a name is turned into an exact number with `as`.
- a number beside an exact one is exact as it's written, so it takes no `~`
- a frame has no fixed length, so {who} can't turn it into {unit} — it depends on the frame rate. Divide by it first, as in
  `90.0 frames / fps`, with `fps` such as `60.0 frames per secs`.
- `tiles` have no fixed size, so {who} can't turn `tiles` into `px` — how many of one is in the other is up to the script. Multiply
  by it first, as in `3.0 tiles * rate`, with `rate` such as `16.0 px per tiles`.
- `{unit}` in `{unit}` isn't always exact / isn't always a whole number

**While a script runs**
- this whole number is too big to go to the host — a host's whole numbers go from -9223372036854775808 up to
  9223372036854775807; a script's own can be any size.
- the result is too big, or isn't a real number — a number written with a point (`Float`, …) goes up to about 10 to the 308, and is
  never infinite or "not a number".
- the result is too big for an exact number — an exact number (`Decimal`, …) keeps 34 digits, up to almost 10 to the 6145.

**`kinds`** (D252)
- a word and its kinds are declared with `kinds`, not `fam` (fix) — `kinds` holds a word and its kinds, reached with `.`; `group`
  holds a named set, reached with `::`.
- a `kinds.proc` block holds only procedures / in `kinds.proc`, a procedure is written without `proc` (fix) — `kinds.proc` holds a
  word and its kinds, each a procedure, as `spawn` and `spawn.boss`.
- handlers live in a `group.handler`, not in `kinds`

**The debugger:** nothing in the script says what `{name}` holds, so there's nothing it could be given
