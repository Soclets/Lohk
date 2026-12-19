# Wax's implementation: progress

Kept by the building session: "seal claude" built D1 to D73; "seal opus claude" carries it on from 2026-11-25. After a
compaction, read this, `test-status.json` and `git log` to carry on.

**The one command** for the whole build, lint and test run: `cargo run -j 3 --release -p wax-check-all`. It checks
formatting, lints with warnings as errors, builds, runs the packages' own tests, runs the fuzzer and the comparison
with Ralph, runs every test in `tests/` as `tests/README.md` describes, and writes `test-status.json`.

**The benchmarks:** `sh bench/run.sh` builds Wax's benchmark host in each way D58's kinds need, runs every benchmark
on Wax, Luau, LuaJIT and Node, checks every answer, and writes `bench/RESULTS.md`.

## The finish line (from the prompt), and where each point stands

1. **Four parts work.** The `wax` library, the `wax` command, the fuzzer, and the Unio translator with the
   comparison against Ralph all work. The language server is an empty package.
2. **Decisions built.** D1 to D178 are built (D178 only names this implementation Ngin1), except the language server's
   parts and what's listed under "Not built yet" below. All 35 tests in `tests/` pass, from text and from compiled files.
3. **The host's side** is built as D48 sketches, with an example game host in `crates/wax/tests/host.rs`.
4. **The fuzzer** runs in the one command and by hand, and has never been left failing.
5. **The comparison with Ralph** runs in the one command. No difference found.
6. **Performance goals.** See `bench/RESULTS.md` for the numbers and "Benchmarks" below for what's met and what isn't.

## Checkpoints

- [x] **C0. Workspace.** Toolchain pinned (1.96.1), eight packages, Building rule 3's lints in each, the one command.
- [x] **C1. Reading, checking, running.** Lexer, parser, checker, bytecode compiler, register VM.
- [x] **C2. The host's side** (D48, D49, D51 to D54): `Doors`, `Script::load`, `call`, `resume`, `cancel`, `Limits`,
  `#[derive(Wax)]`.
- [x] **C3. The fuzzer** (`fuzz/`): random valid, changed and nonsense scripts against loading and running, under the
  limits, with a check that nothing leaks and that every value's count of holders is right. By hand:
  `cargo run --release -p wax-fuzzer -- --seed N --count N`.
- [x] **C4. The Unio translator and the comparison with Ralph** (D19): `crates/wax-to-unio`, and
  `wax-fuzzer --ralph`.
- [x] **C5. Benchmarks** (`bench/`): D57's seven and binary-trees, which D72 let join, in D58's kinds, against Luau
  and Node, and D184's pandemic simulator, Normal, with no goal; `bench/RESULTS.md`.
- [x] **C6. Performance work.** Every goal of D57 is met, Normal against Normal. See "Benchmarks" and
  `bench/RESULTS.md`.

## Plan from 2026-11-25 (seal opus claude): D74 to D118

Baseline before any change: every one of the 15 tests failed (they're in today's spellings), one unit test failed, and
all 401 Ralph comparisons differed (Ralph reads only Unio's new spellings). The benchmarks were re-run on the old
build: `bench/RESULTS.md` as of that run.

Each checkpoint ends with something running, committed and pushed, the benchmarks re-run when it touched the reader,
checker, compiler or VM.

- [x] **C7. Today's spellings.** Bare `end` with a checked `\\` note (D102); family members without `proc` (D97);
  header types required (D81), `! [ … ]` required and exact (D84), grouped parameters (D88); every text fills its
  braces, `fmt` and `&` go (D75, D77); `{newln}` and `{tab}` (D118). Every test passes again; the benchmark programs
  are rewritten in today's spellings. Every D57 goal still met; most programs got faster (see "Benchmarks").
- [x] **C8. The smaller decisions.** D79, D80, D82, D83, D85, D86, D87, D89 to D96, D99 to D101, D103 to D106: each
  stop the code had becomes the decided refusal or feature, `==` on bigger values (D95), a `range` as a list (D99),
  every value shown as written (D100), `places:` (D94), `be.Bool` (D101). Every D57 goal still met after it.
- [x] **C9. The translator writes Unio's current spellings** (Unio D190 to D203) and the comparison with Ralph runs
  again: 404 the same, 0 different, from seed 1, with 4 of the 15 tests compared.
- [x] **C10. Handlers** (D97, D98, D110): `group.handler`, `::name`, `handles [ … ]`, `??` with a handler, `include`,
  `*`, parameters.
- [x] **C11. Maths:** ranged numbers and `abs`, `min`, `max`, `clamp` (D107), `**` (D108), `sin` to `atan2` and `pi`
  (D109), `lerp` (D114), each correctly rounded (D50).
- [x] **C12. Units** (D111 to D113, D120 to D123): numbers with units, Wax's three groups, a script's and a host's own
  groups, conversions, rates, points, `in`, the angle built-ins taking angles, and units at a host's doors.
- [x] **C13. `HugeInt`, `Decimal`, `HugeDecimal`** (D115, D116, D119, D124 to D127), timed in the benchmarks.
- [ ] **C14. Finish:** the fuzzer covers every new feature; the benchmarks re-run; the draft wordings brought up to date
  and sent to the design session.

## Plan from 2026-11-26 (seal opus claude): D152 to D159

From the prompt in `design/wax-next-prompt.md`, in this order, each step committed and pushed:

- [x] **C15. Catching up.** D157's `return`, `include` and `instead`; D158's `eq` and `not_eq` as keywords, with `==`
  and `!=` gone; D156's licence on every crate (set once in the workspace); D131's missing case after `??` worded
  as the handler's; D135 checked on `bench/programs/` (nothing to change).
- [x] **C16. Big numbers against Python (D155, D159).** Fixed benchmarks for `HugeInt`, `Decimal` and
  `HugeDecimal`, Python's `int` and `decimal` as the bar, `gmpy2` for reference; faster than Python on each, at 48% to
  88% of its time.
- [x] **C17. `.waxc` files (D141, D153, D154).** `wax build`, bundles, loading by name, the verifier, the cache;
  fuzzing damaged and tampered files; a loading row with LuaJIT's `string.dump` bytecode beside it.
- [x] **C18. The C API (D136, D151, D152).** `wax-c`, a C test program under AddressSanitizer, fuzzing through it, a
  door-call row with LuaJIT's C API beside it. Luau's C library isn't installed; Tankun was asked whether it may be
  built in `target/`.

## Decisions built since D58

Each arrived while building; each is built, tested, fuzzed and pushed.

- **D59** `==` and `!=` kept: nothing to change. (Replaced by D158's `eq` and `not_eq`.)
- **D60** A procedure that takes nothing has no brackets and is called with `()`, by the script and by the host.
- **D61** Unread parameters and `for each` names take `unused`; a `case` takes out only the values it reads.
- **D62** A `mut` name is changed through any depth of fields and places, with `.add` or `.remove` at the end. Each
  step along the way is made singly held where it sits, so the change is in place and a copy held elsewhere stays as
  it was. A `Dict` key partway along stops as not designed yet.
- **D63** Comments (`//`, `///`, `comment name` … `end`), blank lines, indentation and spacing refused with the
  corrected line as the fix (one message a line, a `^` under each gap), `\r\n`, and `\` in text.
- **D64** `==` and `!=` on two texts; `<` and `>` on text stop as not designed yet.
- **D65, D66** Text counts and is reached by graphemes: `.len`, `.len.egc`, `.len.ucp`, `.len.bytes`, `[pos:]`,
  `[offset:]`, `for each`, `.split(by:)` and `.split.no_empty(by:)`. Unicode's tables come from the crate
  `unicode-segmentation`, which has no `unsafe`; its version is pinned exactly, so this Wax version pins Unicode 17.
- **D67** At the top level: reaching a name before it's made, pausing, `return`, `fail` and `?` are refused.
- **D68** Every way through a value-giving procedure ends in a `return`; nothing follows a leaving line or an `if`
  that can leave; a bare `return` can't be a procedure's last line.
- **D69** A `for each` refuses a call that can change what it goes through, and a pause while going through a
  top-level name.
- **D70** A value-giving call can't stand alone, nor a line that only works out a value.
- **D71** No shadowing: a spelling that already means something can't be taken again.
- **D72** Records inside records, and types that hold themselves where a value can end. A type whose values could
  never end is refused. Freeing a deep value never nests in the host's stack.
- **D73** A list moves freely into a `len.max` at least as big; into a smaller one it can fail with `full`. A list
  literal longer than its `len.max`, and a key written twice in a `Dict` literal, are refused.

## Decisions built since D73

- **D74** `record` stays: nothing to change.
- **D75, D77** Every text fills its braces; `fmt` and `&` go. `&` is refused, and so is `+` on text, with the braces
  form as the fix when the pieces are texts and names. Braces fill in place as `&` did: `text = "{text}…"` joins onto
  the text in place.
- **D81** Every parameter writes its type, and a procedure giving back a value writes `-> Type`; a `return` with a
  value in a header without one is refused, with the header put right as the fix. Names inside bodies still take
  their type from their value.
- **D84** A procedure that can fail writes `! [ … ]`, exactly as its body fails; the fix is the header put right.
- **D85** A host opens its records and `one_of`s: a door's types with the door, and others with `Doors::add_type`.
  A script uses them by name; declaring one is refused.
- **D88** Parameter groups, `[hp, amount : Int]`; a group's `:` without its spaces, or a single name's with them,
  is refused with the respaced header as the fix. The lexer lets a spaced `:` through only inside a header's `[ ]`.
- **D91** `x = 1// hi` is a spacing mistake; comment lines inside brackets are fine; a comment line is indented like
  the line after it, or one level in before `end`, `elif` or `else` (Unio D145); `comment` is a keyword; `///` goes
  before a top-level name, a field, a case, a procedure, a family, a record or a `one_of`.
- **D92, D93** The old stops become refusals: `\` before other characters, tabs, empty braces, a procedure named
  after a built-in or door, declarations inside blocks, `_` in a type's name, leading zeros, letters beyond plain
  English, blank lines inside brackets.
- **D94** `{speed, places: 2}`, rounded from the `Float`'s exact value, ties away from zero, no minus on zero.
- **D97** A family's members are written without `proc`; `proc` inside a family is refused with the fix.
- **D100** Every value shows as it's written: lists, arrays, `Dict`s, records, `one_of`s, `Maybe`s, text in quotes
  with `"`, `\`, `{`, line breaks and tabs written as a script would. Showing walks the value without nesting in the
  host's stack and stops at the memory cap.
- **D102** Bare `end`, with an optional `\\ note` checked against the block it closes, block comments included.
- **D106** A statement's later lines are indented one level deeper than its first.
- **D118** `{newln}` and `{tab}`; `newln` and `tab` can't be names. Outside braces they stop as not designed yet.
- **D79** `?? crash` on a `Maybe` is a failed check when it's `none`; `?? ignore` on one is refused.
- **D80** A line after `instead` in its case is refused.
- **D82** A name's written type may leave out the parts its value shows (`Array[len: 4]`, `List[len.max: 3]`); what
  the value doesn't show is refused. Only a name with a value; parameters and fields write their types whole.
- **D83** A name can't be `all`, so `[all: v]` always means the list form.
- **D86** A line after a `match` where a case leaves is refused; `at key unused item`.
- **D87** Arguments go in the declared order, refused otherwise with the call put in order as the fix;
  `labels.any_order [ … ]`; a case's values in declared order.
- **D89** Splitting by an empty text the checker can see (written, or a top-level name made from `""`) is refused;
  one only known while running is a failed check.
- **D90** A `Dict` key partway along a change is refused.
- **D93** A `one_of` with no cases is refused.
- **D95** `==` and `!=` on lists, arrays, `Dict`s (whatever their order), records, `one_of`s and `Maybe`s compare
  contents, walking both without nesting in the host's stack, counted as bulk work.
- **D96** `<`, `>`, `at_least` and `at_most` on text are refused.
- **D99** `range[…]` is a `List<Int>` anywhere; a `for each` over one written there still builds nothing. A kept
  range's memory is counted before it's built.
- **D101** `be.Bool` reads exactly `"true"` or `"false"`, failing with `not_a_bool`; other undecided conversions are
  refused.
- **D103, D104** A type's setting, and a default, can be a top-level name made with no `mut` from a value written
  out plainly; a default can be any plain value (lists, `Dict`s, records, cases), and reaches the host's calls too.
- **D105** `at pos` and `at offset` on a `Dict` are refused, with `at key` as the fix.
- **D97, D98, D110** Handlers, in `group.handler name` with an optional `handles [ … ]` line and members `::name`,
  with parameters, `labels` and `defaults` as a procedure's. A use, `?? ::name`, `?? group::name(…)`, or
  `include …` in an `otherwise` block, is checked where it's written, as if its cases were written there: the short
  form reaches the groups whose `handles` names the procedure or door just called, refused when none or two have it;
  `*` is required on a handler that can `return` or `break` and refused on one that can't; a failure covered twice
  is refused. The arguments are worked out when the call fails, just before the cases run (Unio D44's "at the call,
  before the cases run"), each case starting with lines that make the parameters. `group`, `handles` and `include`
  are read as such only where they're written, not made keywords. `otherwise` with a handler on one line is refused
  with `??` as the fix; `fam.handler` is refused. A `fail` in a handler's case is a jump (D129); `handles` names
  any procedure, door or built-in that can fail (`be.Int`, `be.Bool`), and one that can't fail is refused.
- **D129** `newln` and `tab` outside braces are refused, with `"{newln}"` as the way.
- **D107, D128** Ranged numbers: `Int[…]` and `Float[…]` with `min:`, `max:`, `min.clamp:`, `max.clamp:` (a number,
  `-` allowed, or a top-level plain name), one per edge. A ranged type resolves to its plain type for every type rule;
  the checker wraps each value landing where one is written (a name, a field, a list or `Dict` item, a `return`, a
  handler's parameter) in a check, and a procedure checks its ranged parameters as it starts, so the host's calls are
  held too; such a procedure isn't written out in place. A value Wax can see past a hard edge is refused while
  loading.
- **D107, D108, D109, D114** `abs`, `min`, `max`, `clamp` on two `Int`s or `Float`s; `**`, binding tighter than `*`;
  `sin`, `cos`, `tan`, `asin`, `acos`, `atan2(y:, x:)`, `lerp(a, to:, by:)` and `pi`. A negative power of a written
  `Int` is refused; one only known while running is a failed check. `pi` can be filled into braces.
- **D50: correctly rounded maths.** `crates/wax/src/big.rs` is an integer of any size, written here with no
  `unsafe` (every candidate crate, `num-bigint`, `astro-float`, `dashu`, uses some). `crates/wax/src/maths.rs` works
  each answer out in big fixed point with an error bound and keeps the `Float` the whole interval rounds to, doubling
  the precision when it can't tell (Ziv's strategy); `**` finds exact answers and ties first, `lerp` is worked out
  exactly and rounded once. 600 answers checked against Python's 120-digit decimals: all the same. The platform's own
  `tan` is 2 ulps off at -7.59421142430311, checked by hand. Cost: about 14 µs a call, with no fast path yet.
- An unclosed `{` in text is refused with `\\{` as the fix (D75: a brace shown as it is, is written `\\{`).
- **D111 to D113, D120 to D123: units.** A unit is part of a number's type (`Type::Measured`), written bare after a
  number (`2 secs`, `5.0 px per secs`, `100.0 px.point`) or in a type (`Float[unit: secs]`), with its group only to
  settle a clash (`time::secs`). Wax's groups are `time` (`ms`, `secs`, `mins`, `frames`), `angle` (`degs`,
  `turns`, `rads`) and `distance` (`px`, `tiles`); a radian is 180/π degrees, held exactly, so `rads` converts to
  the others correctly rounded, while `frames` and `tiles` have no fixed size and convert to nothing. A unit's size
  is a fraction times a power of π, marked inexact when it has π or was written with `~`. Values convert by
  themselves where they land and where two meet in `+`, `-` or a comparison: into an `Int` only by an integer
  of times and never through an inexact size, into a `Float` by any size, rounded once; two sides meet in the finer
  unit. A plain number where a unit goes is refused, with the unit added as the fix (and `.0` for a `Float`). An
  amount over one of its own group is a plain number; over another group, a rate; a rate times its `per` unit is an
  amount. A point plus or minus a span is a point, a point minus a point a span, two points added refused.
  `value in unit` measures (D122), also inside text braces as D122's own example writes it. `group.unit name` with
  `::unit base` and `::unit = amount earlier_unit` (D123). The angle built-ins take `degs`, `turns` or `rads` (exact
  at multiples of 30° and 45°), and `asin`, `acos` and `atan2` give `rads`. A host gives a door's values and result
  units (`DoorOptions::units`, `result_unit`) and declares its own groups (`Doors::add_unit_group`); a host type
  carries one as `HostType::Measured`.
- **D130** Already built so (C10).
- **D131** A handler's case for a failure the call can't give is allowed and never runs; one written straight into
  an `otherwise` block is still refused.
- **D132** `**` chains from the right and comes before a negating `-`.
- **D133** `atan2` of (0, 0) gives 0, and -0.0 counts as zero, where IEEE 754 gives ±π.
- **D134** `asin` and `acos` give a plain `Float`; `atan2` gives `rads` only when given values with units.
- **D135** A `mut` name that's never changed is refused, with the line without `mut` as the fix (a draft wording, as
  D135 says its wording comes later): any change counts, `=`, a method, or deep inside. A name never read gets only
  "never used".
- **D140** The loading rework: names and texts borrowed from the script, one token list, kept lists and tables, and a
  value with no operator after it read without going down the operators' levels. Loading a patrolling script from a
  text of its own went from 12.3 µs to 4.84 µs, faster than Luau's 4.91 µs.
- **D142** LuaJIT's interpreter, `luajit -joff`, is measured as goal 1's second bar, and LuaJIT's JIT for reference.
  It runs the Luau programs as they are. Not met yet: `fib(32)` and loading each patrolling script from its own text.
- **D143** Already built so: the new test passed as it came.
- **D144, D145, D146** `for each` is written `for_each`, one keyword; `for` and `each` alone aren't keywords any
  more. (D144's `use` and D145's `ret` and `incl` were taken back by D157.) The Unio translator writes Unio's words. A `for_each`
  block's `end` note is `\\ for_each`, as the design session answered.
- **D147** `_` on the right of an `=` that changes something is its current value. A name's `_` reads the name; a
  part's reads the part through the same way in, with every position and key worked out once under a hidden name
  first (a change to a name's own item then goes through a way in with no steps). On a `Dict`'s key, `_` is a lookup,
  so it fails with `missing` like one, and is written `(_ ?? 0) + 1`. Anywhere else, `_` is refused (draft wording).
  The fuzzer writes `_` in changes to names, counters, fields and parts of parts.
- **D148** Measuring is written `to`, as `total to secs`, in braces too; `to` isn't a keyword, since `to:` is also
  `range`'s label.
- **D149** Maths measured with `to` without brackets is refused, with the bracketed line as the fix (draft wording).
- **D115's speed and outside checks** (asked for by the design session with Tankun's OK): Karatsuba multiplication
  from 64 base-2^32 digits, division through a Newton reciprocal from 768 (put right exactly, falling back to long
  division if that ever takes more than a few steps), and text both ways in halves past 48, each switch-over
  measured. `tests/reference.rs` checks integers, `Decimal` (as decimal128) and `HugeDecimal` against Python;
  `tests/gmp.rs` checks integers from 60 to 12,000 digits against GMP 6.3, through a small C program built at
  test time, so no binding and no `unsafe` reaches Wax. Each says so and compares nothing where Python, a C compiler
  or GMP isn't installed.
- **D150** Loading a script from a text of its own is judged against Luau alone; `bench/RESULTS.md` shows LuaJIT's
  time beside it for reference.
- **D151** The C API gives every message whole and in parts; `crates/wax-c/PROPOSAL.md` names the functions.
- **D156** Every crate is under Apache-2.0 WITH LLVM-exception, set once in the workspace's `Cargo.toml`.
- **D160** No macros and no comptime: nothing to build.
- **D161** Generic procedures, `proc first<?Item>[items: List<?Item>] -> Maybe<?Item>`. `?Item` is lexed as one type
  name, `?` and all; `<` touching a procedure's name with `?` after it opens its type parameters. Checked once with
  each type parameter a type of its own, equal only to itself. Each call fills them in with fresh types worked out
  from its arguments or where its result goes, and a call nothing fills in is refused. After checking,
  `check/generics.rs` makes an instance, a copy with the types filled in and names of its own, for each set of
  types the calls use, from the top level and every procedure that isn't generic, then from the instances
  themselves; that's what's compiled, so a generic procedure runs as fast as one written for its types. A
  generic procedure itself compiles to a stub a host can't call yet. Maths, comparing, converting, showing or
  reaching into a type parameter's value stops as not designed yet; a list of them can still be gone through,
  reached and counted. The fuzzer's Wax scripts have four generic procedures, one calling another, called with
  `Int`s, texts, lists and `Maybe`s; the Unio translator leaves scripts with generics out.
- **D162** Messages call a named value a variable, mutable with `mut` and immutable without, and keep "name" for
  the spelling itself.
- **D163, D164** Methods: `proc`s inside a record or `one_of`, after its fields or cases, called only with a dot.
  Each is declared under its type, out of the global names, so two types can each have `size`; its first parameter
  is a value of the type. A dot call on a value whose type is plain to see (a variable, a record being built, a
  field, a call's result) finds the method and passes the value as the first argument; anything else goes to Wax's
  own methods. A host calling a method stops as not designed yet. The fuzzer's `Hero`, `Spot` and `Tree` have
  methods, `size` on two of them.
- **D165** A method whose first parameter is `mut` is lent the mutable variable it's called on: the caller hands
  the value over, the method doesn't free that parameter when it ends, and the caller takes the value back into the
  variable, in a register, a top-level variable or a record kept in registers. Calling one on an immutable variable
  is refused with D2's fix; a `mut` first parameter never changed is refused (D135), and one that's changed counts
  as used. A method that reaches the lent top-level variable itself, or through what it calls, is refused. `mut` on
  any other parameter, a lending method called on anything but a variable, and one that can fail stop as not
  designed yet. The fuzzer's `Hero` has `heal`, called on mutable variables.
- **D166, D167** A type parameter's requirement after `:`. With none, its values are kept, passed, given back,
  compared with `eq` and `not_eq` and shown in braces; `?Item: Number` adds maths, ordering, `abs`, `min` and
  `max`, and each call's type is checked to be an `Int`, `Float`, `HugeInt`, `Decimal` or `HugeDecimal` with no
  unit. `meets [ … ]` is spaced as `handles [ … ]`; `meets` isn't a keyword. The fuzzer has a `Number` generic.
- **D168** `requirement Name … end` lists methods' first lines, `?Self` the type meeting it. Each listed method is
  a stub procedure generic over `?Self`, so `thing.score()` on a type parameter's value is a generic call, which the
  instance for a type points at that type's own method. `meets [ … ]` checks every listed method: same name, types
  (`?Self` as the type), labels, result and written failures; each call to a generic checks its types meet what its
  type parameters require. The fuzzer's `Hero` meets a `Powered` requirement, used by a generic.
- **D141, D153, D154** `.waxc` files (`compile/file.rs`, `host/compiled.rs`): `wax build a.wax [b.wax …]
  [-o out.waxc]` and `wax::build` write one script or a bundle with an index; `Script::load_compiled` loads one by
  name; `Cache` and `Script::load_cached` keep them in a folder the host names, keyed by text, this Wax and the
  doors, falling back to the text when a cache file is bad. Each load checks this exact Wax's fingerprint (its
  version and the source of what decides a script's meaning), the doors' key, a checksum, every count against the
  file and every text as UTF-8; then the verifier checks every register against its frame, every jump inside its
  procedure, every table number (constants, texts, layouts, sites, globals, procedures, failures) and the type
  table (all in range, no loops, at most 256 deep). How instructions are written and read is made by
  `compile/make_instruction_file.py` from `bytecode.rs`. The one command runs every test from compiled files too;
  the fuzzer loads every script compiled (exactly the same as from text), damaged (always refused) and tampered
  with a remade checksum (never harming the host). Not done: following each register's kind, so a tampered file
  that swaps registers can still pass and stop with an internal message, which then says the file may have been
  changed. `bench/RESULTS.md` has a loading row, with LuaJIT's bytecode beside it.
- **D136, D151, D152: the C API** (`crates/wax-c`, `include/wax.h`), the one package where `unsafe` is allowed.
  Doors, scripts and values are handles: numbers into tables kept per thread, each with a generation, so a freed,
  made-up or wrong-kind handle is refused as a host mistake, never trusted. A door is a C function with the host's
  pointer; its arguments are an array of plain tagged values (`wax_arg`), `Int`, `Float`, `Bool` and `Nothing`
  inline and anything else as a value handle lent for the call, and its kinds are worked out when it's opened. A
  door call through C takes about 11 ns, against 8 ns for a Rust door. Every reader of a value says when it's the
  wrong kind (`WAX_HOST_MISTAKE` with a message), and messages are kept per thread, read whole or in parts (D151)
  until the thread's next call. Every function is guarded, so a panic inside Wax comes back as a status, never
  across into C. `tests/api_test.c` runs under AddressSanitizer from `cargo test` (built with the system's `cc`; it
  says so and compares nothing where there's none); `tests/fuzz.rs` makes 20,000 random calls, with handles made up,
  freed or of the wrong kind, arguments of any kind and bits, damaged scripts and doors that answer anything.
- **D172** `for i from 1 to 3`, `before`, and an optional `step_by`, read with `range`'s words and no brackets; the
  checked tree's counting loop, which `for_each` over a written range used to make, is what `for` makes. A step of 0
  or counting away from the end is refused where it's written as numbers, and a failed check when the loop starts
  otherwise. `for_each` over `range[…]` is refused with the `for` line as the fix (the loop is still checked, so
  nothing else is refused because of it), and `for … in` with the `for_each` line. On a `for` line a bare `to` ends
  the first number, so measuring there is bracketed, and `-` after `from`, `to`, `before` or `step_by` is a sign. A
  counter never read is marked `for unused i` (sent to the design session to check). The benchmarks' programs, the
  fuzzer and the tests count with `for`.
- **D173** A script loaded from a `.waxc` keeps its bytes as one block; each instruction's place, the procedures and
  their names, the failures' names, the pause maps and the source text stay in it, checked at load without being
  built, and are read the first time they're wanted (`Kept` and `ScriptText`). Loading a compiled patrolling script
  makes 8 allocations, from 26, in about 0.60 µs. LuaJIT's is 0.28 to 0.32 µs; the design session has the numbers,
  where the rest goes, the floor (about 0.4 µs) and a recommendation, as D173 asks. Leaving the type table in the block
  too was tried and saved nothing, so it's read at load.
- **D170** No type-following verifier: what `.waxc` loading checks (this Wax, the doors, a checksum, every text,
  register, jump and table number in range) stays as it is, and the VM's checks keep the host safe whatever a file
  holds.
- **D171** Loading a compiled patrolling script went from 2.1 µs to 0.83 µs: a checksum taking four words at a time
  and no second hash of the source; Wax's own unit groups one flag in a file and Wax's own failures a number; names
  and the source read where they are; the index read without making a list; pause maps in two flat lists; and a
  verifier that makes nothing for each instruction or type. LuaJIT loads its own bytecode in 0.28 µs. What's left is
  mostly the compiled script's ~25 separate lists, each an allocation; the design session has the numbers and a
  recommendation. The fuzzer caught a script's own unit groups being lost by the new format; a test covers it.
- **D169, D175, D177: signed `.waxc` files** (`host/signing.rs`), ML-DSA-44 from `fips204` without its
  random-number feature. `wax keygen NAME` writes `NAME.public` and `NAME.secret` from the system's randomness;
  `wax build --sign NAME.secret` appends the signature over the whole file and `WAXSIG\x01`; `wax run --key
  NAME.public` loads only a file signed with it. The secret key is written readable by its owner only, never over
  another, and `wax keygen` says to keep it off repositories. A host calls `Doors::require_signature` (C:
  `wax_doors_require_signature`); a file that isn't signed, is changed in any byte, or is signed with another key is
  refused, and each file that passes is kept whole, so it's checked once in a run (about 43 µs). A host that doesn't
  require signatures loads a signed file as it is. The fuzzer signs one script in four and checks a change after
  signing, or another key, is always refused.
- **D176** Loading a compiled file is judged within twice LuaJIT's time. The same script's block, byte for byte, loaded
  again with the same doors reuses what was read and verified (the last 8 files kept, matched by checksum, then byte
  for byte), in about 0.15 µs; the benchmark's files differ, so its row still measures loading.
- **The second wording review** (`design/wording-review-2026-11-26b.md`) is built: what a type parameter's
  requirement doesn't allow is refused ("`?Item` has no requirement that allows `+`"), the C API's host mistakes name
  their function and parameter with no why, and "already names a type or a requirement" says each name means one
  thing. The C test builds the static library itself.
- **D157, D158** `return`, `include` and `instead` again, and `eq` and `not_eq` as keywords in place of `==` and
  `!=`, which no longer read as one symbol. `ret`, `incl` and `use` are plain names again. Messages, the fuzzer and
  `bench/programs/` use the new words; the Unio translator already wrote Unio's.
- **D115** A `HugeInt`'s limits may be past an `Int`'s range: such an edge is kept once in the type table's big
  edges, so equal limits are one type, and it's checked, clamped to and shown as any edge is.
- **D115, D116, D119, D124 to D127: `HugeInt`, `Decimal`, `HugeDecimal`.** A `Decimal` is held in its heap
  entry itself, in two 64-bit halves, so working with one allocates nothing beyond the entry; the money benchmark
  went from 224 ms to 172 ms (16 times the `Float` sums' 11 ms). `crates/wax/src/decimal.rs` holds
  decimal128, with IEEE 754's rounding (34 digits, to the nearest, a tie to even, exponents -6176 to 6111) and its
  preferred exponents, so places carry through (`1.50 + 1.50` is `3.00`), each operation worked out exactly on
  `Big` and rounded once; and the exact `HugeDecimal`, whose `/` and `sqrt` give the exact answer or stop. Checked
  against Python's decimal128 context on 21,000 random operations: all the same, except `0 ** 0`, which is 1 as for
  `Int` and `Float`, where Python calls it invalid. On the heap, all three are a `Number`, never changed once made.
  A number becomes a bigger type by itself where it always fits (an `Int` into any, a `HugeInt` or `Decimal` into
  a `HugeDecimal`), where it lands and beside another in maths; a number written out takes the type wanted, or the
  other side's (D119), exactly as written, refused with `~` or with more digits than a `Decimal` keeps. D127's
  operations, `abs`, `min`, `max`, `clamp`, `sqrt` and `lerp` as its table says, `places:` on decimals, `==` by
  amount. D126's conversions, with `too_big` and `not_a_number` as failures that `handles [ … ]` can name. A host
  passes them as `wax::big::Big`, `wax::decimal::Decimal` and `wax::decimal::HugeDecimal`. Their work is paid for
  before it's done, refused when the steps left can't pay, and a `HugeDecimal`'s exponent counts against the memory
  cap, since lining two up writes its zeros out. A `HugeInt` takes limits, whose edges are `Int`s, a clamp making
  a new number in place of the old, and units: an `Int` with a unit widens beside one, and a change of unit
  multiplies by the exact whole factor. the whole lands where
  it's used, so `sqrt(7.0 secs / ~1.1 secs)` and `Int[max: 5] = 10 - 7` check as the whole, not each part.

## How it's built (the building session's design)

Packages: `crates/wax` (the library), `crates/wax-derive` (`#[derive(Wax)]`, re-exported by the library),
`crates/wax-command` (the `wax` command), `crates/wax-language-server` (empty), `crates/wax-to-unio` (the
translator), `crates/wax-check-all` (the one command), `fuzz/` (the fuzzer), `bench/` (the benchmark host).

Inside the library:

- `syntax/`: `lexer.rs` (text to lines of tokens, with spacing, comments and blank lines), `tree.rs`, `parser.rs`.
- `check/`: types, names, working out types, failures and pauses; the checked tree.
- `compile/`: the bytecode (`Instruction`, 8 bytes each) and the compiler from the checked tree.
- `vm/`: the heap, the dictionary, crossing values to and from the host, and the run loop.
- `host/`: `Doors`, `Script`, `Limits`, `Value`, the conversion traits.
- `text.rs`: graphemes, code points and bytes (D65, D66).
- `message.rs`: messages in parts and as Unio-layout text (D26).

The VM, and its optimizations (Building rule 5):

- **Untagged registers.** Types are static (D5, D6), so a register is a bare 64-bit slot, and instructions are typed,
  with no type checks while running (D46).
- **A heap of handles, with counted holders** (D15). No `Rc`, no `unsafe`. A value is copied only when written while
  shared (copy-on-write), and freed the moment its last holder ends.
- **Borrowed loop items and case values; arguments handed over.** `name = f(name)` hands the value over with no copy.
- **In-place change.** `x = x & y`, `list.add`, `record.field = v`, `dict[key: k] = v`, and D62's deeper changes change
  the value in place when it has one holder.
- **Superinstructions.** Compare-and-jump, arithmetic with a constant, `for each` over a `range` as one instruction, a
  `Dict` read-then-set as one lookup, joining text in one step, a field of a list's record read or changed in one
  step (`bodies[pos: i].vx`), and two or three float operations in one step, each checked as on its own.
- **A list item's fields kept in registers** through a run of plain statements (ones that only work out numbers and
  change such fields): read into registers at the first use, changed there, written back once when the run ends.
  Two places that could be the same item are never both kept with a change waiting, unless a range says they can't
  be the same, as `for each j in range[from: i + 1, …]` does.
- **A `mut` record of plain numbers kept in registers**, written back in one step.
- **Small procedures written out in place** of a call to them.
- **Rare, big instructions live outside the loop.** Joining text, comparing bigger values, ranges kept as lists, `**`,
  the maths built-ins, ranged numbers' checks, `be.Bool` and `?? crash` on a `Maybe` share one case in the loop,
  which hands them to one function, never inlined. Each added as a case of its own made the loop's machine code worse
  for everything: `fib` 18% slower on the same bytecode after joining text was added, and 10 to 16% again after C11's
  instructions. Shared and kept out, `fib` is about 52 ms against 55.5 before this session.
- **The host's side:** a script's compiled form is kept by its doors and shared by every script loaded from the same
  text; plain numbers cross a door or a host call as their bare bits; a finished call's room is reused; a paused task
  is resumed where it sits.
- **Checks kept** (D17, D18): every `Int` operation is checked for overflow, every `Float` operation for infinity and
  NaN, every position for range. `bench/RESULTS.md` has what the float check costs, measured.
- **Steps** (D14, proposal): one step per jump taken and per call, plus one per 64 units of bulk work.
- **Memory** (D14, D50, proposal): Wax's own sizes, counted on every allocation and growth.
- **Pausing** (D49): the VM's frames are data, not Rust stack, so a pause saves the task as it is and returns.

## Benchmarks

`bench/RESULTS.md` has every number; it was re-run on 2026-11-29 after the big-number speed job, at ff87459, every goal met, with a table of its rows before and after.

In short, judged Normal against Normal (D58), against both of goal 1's bars, Luau's interpreter and, by D142,
LuaJIT's interpreter (`luajit -joff`, running the Luau programs as they are):

- **Faster than both on every benchmark:** `fib`, n-body, spectral-norm, fannkuch, word count, text building,
  binary-trees, the patrolling scripts as a whole run, resuming, and loading from the same text.
- **Loading a script from a text of its own: met against Luau, not against LuaJIT.** About 4.45 µs against Luau's
  4.85 µs and LuaJIT's 1.79 µs. D140's rework got it from 12.3 µs: names and texts borrowed from the script, one token
  list, lists and tables kept between scripts on a thread, a value with no operator read without the operators'
  levels, short lists of names before hash tables, and passes that skip what needs nothing. What's left is spread
  across reading (about 1.5 µs), checking (1.6 µs) and compiling (0.8 µs), with no single place over a few percent.
  LuaJIT reads and compiles in one pass with no types to check; matching it would take a front end rebuilt as one
  pass. D150 judges this row against Luau alone, with LuaJIT's shown for reference; D141's bytecode files are the
  fast way to load many scripts.
- **`fib` and the run loop.** Calls were LuaJIT's interpreter's strong point. Three things got `fib` from 49.9 ms to
  about 30 ms, each general: a call's value lands where it's wanted with no move after it, a call with one argument
  written as an `Int` plus a small number is one instruction, as is `ret a + b`; the loop hands its rarer
  instructions (dictionaries made or emptied, text's pieces, a list's length changing, door calls) to functions
  outside it; and only what nearly every instruction uses has a name of its own in the loop, so the processor keeps
  the instruction list and the frame's registers in its own registers. How the compiler lays the loop out still moves
  `fib` by up to 5% from one build to the next.
- **n-body, and what D62 changed.** Until D62, a body's fields could only be changed by copying the body out, changing
  it and putting it back. With D62 the plain way is `bodies[pos: i].vx = bodies[pos: i].vx - …`, so that's now the
  Normal program, and the copy-out one is kept as `nbody.ceil.wax`, the Ceil.source program. Written the plain way it
  first took 167 ms against Luau's 70 ms. Three things brought it under Luau's time, each general, none knowing the
  benchmark: a field of a list's record read or changed in one instruction (106 ms); a list item's fields kept in
  registers through a run of plain statements, read once and written back once (74 ms); and two or three float
  operations joined into one instruction, each still checked as on its own (67 ms). The margin over Luau is small,
  about 4%.
- **The fuzzer checks those shortcuts:** it compiles every script a second, plain way, with none of them, and the two
  must give the same output and the same messages. Breaking either shortcut on purpose was caught at once.
- **D171, D176, loading a compiled file within twice LuaJIT's time for its own bytecode: met,** 536 ns against
  LuaJIT's 288 ns (186%) on 2026-11-28. From 2.1 µs on 2026-11-26: D173's block, the lists a dropped script recycles, one look at
  each instruction when verifying; then on 2026-11-27 Wax's own type table shared by every such script rather than
  copied and compared back, plain crossings read on the spot, and an eight-lane checksum. The same file loaded again
  reuses what was verified, in about 0.14 µs.
- **`fib` against LuaJIT's interpreter: met, 31.1 against 33.9 ms (92%) on 2026-11-28.** After D173 it
  fell to LuaJIT's time with the same instructions: D173's lists left in a file made each about 120 bytes inline in a
  compiled script, which changed how the whole run loop was compiled (about 10% more cycles). With those lists behind
  one shared allocation, the script is near its old size and `fib` is back, at the cost of about 37 ns on loading a
  compiled file. Memory placement was ruled out first: shifting it moved neither build out of its range. LLVM's
  alignment flags didn't help, and a table for a base case's comparison made it slower (the branch is always
  predicted), so neither is in.
- **Loading from a text of its own against Luau: met,** 4.45 against 4.90 µs (91%) on 2026-11-28, where it had
  hovered between 97% and 103%. About 5% came off on 2026-11-28: the checker's walks over a body are generic over
  their visitor rather than calling through a table at each node, procedure names sit in the short-list table, and a
  door call's check copies no types; on 2026-11-27 the compiler began starting from the lists a dropped script left.
  A checksum kept with each remembered text was tried and dropped: it made loading the same text again slower.
- **Java's interpreter, for reference (Tankun asked, 2026-11-29; no goal):** `java -Xint`, each program ported to
  Java in `bench/programs/*.java` and compiled by `javac` outside the timing, Normal written plainly, a
  `StringBuilder` as text building's Ceil. Normal, Wax against Java: fib 34%, n-body 105% (Java's only win), spectral
  68%, fannkuch 83%, word count 3.3%, text building 0.3%, binary-trees 63%. Under `-Xint` Java's own library
  (`HashMap`, boxing, joining text through `invokedynamic`) runs as interpreted bytecode, which is why maps and text
  are so far behind; its interpreter is built as a warm-up tier for its JITs. The patrol benchmark has no Java driver.
- **D155, faster than Python's built-ins on the big number types: met** on all six, at 46% to 90% of Python's time.
- **Faster than V8 `--jitless` on `fib` and n-body, within twice on word count and text building:** met.
- **A 10,000-line script loads in under 100 ms:** met, about 5.5 ms (its generated script used `&`, which D77
  refuses, so it went unmeasured for a while; it joins with braces now).
- **Footprint:** a paused patrolling script holds 512 bytes of its cap, about 1.8 KB of real memory.
- **Pausing costs about as much as a call:** met; resuming is cheaper than a host call.
- **Ceil.program and Ceil.machine.program** need `llvm-profdata` to merge the profile. Rust's own isn't installed,
  and Tankun was asked on 2026-11-23 whether it may be; meanwhile the one that comes with Xcode turned out to read
  Rust's profiles, so nothing needed installing, and `bench/run.sh` uses whichever is there. One profile is taken
  from all eight benchmarks' Normal runs, and every Ceil.program row uses the VM built with it.
- **Ceil.source programs:** only n-body has one. For the others the Normal program stands in, and each such row says so;
  the Benchmarks Game's hand-tuned Lua and JavaScript programs weren't fetched.

## Plan from 2026-11-27 (seal opus claude): D171's last row and what's left unbuilt

From `design/wax-next-prompt.md`, each step committed and pushed:

- [x] **C19. A change at a place works out its type from a later line (D5).** `name[pos: n] = v`, and a place on the
  way in to a deeper change, on a name whose type a later line settles, as after a generic call: it's a list or an
  array, either changed the same way, refused with the known-type wordings if the later line says otherwise.
- [x] **C20. Types that hold themselves cross the doors (D72),** both ways, from text and from compiled files. A host
  declares one with `#[derive(Wax)]`, through `Vec`, `Option`, `HashMap` or `Box`, and the description names the
  type where it's met again (`HostType::Named`) rather than going on for ever. Copies are made with a list of what's
  left rather than by recursion; at most 256 levels cross (Building rule 1). A host type that can never end is refused
  as a script's is.
- [x] **C21. `_::` (D179).** A group's members are declared `_::name`, a call's handler is `?? _::name` or
  `include _::name`, and a bare `::` is refused with the line, `_` added, as the fix. Messages name members as
  `_::name`.
- [x] **C23. `;` ends a statement holding a slide (D180).** A split slide carries on into lines starting with `|>`,
  indented one level deeper; a missing `;` is refused at the slide's last step with the `;` in the fix; a `;`
  anywhere else is refused.
- [x] **C22. D171 within twice LuaJIT's time** in the full benchmark run: 532 ns against LuaJIT's 285 ns (187%). In a loop of 1,000 different files: about
  650 ns a load this morning; 515 ns with Wax's own type table shared rather than copied and compared again; 474 ns
  with plain crossings read on the spot and an eight-lane checksum.

## Plan from 2026-11-28 (seal opus claude): the Wax rename (D183), D182, D181

- [x] **C24. Wax (D183).** Every package, the command, the Rust and C APIs, messages, comments and docs say Wax;
  scripts are `.wax` and compiled files `.waxc`. Packages: `wax-lang` (the library, used in Rust as `wax`),
  `wax-derive`, `wax-command` (the `wax` command), `wax-language-server`, `wax-to-unio`, `wax-check-all`, `wax-c`
  (C functions `wax_*`, header `wax.h`), `wax-fuzzer`, `wax-bench`. The derive is `#[derive(Wax)]`, with
  `WaxType`, `IntoWax` and `FromWax`. A `.waxc` file starts `WAXC`, and a signed one ends `WAXSIG`.
- [x] **C25. `^` marks a handler that can jump (D182).** `*` after `::` is refused with `^` as the fix, and a `^`
  anywhere but right after `::` is refused as it's read, naming `**` for powers. Messages name a handler as the script
  wrote it, `level_failed::give_up` or `_::give_up` (the design session's first wording change).
- [x] **C26. Comment lines between a split slide's steps (D181).** The slide carries on past them to the next line
  starting with `|>`; a blank line on the way is refused.
- [x] **C27. The design session's two wording changes** of 2026-11-28: handlers named as written (with C25), and
  the missing-`;` example a three-step slide.

## Plan from 2026-11-29 (seal opus claude): speed where Luau's interpreter still wins (Purpose rows)

Before, from `bench/RESULTS.md` at 3db86d9 (Purpose, Wax against Luau's interpreter): word count 125 against 63 ms;
a host's call 40 against 18 ns; loading 69.65 against 10.79 µs; the float list loop 55.48 against 47.57 ms; the
list reversal 91.30 against 87.60 ms; n-body Normal 64.8 ms against Java's interpreter's 61.9.

- [x] **C28. Text-keyed `Dict` lookups.** Three costs, found by profiling: hashing a key copied its first and last
  bytes into small buffers, each copy a call to the system's memory copy (a quarter of the time); `x[key: k] =
  (x[key: k] ?? 0) + 1` looked the key up twice, since any `??` was taken as maybe using `_`, which hid the lookup
  from the one-lookup form; and a key's text was hashed again at every lookup, where now its hash is kept with it.
  Word count Purpose about 59 ms (was 122 by hand), Normal about 24.4 ms (was 26.4).
- [x] **C29. A host calling a script's procedure.** A finished call's stack is kept at its length, refunded and
  charged again exactly as before, with only the new frame's registers zeroed, rather than emptied and refilled with
  zeros every call; the compiled script is borrowed rather than held with an atomic count; a short procedure name
  is compared a word at a time. Patrol's call row about 37 ns by hand (was 40); a call with no door about 24 ns.
  **Why not further:** Luau's 18 ns is one Lua function calling another, since its driver is written in Lua; Wax's
  row is a Rust host calling into a script, which starts a task, checks each argument's type as it crosses, guards
  against a bug in Wax with `catch_unwind`, and converts the result back, about 24 ns, plus about 8 ns for the door
  `step` calls. What's left is spread over those steps, with no single one over a few nanoseconds; halving it would
  take a different host API, not a faster one.
- [x] **C30. Loading from a text of its own, Purpose: what it measures.** It's the first script one fresh process
  loads, timed inside the process. By phases in the benchmark's process: the first load about 90 µs (parsing 12
  lines about 30, checking about 50, compiling about 25); the second about 18 µs; steady loading about 4.4 µs (the
  Normal row, 91% of Luau's). A process that loads one script takes about 65 more page faults than one that loads
  none: the system mapping in, and checking the signature of, each 16 KB page of Wax's code the first time it runs.
  **Why not further:** that's start-up, once per process, not checking. Cutting it means laying the loading code out
  together in the program, with a linker order file, which belongs to each host's own build rather than to Wax, so
  it isn't built. Every check is kept.
- [x] **C31. The float list loop and the in-place reversal.** The float loop was bound by its running total going to
  memory and back for each item, as Luau's is; a `for_each` whose whole body is `total = total + item` is now one
  instruction, `SumItems`, which goes through the rest of the list with the total in hand, counting a step a pass
  and checking each sum as before, and is handled outside the run loop, since a case of its own there slowed `fib`
  by about 6% on the same instructions. Spectral Purpose about 13.7 ms (was about 46 by hand). Setting a list item,
  a key or a field to a plain number or `Bool` now reads the name's own register, with no copy first: fannkuch
  Purpose about 78 ms (was about 85), Normal about 97 ms (was 103).
After, in the full run at 2077535 (means of processes; Luau's interpreter now): word count Purpose 60.00 ms (62.39);
a host's call 40 ns (18); loading Purpose 76.72 µs (13.26), unchanged in kind; the float loop 13.75 ms (46.25); the
reversal 81.81 ms (88.57); n-body Normal 52.99 ms (71.10; Java's 63.24). Every Normal goal met.

- [x] **C32. Reaching a list item's fields (n-body Normal).** A fifth of the time was copying an item's fields into
  registers and back through the system's memory copy, four calls a pair of bodies; a record of up to 16 fields is
  now copied with plain stores. n-body Normal about 50.6 ms (was 64.5; Java's interpreter 61.9, Luau's 69.2). Keeping
  the outer body's fields in registers across the inner loop was weighed and not built: making the view before the
  loop would fail where the plain loop doesn't when the inner loop runs no times, and would count steps
  differently, and it isn't needed now.

## Plan from 2026-11-29, later (seal opus claude): the pandemic simulator, D184's eighth benchmark

A new benchmark, not speed work: where it shows Wax slow goes to the design session, not into the VM.

- [x] **C33. The Wax program and its driver.** `bench/programs/pandemic.normal.wax`; `wax-bench pandemic FILE DAYS
  WARMUPS RUNS` opens the `germs` door, a list of `Germ` records (`#[derive(Wax)]`) from the one table in
  `bench/src/main.rs`, and prints the whole answer, each line's end as `; `. Found on the way and fixed (rule 9): a
  written-out list took "its items are held values" from its first item, so an empty `[]` that came to hold lists
  never freed them, about 4 MB a simulated day; now from its type (test `d14_an_empty_list_frees_the_lists_it_comes_to_hold`).
- [x] **C34. The Luau program and its driver.** `bench/programs/pandemic.normal.luau`, plain Lua, states as strings;
  `bench/drivers/pandemic.luau` is handed the germs as `GERMS`, written by `luau_germs()` from the same table. Same
  600 lines as Wax, and runs on LuaJIT as it is.
- [x] **C35. The harness.** `report.rs`'s `pandemic()`: Wax, Luau, LuaJIT `-joff` and LuaJIT's JIT, Normal only, every
  day's counts checked against `bench/programs/pandemic.answer.txt` first; `--only pandemic` runs it alone. No Node or
  Java version: they'd be new programs, not cheap.
- [x] **C36. `bench/RESULTS.md` re-run** at d097172, every goal still met. Pandemic, Normal, means of processes: Wax
  1,580 ms; Luau's interpreter 1,277 (Wax 124% of it); LuaJIT `-joff` 1,482; LuaJIT's JIT 567. Then one message to
  the design session.

**The germs,** picked so each plays out as D184 says (catchiness, days before symptoms, deadliness, days immunity
lasts): flu 0.3, 2, 0.002, 365, about 92% infected, 27 dead; plague 0.6, 1, 0.3, 400, 3,538 dead, gone by day 140;
cold 0.25, 1, 0.0, 30, still about 700 infected at once on day 200, in waves.

**Where Wax's time goes** (profile, by hand, about 1.55 s a run against Luau's 1.28): about a third under `eq` and
`not_eq` on a person's state, where `show.rs`'s `equal` makes a work list on the heap for every comparison, even with
a plain case on one side; about a third in the system's allocator (new case values such as `State.infected[days: d +
1]` each day, the 10,000 cell lists made daily, and this macOS's allocator reading the clock); about 7% copying a
person's record before a field of it is set while `person = town[pos: i]` still holds it (copy-on-write).

## Plan from 2026-11-29, later still (seal opus claude): speed on the pandemic simulator

Before, at 447f8f4: Wax 1,580 ms, Luau's interpreter 1,277 (124%). By hand, the same machine, means of 5 runs.

- [x] **C37. Comparing a `one_of`'s cases** (439bb08). A third of the time was `eq` and `not_eq` on a person's state:
  `show.rs`'s `equal` put its first pair in a heap `Vec`, a trip to the system's allocator for every comparison. The
  first pair is now compared outside the list. Against a case written out with nothing inside, as `State.healthy`,
  `EqualCase` compares the bits, since such a case is always `PLAIN_CASE` and its number (the compiler and crossing
  both make it so), adding the one unit of work the general comparison counts, so steps are unchanged (test
  `d95_comparing_with_a_case_that_carries_nothing_counts_as_the_general_comparison`). 1.57 to 1.28 s.
- [x] **C38. Fewer trips to the allocator** (425c6aa). Freed rooms of 1 to 8 slots are kept, 16 of each size (about
  4.6 KB a script at most, outside the cap, as the spare texts and number boxes are), and reused by records, cases,
  written-out lists, a list's growth to a small room, and copies; each kept room is exactly the room a new one would
  get, so every charge and refund is the same (test `d14_kept_room_is_charged_as_new_room_would_be`). A copy now adds
  its holders straight from itself, not from a list made for it. The work is out of the run loop (`slots_holding`,
  `grow_list`), since in it `fib` was 3 to 7% slower. More kept rooms bought nothing. 1.28 to 1.18 s.
- [x] **C39. The copy before setting a field (D186).** A name holding a list or record that's never read again from a
  statement on lets its value go just before the first statement that may change something (`plan_early_releases`),
  its register left holding a plain case so freeing it again does nothing. It covers `person = town[pos: i]` in each
  way through `progress` but one, where `person.health` is read after `town[pos: i].state` is set. Proposed off
  (fewer copies are fewer steps and less memory counted); D186 switched it on, with a check: `Shortcuts` in
  `compiler.rs` has `AllButLettingGoEarly`, `Script::load_without_letting_go_early` loads that way, `wax run
  --without-letting-go-early` runs it, and the one command runs every test that way too, against the same expected
  output, while the fuzzer runs every script both ways and fails on any difference, or, where one stops at a limit,
  unless letting go early got at least as far with the same output (`letting_go_early_agrees`). A deliberate mistake,
  letting go one statement too soon, was caught by 299 fuzzed scripts and three of the library's tests. 1.18 to
  about 1.07 s by hand.
- [x] **C40. `bench/RESULTS.md` re-run** at 89c8da4, every goal met, with a before-and-after table. Pandemic, Normal:
  Wax 1,183.79 ms against Luau's interpreter's 1,281.16, 92% (was 124%). Kept rooms inside the heap had slowed
  spectral Purpose about 2% by layout alone, and boxed they cost each new script a trip to the allocator; they're now
  made when first needed and kept out of line (89c8da4). Then D186's run at 5ef49df: Wax 1,086.86 ms against
  1,282.25, 85%, every goal met, the six rows within 1%. One message to the design session each time.

## Plan from 2026-11-29, evening (seal opus claude): `Int` and `HugeInt` (D187, D188), then faster big numbers

- [x] **C41. The renames.** Everything of mine says `Int`, `HugeInt`, `be.Int`, `be.HugeInt` and `not_an_int`: types,
  instructions (`AddInt`, `IntToFloat`), messages ("an `Int`"), the Rust API (`Value::Int`), the C API (`WAX_INT`,
  `WAX_HUGE_INT`, `wax_value_int`, and the `wax_arg` field `as.integer`, since `int` is a C keyword), `bench/`,
  `fuzz/` and this file; prose says "integer" for the type's values. Plain English "whole" stays (the whole
  expression, a number's whole part). The Unio translator still writes Unio's `Whole` and `be.Whole`, which Ralph
  reads. All 35 tests pass three ways; fuzzer, Ralph and the C test pass.
- [x] **C42. The fixed set** (bdb7430, baseline 01b9296 in `bench/BIGNUM-BASELINE.md`): `bench/programs/bignum.TYPE.wax`
  and `.py` (and `bignum.hugeint.gmpy2.py`), Purpose, one operation (adding, multiplying, dividing, powers, showing
  as text) at one size, `run` taking operation × 100,000 + digits; `HugeInt` and `HugeDecimal` at 18, 300 and 3,000
  digits, `Decimal` at 6 and 34. Every engine's checksum must agree before its time counts. `wax-bench report --only
  bignum` runs it alone. Fixed: nothing added, dropped or changed after.
- [x] **C43. Faster big numbers** (34e70bf, 4b28aef, 471bacc, c347aac, ff87459), each fix after a profile, every answer
  the same, tests checking each fast way against the plain one:
  - **Powers of ten kept** once worked out (`decimal.rs` `KEPT`, up to 10^2047; `big.rs` `KEPT_SPLITS`, the text
    splits 10^(9·2^level) to level 17): rounding, counting digits and showing as text rebuilt them every time.
  - **A `Decimal`'s power in 256-bit bounds** (`power_in_wide`): 38 digits kept, cut down for one bound and up for the
    other; when both round alike that's the correctly rounded power, else the exact way.
  - **Dividing `Wide`s without dividing `u128`s:** by a power of ten through a table of reciprocals, and by any
    `u128` by Knuth's algorithm D (Möller and Granlund's reciprocal for each guess), so a `Decimal` divides in 256 bits
    (`divide_in_wide`).
  - **No multiplying by one** to line two `HugeDecimal`s up when their exponents already agree.
  - **Text straight into the text being made,** a short number nine digits at a time with no small strings, and
    `show`'s work list made only when a value has parts.
  - **Powers from the top bit down,** and while they fit 128 bits in plain `u128`s; a long number times a short one in
    a few long rows.
  - **A quick way for `+ - *` and `div`/`rem`** on `HugeInt`s and `+ - *` on `HugeDecimal`s (`small_int_operation`):
    each number looked at once, the same work counted before and after, anything else left to the general way.
- [x] **C44. The fixed set and `bench/RESULTS.md` re-run** at 6baa9e6, every goal met, with the fixed set's before and
  after: 27 of its 40 rows at or below Python's time (was 17). Furthest behind: showing a `HugeDecimal` as text (357%
  and 1,971% at 300 and 3,000 digits, see below), `HugeInt` adding at 18 and 300 digits (187%, 174%), and a 34-digit
  `Decimal` multiplied (154%). Slower than before: `Decimal` adding and multiplying by 1.5 to 4% (alternating runs
  agree), likely the quick way's one check before every number operation; `HugeDecimal` dividing at 18 digits varies
  270 to 360 ms run to run. **Earlier rows:** level or faster (the D155 `HugeDecimal` money sums 94.6 to 81.3 ms),
  except `fib`, which runs none of the changed code but is 2 to 5% slower in alternating runs from 34e70bf on (31.2
  to 31.7 ms at the rename, 32 to 33.9 after), code layout alone; the full runs gave 31.28 ms at ff87459 and 33.50 at
  6baa9e6, against 32.41 before the job. Goal 1 still holds (92 to 99% of LuaJIT's interpreter). Not fixed: guessing at
  layout isn't a fix. One message to the design session.

**Where the gap to GMP comes from,** in plain words: GMP's multiplications at 3,000 digits are about ten times Wax's
speed. GMP keeps 64-bit limbs (Wax keeps 32-bit ones, so four times the small multiplications), runs its inner loops in
hand-written assembly with the processor's carry flags (Wax's are safe Rust, with no `unsafe`, Building rule 2), and
changes numbers in place, where a Wax value is never changed once made, so each operation makes a new number, and each
is counted as steps and memory (D14). Below a few hundred digits most of Wax's time is the interpreter's own: an
instruction, its counting, and a number made and freed. Showing a `HugeDecimal` as text stays behind Python's
`decimal`, which keeps its digits in groups of ten, so text is a copy; Wax keeps them in binary, which is why its
`HugeDecimal` multiplies and divides several times faster, and turning binary into decimal always costs a division
per split. Keeping each number's text with it would hide that, but it's memory the cap wouldn't count, so it isn't
built.

## Plan from 2026-11-29, night (Wax Ngin1 Claude): the commit checker in SPARK

A tool, not the interpreter: `tools/commit-check/`, git's `commit-msg` hook. Its rules are `SPECIFICATION.md` there,
sent to the design session before building. `./build.sh`, `./prove.sh` and `./run-tests.sh` in that folder build,
prove and test it, with the GNAT 16.1, gprbuild 26.0.1 and gnatprove 16.1 already in Alire's cache (`env.sh`).

- [x] **C45. Trailer and old IDs** (2bc2fa0): my commits end `Co-Authored-By: Wax Ngin1 Claude
  <noreply@anthropic.com>`; the 25 commit IDs quoted in this file, `bench/RESULTS.md` and `bench/BIGNUM-BASELINE.md`
  now name the commits they became (`design/commit-ids-before-2026-11-29.md`).
- [x] **C46. The specification** (3db3384, widened in ec6573a): trailers found as git 2.54's `trailer.c` finds them,
  on each of the three versions git could store (comments kept; cut at the scissors line and comments removed;
  comments removed); a line there naming `claude` or `anthropic` must be the one allowed line; and, beyond git (the
  design session's change, Tankun: "Yea"), every trailer-shaped line anywhere naming them must be an allowed line, one
  at most in the whole message, in case GitHub reads co-authors differently. A missing names file refuses everything.
- [x] **C47. The checker, proved at Platinum** (ec6573a): `src/commit_check.ads` states the specification as contracts
  (git's upward scan as the ghost recursive function `Block_Start`), `commit_check.adb` carries it out in loops.
  gnatprove 16.1, `--mode=all --level=2`, cvc5, z3 and alt-ergo: **517 checks, 517 proved, 0 justified, 0 unproved,
  0 `pragma Assume`**: 197 run-time checks, 52 assertions, 204 functional contracts, 55 termination, 9 initialisation.
  Outside the proof only `commit_check_main.adb`: reads the two files (refusing over 1 MiB and 64 KiB), calls
  `Check`, prints the verdict.
- [x] **C48. Tests:** `./run-tests.sh`: 12 messages to accept, 31 to refuse (today's model-name, old-name and
  wrong-key mistakes among them), a missing names file, and 1,000 random messages compared with git itself
  (`tests/compare-with-git.py`): every one the checker accepts has, by `git interpret-trailers`, no wrong trailer in
  any version. 45 of 45 pass.
- [x] **C49. In use in Wax:** `.githooks/commit-msg` and `.githooks/session-names` (`Wax Design Claude`, `Wax Ngin1
  Claude`), `git config core.hooksPath .githooks`; a commit with `Claude Opus 5.5` is refused, and this one went
  through it. `git commit --no-verify` still skips any hook; that's git's, not the checker's.

## Plan from 2026-11-30 (Wax Ngin1 Claude): D209 and D208, then the editor (D189 to D207)

Steps, each committed and pushed: (1) D209 and D208; (2) `.d.wax` files; (3) the language server, a program and a
library (D199), tested through LSP; (4) the VS Code extension in `editors/vscode/`, packaged as a `.vsix`; (5) the
debugger through DAP, with stepping back, tested through DAP. Then Tankun tries the extension, and one message to the
design session.

- [x] **C50. D209 and D208.** `name: Type = value` with `_` for the type assumed from the value, whole (`x: _ = 19`,
  the value's own type, exactly as plain `x = 19` was) or in part (`List<_>`, a fresh type to work out, as D82's
  left-out parts are). Plain `name = value` only changes: with no `name` it's refused, "there's no `name` to change",
  fix `name: _ = value`, and the name is still made, read, so its uses aren't refused too; `mut`/`unused` without a
  type is refused with `: _` as the fix, the name made as if it had it. `_` as a type anywhere else is refused. A
  `\\ Type` note after a making line is read by the lexer as D102's note is, taken by the parser only at the end of
  a making line (refused anywhere else but after `end`), and checked once every type is worked out against
  `TypeTable::written`, as `Float[unit: px per secs]`; a wrong one is refused with the line put right as the fix.
  Converted to D209 with `wax check`'s own fixes: every Wax snippet in the unit tests, `goblin.wax`, the C test, the
  fuzzer's generator, and `bench/programs/*.wax` (only `: _` inserted, so what they run is unchanged). Found on the
  way: the fuzzer closed `for` counting loops with `end \\ for_each`, refused, so 650 of 3,000 "valid" scripts never
  ran; fixed.
- [x] **C51. `.d.wax` descriptions** (`crates/wax/src/host/description.rs`). Writing: `Doors::description(scripts)`
  gives the text, `Doors::write_description(path, scripts)` writes it (the path must end in `.d.wax`), and the C
  API's `wax_doors_write_description`; notes from `DoorOptions::note` / `wax_doors_note`, from a type's own `///`
  comments through `#[derive(Wax)]` (`WaxType::note`), or `Doors::note_type`; values' names from
  `DoorOptions::names`, else the label, else `value`, `value_2`. Reading: `Description::read(text)` (its own lexer
  mode, so `scripts [ … ]` keeps its space, and `parse_description`) gives the same `DoorSignature`s, `HostType`s
  and `HostUnitGroup`s a running host gives the checker, with each name's line; `covers(path)` matches `scripts`,
  `*` any run of characters inside one folder's name. Each door is its description, its `labels` and `pauses` lines,
  then `end` (D210, D213), narrowings as a family whose members each close with `end`. **Chosen here:** types sorted
  by name, then unit groups, then doors in the order opened. Notes and
  names are kept beside a door's signature, not in it, so they never change the key a `.waxc` file is built for.
- [x] **C52. The language server** (`crates/wax-language-server`): a library (`Server::with_doors`, D199) and the
  program, speaking LSP over standard input and output, JSON read and written by its own `json.rs` (no crate with
  `unsafe`). Everything comes from the library: `wax::check::inspect` checks as `check` does and keeps the checked
  program even when refused, and each message carries a `Concern` (`Spacing`, `NotUsedYet`, `General`); the parser
  keeps each `end`'s note (`Script::end_notes`). How it works: a copy of the text has its spacing put right line by
  line, so one line never hides the rest; a line that won't read is set aside as a comment, in turn, so names stay
  known while it's half typed; names are matched to uses by name and block, which D71 makes exact. Doors: the
  `.d.wax` files in the script's folder and every folder above it whose `scripts` covers it; none, the `wax`
  command's own doors (`wax-command`'s new library half), as the Run button runs it; two, the first, with the status
  saying so. Gives: refusals as errors only, fixes as code actions; spacing unmarked on the cursor's line and put
  right by `workspace/applyEdit` when the cursor leaves it; unused names and unchanged `mut`s unmarked while the
  cursor is in their block, or on their line at the top level; suggestions with the wanted type's first (sorted
  `0…`), members after `.`, narrowings, cases, labels inside a call, built-ins from the standard's chapter 8; hover
  with kind, type, first line and `///` note; definition, references, rename (spelling and a re-check, refused if new
  refusals appear; doors, host types and built-ins refused); semantic tokens (keyword, variable, parameter, function,
  method, narrowing, door, type, enumMember, property, number, string, comment, with `mutable`/`declaration`);
  on-type formatting for the indent after Enter and the space after `//`; D208's notes on leaving a line when the
  settings say, and as code actions always. **Wax's own LSP additions:** the editor sends `wax/cursor` {uri, line};
  the server sends `wax/pauses` {uri, lines} (D52) and `wax/status` {uri, text, description}, and answers
  `wax/scriptInfo` {uri}. Tests: `tests/lsp.rs`, 11 that run the program and talk LSP to it.
- [x] **C53. The VS Code extension's files** (`editors/vscode/`, 46208ec): `package.json` ("Wax" by Soclets),
  `extension.js` (the language client, `wax/cursor` on each line change, the pause gutter mark, the doors status in
  the status bar, Run and Debug in the editor's title bar, Auto Save and Unio's colours suggested once each), the
  TextMate grammar, `language-configuration.json`, the Unio Dark and Unio Light themes (Unio D194's colours, D197's
  rule: narrowings and doors in a procedure's yellow), `package.sh`. **Waiting:** Tankun's OK for the npm packages
  `vscode-languageclient` 12.0.0 and `@vscode/vsce` 4.1.1, asked 2026-11-30, before `npm install` and packaging.
- [x] **C54. The debugger** (`crates/wax/src/debug.rs`, `wax debug`). A script compiled for it
  (`compile_for_debugger`: no shortcuts, names keep their values to their block's end) has a `DebugLine { site }`
  at each statement's start, its site holding the line, the procedure and the names in reach with where each lives
  (`Compiled::debug`); a script compiled otherwise has none (tested). The VM hands a `DebugLine` to
  `DoorCaller::debug_line`, out of its loop; the debugger's caller decides there whether to pause, and pausing
  waits on the thread running the script, answering DAP (threads, stackTrace, scopes, variables, setVariable,
  evaluate, continue, next, stepIn, stepOut, stepBack, reverseContinue, pause, disconnect). Changing a name: `mut`
  only; `Int`, `Float`, `Bool` and `Text`, with its unit written and its limits checked by the VM's own `land`; other
  types say "not built yet". Stepping back: every door's answer is recorded while debugging; going back returns
  `DebugAction::Rewind`, the VM stops with `Stop::Rewound`, and the host runs the script again
  (`Debugger::begin_run`, `wants_another_run`) with the recorded answers in the doors' place, quietly, pausing at
  the statement wanted. **Chosen here:** no saved points: going back always runs again from the start; a pause waits
  on the script's own thread, so a game's other scripts carry on when the debugged one runs on a thread of its own,
  and a breakpoint in the top level holds up its loading. `wax debug` speaks DAP on its standard input and output,
  shows `show_msg` in the debug console and reads `ask`'s lines from `input.txt`; a game uses `Debugger::listen(port)`.
  Tests: `crates/wax-command/tests/dap.rs`, 5 through DAP; `crates/wax/tests/debugger.rs`, 2.

## Plan from 2026-11-30, afternoon (Wax Ngin1 Claude): the debugger keeps D203 and D204 in full, D216

Steps, each committed and pushed: (1) D203, a breakpoint hands control back to the host as a pausing door does;
(2) D204 for every type; (3) D216 in the extension; (4) Tankun tries the extension; one message to the design session.
D214 (a script no description covers is checked against `wax run`'s doors) and D215 (a top-level breakpoint pauses
loading) are as built.

- [x] **C55. D203: a breakpoint pauses only its own script.** In a host's call or resume, a breakpoint, a step or the
  end of stepping back makes the VM's `DebugLine` return `Outcome::DebugPaused { site, steps_left }`, saving the task
  as a door's pause does; the call comes back `Called::Paused(task)` and the host carries on. `Script::paused_by(task)`
  gives `PausedBy::Door` or `PausedBy::Debugger`; `Script::resume_debugged(task)` answers what the editor asked since
  and goes on once the editor says so, else gives `Paused` at once, so a game calls it each frame; `Debugger::wait`
  blocks for a host with nothing else to do (`wax debug`). `resume` on a task the debugger paused is refused; `cancel`
  works, its values freed through pause maps the debug compile now records at each `DebugLine` and every call. Only
  the top level still holds its host, inside its load (D215). The editor's requests are answered whenever the host
  calls in; while a task runs, those needing no pause (breakpoints, `pause`, `threads`, `continue`) are answered at
  each statement and the rest kept. **Chosen here:**
  - Each task is a DAP thread: the top level 1, a host's call its task's place plus 2; frame ids carry the thread in
    their high 16 bits. `continue` and the steps let every paused thread go on, as DAP says.
  - Going on after a debugger's pause spends the steps left of that run, not a fresh budget, so a breakpoint never
    changes whether a script runs out of steps (D14, D53). A host's resume of a door still gets a fresh one.
  - Stepping back (D205) without the host's help: at each host call or resume under the debugger, the script's
    memory (`Machine`, now `Clone`) and the task are kept; going back puts them back and runs that call again, quietly,
    with the recorded door answers, to the earlier statement. It reaches back to the host's last call or resume,
    whose result the host has used; further back is refused, unless the host said `Debugger::can_run_again`, as `wax
    debug` does, which then runs the whole script again (as before). Door answers recorded before the last call are
    dropped then, so a long game session's record stays small. Stepping back inside the top level runs the top level
    again inside the load.
  - When the editor disconnects, every paused task goes on and the script carries on without pausing, as in a game
    the debugger leaves; before, it stopped the script.
  - A step that runs past the end of a host's call pauses at the next call's first statement; one over a door that
    pauses carries on when that task is resumed.
  Tests: `crates/wax/tests/debugger.rs` (two scripts on one thread, one paused at a breakpoint while the other runs,
  names, stepping, stepping back within the call and refused past it, the same values when it goes on; cancelling a
  paused task frees everything); `crates/wax-command/tests/dap.rs` (a breakpoint in a call from `calls.txt`, back
  within it and past its start).

- [x] **C56. D204: every type can be changed while paused.** A new value is written as a script writes a value and
  worked out as one: `read_debug_value` reads the paused script again with `proc changed_value -> T` / `return VALUE`
  / `end` after it, keeps only its records, `one_of`s, unit groups and requirements and that procedure, checks it
  with the host's doors and types (`inspect`, ignoring only "not used yet"), compiles it and runs it in memory of
  its own, with no doors (a door call says it can't). The value crosses into the paused script through the name's
  crossing, which the debug compile now keeps for each `mut` name (`DebugName::crossing`), the old value let go of;
  a record kept in registers is set field by field. A ranged name's own `min:`/`max:`, which its written type leaves
  out, are checked by the VM's `land` (a `HugeInt`'s by `numbers::land`). Refusals say "`hp` is `Int`: " and then
  Wax's own words. **Chosen here:** a new value can't use the script's names, procedures or the host's doors: those
  would reach the paused script's own state or the game's, so it's a value, with built-ins and the script's types.
  Test: `d204_every_type_can_be_changed_while_paused` in `crates/wax-command/tests/dap.rs`, a record, a `one_of`, a
  list, a `Dict`, a `Maybe` and a `Float[unit: secs]` changed, and seven wrong values refused, the run then showing
  the new values.

- [x] **C57. D216: Unio's colours under Solarized.** The language server's legend has a third modifier, `unio`, put
  on every coloured piece while the setting `unioColours` is on (off unless the editor says), and when it changes
  the server asks the editor to colour again (`workspace/semanticTokens/refresh`). The extension sends
  `wax.unioColoursUnderSolarized` (on by default) as `unioColours`, and its `configurationDefaults` give
  `editor.semanticTokenColorCustomizations` rules for `[Solarized Dark]` and `[Solarized Light]` only, each
  `KIND.unio:wax` in Unio D194's colours, the same as the Unio themes'. **Chosen here:** the modifier, so the setting
  can turn off a default VS Code can't make depend on a setting, and nothing is written into the user's own
  settings. The modifier is declared in the manifest. Extension 0.2.0, with `try/tour.wax` for trying it. Test: `d216_unio_colours_under_solarized_follow_the_setting`.

- **Speed after C55 to C57** (`bench/RESULTS.md`, 2026-11-30 afternoon): every goal met. Measured old (990547b)
  against new side by side: fib, n-body, loading from the same text, from a text of its own and from a `.waxc`
  file, and resuming are the same within noise. Fixed on the way: `Script::run` read the script's text on every run
  (checking a `.waxc` file's text as UTF-8 each time), now only when the debugger works out a value; settling a
  pause copied the procedure's name; loading under no debugger skips the debugger's loop. A host's call into a
  script was 3 ns slower (41 against 38 ns, `call_each`) until calls and resumes with no debugger took a route of
  their own (`drive_without_debugger`), checked right in `call_values` and `resume_with_value`: now 38 against 38.
  Bisected: not the script's size, the task's new field, the VM's `DebugLine` arm or `Outcome`'s new case, or `Clone`
  on the heap; the shared `act`/`drive`/`run` route itself.

- [x] **C58. What Tankun found trying the extension** (2026-11-30), each fixed: `_` where a type goes coloured as a
  type, and a `for` line's name called its counter on hover, a `for_each`'s its item and position (the standard's
  words); the debugger's names open at once (`presentationHint: locals`); where a type goes (after `->`, a
  parameter's `:`, a making line's `:`, inside `List<`) the dropdown has only types, with `_` on a making line; no
  grey text from other extensions such as Copilot in `.wax` files (`editor.inlineSuggest.enabled` off for `[wax]`,
  D198); a procedure, door, built-in, narrowing or method picked from the dropdown comes with `()`, the cursor inside
  when it takes values (D60, `len` without); Enter after a line that opens a block writes its `end` under it unless
  the block has one (D102's "the language server writes when it closes a block"). **Chosen here:** the last two, as
  D60 and D102 imply; told to the design session.

## Plan from 2026-12-01 (Wax Ngin1 Claude): editor support that knows where the cursor is, with D217

Steps, each committed and pushed: (1) D217; (2) suggestions from the parser and checker, every place in the prompt,
tested through LSP from half-typed scripts; (3) outline, signature help, folding, highlighting uses, formatting a whole
file, workspace symbols; (4) packages for Intel Macs, Windows and Linux (ask Tankun before any download); (5) the
debugger following a game's many scripts; (6) Tankun tries it; one message to the design session.

- [x] **C59. D217: the past before the host's last call is look-only.** While debugging, a script keeps every door's
  answer (no longer trimmed) and what the host did to it (`HostAction`: calls with their arguments, resumes with their
  values, cancels). Stepping back before the host's last call or resume, in a game, gives `Order::Past(at)`: the
  script builds a replay (`look_back`), loaded again with a quiet debugger (`Debugger::quiet`: no editor, sends
  nothing, never calls a real door, never holds a load) that replays the actions with the recorded answers and stops
  at the statement with that count, or at the present's first, whichever is first; a stop in the top level is kept
  (`top_pause`). The editor's requests about that thread are answered from the replay (`answer_from_past`): frames
  say "(the past, look-only)", `setVariable` is refused, `next`/`stepIn`/`stepOut` replay again from the stop in that
  mode (`PastStep`), stepping back goes further back, and `continue`, or a step reaching the present, comes back to
  where the thread is paused (`Present`). `wax debug` (`can_run_again`) reaches anywhere as before. **Chosen here:**
  the past is shown on the thread being stepped back, whichever task the past statement belonged to; each move in
  the past replays from the load, which is exact (D50) and needs no saved points. Test:
  `d217_the_past_before_the_hosts_last_call_is_look_only`.

- [x] **C60. Suggestions from the parser and checker** (D194). `wax::check::cursor::at(source, line, column, doors,
  types, units)` gives a `CursorPlace`: the script is read with `CURSOR` (U+E000, a name only in the lexer's cursor
  reading, `lex_for_cursor`) where the cursor is, the word being typed left out, the rest of the line left out and
  what it leaves open closed (brackets, a type's `<`, braces, text); a comment or plain text gives `None`.
  `parse_for_cursor` reads it as a name, or as a type where one goes, and a block with no `end` yet counts as closed
  where its body ends; a line holding only the cursor at a block's depth, or in a `match`'s, `otherwise`'s, record's
  or `one_of`'s body, gives that block's words (`Script::cursor_closers`: `elif`/`else`/`end`, `end`, `case`, `case`
  and `include`, `proc`). The checker notes the place wherever it meets the cursor (`check/cursor.rs`): a value
  (with the wanted type, and a call's labels not given yet), a line's start (the keywords its block allows: `return`
  and `fail` in a procedure, `break` in a loop, `instead` in an `otherwise`'s case, the declarations at the top level),
  a value's members (fields, facts, methods; Wax's for `Text`, lists, arrays, `Dict`s), a word's narrowings, a
  `one_of`'s cases (those not handled yet after `case`), a record's fields not given yet, a type (`_` only where a
  name is made, D209), and in text's braces names or a name's fields and facts (D12, D28); each with the names in
  reach and their types. Lines that don't read are set aside in turn; a call being typed doesn't count as leaving
  arguments out. The language server's `complete.rs` turns it into items: what fits first, a call with its `()`,
  `range` with `[ ]`, `pi` as it is; where a value goes nothing that gives nothing (D70) and no `true`/`false`/`not`
  unless a `Bool` fits; at a line's start `mut` names and what gives nothing. Test:
  `d194_suggestions_know_where_the_cursor_is`, every place from the prompt, typed as a person types it.
  **Chosen here:** where a value goes, names and values of other types stay in the list below what fits (D194's
  "nothing left out"), since `name.len` or `Enemy[…].hp` can still become what's wanted; only what can never be a value
  there is left out. `fmt`, not among the standard's built-ins (chapter 8), is gone from the server's list.

- [x] **C61. The rest of the editor** (`crates/wax-language-server/src/features.rs`): the outline
  (`documentSymbol`: procedures, records and `one_of`s with their fields, methods and cases, and the top level's names,
  each to its `end`, in the order written), folding (every block to the line before its `end`, from the parser's new
  `Script::block_lines`, and runs of comment lines), every use of the name under the cursor (`documentHighlight`,
  where it's made marked as written), the whole file's spacing put right (`formatting`, D196's fixes), signature help
  (the called procedure's or door's first line with the parameter the cursor is at picked out, from the cursor
  reading's `CursorPlace::call`, and its labels and `///` note), and finding a name in every `.wax` script of the
  workspace (`workspace/symbol`, `.d.wax` aside, an open one as the editor holds it). Six tests through LSP.

- [x] **C62. One debugger follows a game's many scripts** (D202, D203). The debugger's state is split: what's each
  script's (`ScriptState`: name, file, statement count, record of door answers, stepping, stepping back) is kept by
  the script's number, which `load_for_debugger` gets from `Debugger::add_script` (the first not loaded since
  `begin_run`, so a host that loads its scripts again in the same order finds the same numbers). Threads are numbered
  by script: script `n`'s top level is `n * 1024 + 1`, its tasks after it (script 0's are 1, 2, … as before).
  Breakpoints are kept by the file the editor set them in and matched to a script by its path, or a path ending in its
  name; a request about another script's paused task waits for that script to be polled (`answer_editor`, `hold`).
  Stepping back inside one script's top level runs only that one again (`begin_script_run`). Test:
  `d202_one_debugger_follows_a_games_many_scripts`, two scripts with breakpoints in their own files, paused and gone
  on apart.

- [x] **C63. The extension for every kind of computer** (D193): `editors/vscode/package.sh [darwin-arm64 |
  darwin-x64 | win32-x64 | linux-x64 | all]` builds Wax's language server and `wax` for each and packages
  `wax-<target>.vsix`: Intel Macs with Rust's `x86_64-apple-darwin`, Windows with `x86_64-pc-windows-gnu` linked by
  Homebrew's `mingw-w64`, Linux with `x86_64-unknown-linux-musl` linked by Homebrew's `zig` (`zig-linux-cc.sh`, with
  `-C link-self-contained=no`, so zig alone gives the start-up code), a program needing nothing from the system. The
  three Rust targets were added with Tankun's OK (2026-12-01). The extension finds `.exe` names on Windows and makes
  its programs runnable again on macOS and Linux, since a `.vsix` is a zip. **Run here:** the Intel Mac build, under
  Rosetta. **Not run here:** the Windows and Linux builds, which need Windows or Linux (or Wine, or a Linux image, a
  download) to run; they're built, linked and packaged, and `file` shows each the right kind of program.

## Plan from 2026-12-19 (Wax Ngin1 Claude): D218 to D233

Steps, each committed and pushed: (1) the bracket change, D228 to D232, through everything that reads, writes or
shows Wax; (2) D233, methods with `|>`; (3) D218 to D227 in number order, D226 in the host's own tests and D225's marks
in the language server; (4) Tankun tries a new `.vsix` with a tour of the brackets and `|>`; one message to the design
session.

- [x] **C64. The bracket change** (D228 to D232). The lexer reads `{ }` as a bracket outside text (a line carries on
  inside it) and leaves the space before a `:` to the parser, which knows what it gives: `type_colon` wants one space
  (a name being made, a field, a parameter, a case's declared value), `value_colon` none (a label, a field built, a
  type's setting or blank, a `Dict` pair, a type parameter's `: any.type`). Parameters are in `( )`, each with its own
  type (D229); lists after a word in `{ }` (`labels`, `defaults`, `handles`, `meets`, `labels.any_order`, `scripts`,
  failures after `!`); a case's values in `{ }` declared, built and taken out (D231); records, cases and `Maybe.some`
  built with `{ }`; lists, `Dict`s, `{all: …}`, `{}` and `{:}` in `{ }`; `range(…)` a call (D232). Every old form is
  refused with the new one as its fix, the line put right where it's on one line. Values show as written: lists,
  records and cases in `{ }`, an empty `Dict` as `{:}` (D100). The host's `.d.wax` writer, the formatter (now also
  putting a `:`'s space right, from the parser), the fuzzer's generator, the language server (suggestions insert
  `range($0)`, `Enemy{$0}`, `Maybe.some{value: $0}`; declarations shown with ` : `), the extension's grammar and
  brackets, the tours, every script and test snippet of mine, the C test: all converted, the snippets with a converter
  checked first against the design session's own conversion of all 44 tests (identical). Fixed on the way, needing no
  question: `wax-bench lines`'s generated script, invalid since D209, and `Wide::divide_ten_to` overflowing its unused
  last scale for a power over 38 (a debug build's test stopped on it). **D219's `any.type`** is read too, since the
  tests use it; a bare type parameter is refused with `: any.type`, or `: any.unit` where it's in a `unit:` slot, as
  the fix.
- [x] **C65. Methods with `|>`** (D233). A `|>` step whose name is a method of the value on its left is read as that
  method's call; a `;` ends a statement with two or more `|>` and is refused after one; `??` and `?` can follow a
  slide's last step. **Chosen here:** where a plain procedure and a method of the left value's type share a name, the
  method is called (Wax's own `add`, `remove`, `has` and `split` included, by the value's type); the "one or two calls
  are written as calls" rule (D22) counts only slides with no method in them. After `.` the dropdown offers fields and
  facts; after `|>` the left value's methods first, then the procedures that can take it.

- [x] **C66. Units to be filled in** (D218 to D221). `?U` in a type's `unit:` slot, alone, in a rate (`?U per secs`)
  or as a point (`?U.point`); `<?U: any.unit>` or `<?U: time>` (a unit group) says what it takes, a bare `<?U>` or
  `<?Item>` refused with the fix. Inside, `?U` is a unit of its own: D120's and D121's rules work through it, checked
  once in the body. Each call works its units out from the arguments (a unit variable, bound as the types match), a
  group's limit is checked at the call, and each instance has the real unit in place of `?U`. `value to ?U` gives the
  plain number; `value to secs` under `<?U: time>` gets its factor in each instance. **Chosen here:** a rate never
  fills in `?U` ("stands for one unit", refused at the call); measuring a filled-in unit in a named one gives a
  `Float` whatever the unit, since the body is checked once; adding or comparing `?U` with a named unit is refused, as
  different units are, since which is finer isn't known in the body. **Not designed yet:** `<?U: time>` filled in
  with `frames`, measured `to secs`, which has no fixed size (D221 lets the body do it): stops at the call.

- [x] **C67. Generic records and `one_of`s** (D222). Their type parameters in `< >` after the name, as a
  procedure's; each filled in becomes a record or `one_of` of its own, made once for the same types
  (`TypeTable::filled_in`), from the one declared, whose own types are its parameters. Building one works its types
  out from its values, or takes the name's written type; `Pair<Int, Text>` is written with its types unlabelled, as
  `List<Text>`; two filled in match when their types do; once checked, every type is settled into one type for the
  same types, so the compiler and the VM see plain records. A method of a generic type has the type's parameters as
  its own, and is found through the one declared. A requirement on a type parameter is checked where a value is
  made. **Chosen here:** `Timer<?U>` in `Timer`'s own methods writes its unit parameter in `< >`. **Not designed
  yet:** a named unit there, as `Timer<secs>`, since nothing says how a filled-in unit is written in `< >`.

- [x] **C68. Lending** (D223 to D225). Any procedure's parameter can be `mut`; a call lends it a mutable variable, or
  a part of one a change can reach (a field or an item, any depth, no `Dict` key on the way): the part is taken out
  before the call, its other arguments worked out first, and the new value set back where it sat (`part_homes` in
  the compiler); a method on a place is the same lending. Nothing else in the call can reach what's lent (refused),
  nor can the procedure reach a top-level variable it's lent (D165's check, now for every `mut` parameter and for a
  part's variable). A procedure leaves each `mut` parameter's value where it came in; the caller takes it back after
  the call, or, when the call failed, frees it and keeps what it had (D224: all or nothing, at the cost of the copy
  a change makes anyway). D225's editor marks: the language server sends `wax/changes` with each lent argument's
  place, which the extension underlines, dotted, with a note on hover. **Chosen here:** more than one part of a
  variable lent to one call stops as not built yet; a `mut` handler parameter stays not designed (D225 is about
  procedures).
- [x] **C69. The host calls methods and generics** (D226). A method by its type and name, `Enemy.take_damage`, the
  value first; each `mut` parameter's changed value comes back with `Script::changed_values()` after a call that
  finishes (none after a failure), and from C with `wax_script_changed_count` and `wax_script_changed`; a generic
  procedure's instance is picked by the host's arguments. **Not built yet:** a host calling a generic procedure with
  types no call in the script fills it in with, which needs an instance made, and compiled, after loading.
- [x] **C70. A unit never changes which number types mix** (D227): an `Int` with a unit goes into a `Float` with one
  only written out, its own unit or another of its group, refused with the number's `.0` as the fix.

**Not built yet:** nothing of D218 to D233 beyond what's named above. `d135_mut_is_changed` expects `["Gem"]` for a list, where D100 and the
standard (chapter 6, "Filling in text") show `{"Gem", "Key"}`: built as the standard says, the test sent to the
design session.

**For the design session's message:** D232's example `for_each i in range(from: 1, to: 3)` is refused by D172 (kept,
as the standard's chapter 5 has it); `goblin |> hit(5) |> heal(2);` in D233 calls `heal` on what `hit` gives, so a
`mut` method that gives nothing can't be chained (built as written); `frames` filling a `<?U: time>` measured `to
secs` (above); D227's example writes `Decimal[unit: secs]`, but units on a `Decimal` were still open (batch 3 of
2026-11-25), so they still stop: is D227 deciding them?

## Questions for the design session

Sent 2026-11-25 (batch 1 of this session, 21 questions): all answered by D119 to D129 and built, and n-body's Normal
program is rightly the one written with D62's direct changes.

Batch 2, sent 2026-11-25 after C12 (C7 to C10's first three were answered by D130 to D132):
- D108: a negative power of an `Int` only known while running is a failed check (built), as D89 treats an empty
  separator.
- D107: `clamp` with `low:` above `high:` (stops). (D109's `atan2` of (0, 0) is answered by D133.)
- D91 lists the declarations `///` goes on; a name made inside a block isn't among them (stops).
- A comment after code inside an open bracket, as `foo(a, // the first`: D91 allows a comment line there (stops).
- (Answered: D134 for the angle built-ins' units; D121's example was a slip, noted under it.)
- An `Int` with a unit becomes a `Float` only when its unit changes: `w: Float[unit: secs] = 2000 ms` passes but
  `= 2 secs` is refused, as a plain `Int` into a `Float` is (D16). Is that wanted, or should the second pass too?
- (Answered: D149, maths measured with `to` is bracketed, built.)
- Multiplying or dividing units into a unit with no written form, as `px * px` or a rate over a rate, and maths on
  points other than adding and subtracting a span (stop).
- D131: two handlers brought into one `otherwise` that both have a case for a failure the call can't give: refused
  as handled twice (built), though neither case can run.
- D111 says Wax follows Cyborg on "prefixes"; Wax's units have none, and nothing says what a prefix is in Wax.

Batch 3, sent 2026-11-30 (`.d.wax`): all answered by D210 to D213 and built. A door is a procedure description
(D210) with its `labels` line and a `pauses` line (D213), closed by `end` with nothing in it, family members too;
names as proposed (D211). A door's `defaults` line, which D210 allows, stops with "not built yet", since a host
can't yet give a door a default.

For the final message (not sent yet): a script no `.d.wax` covers is checked against `wax run`'s doors, as the Run
button runs it (D200), where D192 says its door calls aren't checked; D192's "note" for such a script is a status
line, since D206 has no marks but refusals; a breakpoint in the top level holds up loading; a pause waits on the
script's own thread.

Sent 2026-11-30, 18:15, the debugger job's one message: D203, D204, D216 built; the choices in C55 to C58; what
Tankun found (C58); what the editor still lacks (outline, signature help, folding, highlighting uses, formatting,
workspace symbols, a parser-based dropdown, other platforms' packages, one debugger for a game's many scripts), since
Tankun found the IDE support poor and will have the design session write a prompt for it; and one question: whether
stepping back in a game should go further back than the host's last call, as a look-only view.

## What Ralph can't compare yet

Ralph has no `Float`, lists, `for each`, `.len`, dividing or the biggest `Int`s built yet, so the comparison covers
`Int` maths and overflow, `Bool`, `Text`, `&`, `be.Text`, `be.Int`, comparisons, logic, `if`, `while`, procedures
(with and without parameters), comments and `show_msg`. 2 of the 14 tests and every fuzzed script match. Wax's
dialect alone has: comparing texts (D64), text by graphemes (D65, D66), `unused` parameters (D61), deeper changes
(D62), and everything with records, `one_of`, `Dict` and failures.

Sent 2026-11-25 on its own: whether D57's "loading each from a text of its own" counts as met within twice Luau's
time, since Wax type-checks before running and Luau doesn't (recommended), or the reader, checker and compiler get
the rework (names as numbers, trees in one block) that closing the rest needs.

Batch 3, sent 2026-11-25 after C13 with the draft wordings:
- How a whole-valued `Decimal` shows: built as D125 reads, with the places it keeps, so `d: Decimal = 3` shows `3`
  and `3.0` shows `3.0`, unlike a `Float`'s `3.0`.
- Converting a `Float` to a `HugeInt` or `HugeDecimal`: D126 lists neither (stops as not designed).
- `be.Decimal` on text with more than 34 digits rounds them, as decimal128 does; a number written in the script with
  more is refused. A text whose number is past a `Decimal`'s range fails with `not_a_number`.
- `be.Float` on a `HugeInt`, `Decimal` or `HugeDecimal` past a `Float`'s range fails with `too_big` (D126 says only
  "to the nearest `Float`").
- Units and limits on a `Decimal` or `HugeDecimal`: D115 gives them to a `HugeInt`, and nothing says whether decimals
  take them (stops).
- A `HugeInt` with a unit measured in a coarser one, as `450 cents in dollars`, which isn't an integer: an `Int` gives a
  `Float` there, which a `HugeInt` doesn't mix with (stops).

## Not designed yet: every stop left in the code

- a host calling a generic procedure, which would need its types worked out from the host's values (D161)
- a host calling a method (D164)
- `mut` on a parameter other than a method's first (Unio D130's parameter words); a method that changes its value
  called on something other than a variable, or able to fail (D165)
- a `\r` that isn't right before a line break
- a comment after code inside an open bracket
- a `///` before a name made inside a block
- a `Dict` key that isn't a `Text`, an `Int` or a `Bool` (chapter 6: not decided)
- a handler used inside its own cases
- maths on units whose answer's unit has no written form, as `px * px`, and maths on points beyond `±` a span
- a `clamp` whose `low:` is more than its `high:` (it stops while running too)
- converting a `Float` to a `HugeInt` or a `HugeDecimal`, which D126 doesn't list
- units and limits on a `Decimal` or `HugeDecimal`
- a `HugeInt` with a unit measured in a coarser unit, which isn't an integer

## Not built yet

- A generic procedure filled in with more than 10,000 sets of types, or with types nested more than 100 deep, as
  one calling itself with a list of what it was given (D161).
- More than 65,000 top-level names used by procedures, registers in one procedure, or constants.
- Blocks nested more than 48 deep, and values nested more than 160 deep in one statement (bounded so that reading a
  script can't overrun the host's stack).
- Values nested more than 256 deep crossing between a host and a script (D72), counting every list, `Maybe`, record
  and case: Wax copies them without recursion, but the host's own code drops, copies, compares, prints and converts
  a `Value` one level at a time on its stack, about 2 KB a level in a debug build.
- The language server (D47): an empty package, as the prompt says.

## Draft wordings

Refusals, failed checks and stops whose wording no decision gives, drafted in Unio's layout (Unio D54): `what:` says
what's wrong, `why:` gives the rule once. Where a fix can be shown as a whole line, `fix:` stands in place of `what:`
(Unio D101), as for indentation, spacing, a `return`'s header, a `mut` that goes or one that's missing; those are
marked.

**New on 2026-12-19 (C64, C65), not sent yet:**
- refused, an old bracket after a word, as `labels [ … ]`, `! [too_low]`, `meets [ … ]`, `hurt[amount : Int]`, `case
  hurt[amount]`: fix: the line with `{ }` — what: {what} is listed in `{ }`
  - why: `{ }` lists the parts of something; `[ ]` only says which one, as `xs[pos: 1]`.
- refused, `proc heal[…]`: fix: the line with `( )` — what: a procedure's parameters go in `( )`
  - why: `( )` holds a procedure's parameters, and its arguments at a call; `[ ]` only says which one, as `xs[pos: 1]`.
- refused, `proc tick()`: a procedure that takes nothing has no `( )`: it's written `proc tick`
  - why: `( )` holds the values a procedure takes, and this one takes none; a call still writes `( )`.
- refused, grouped parameters `(hp, amount : Int)`: fix: `(hp : Int, amount : Int)` — what: the parameter `hp` has no
  type
  - why: each parameter gives its own type, as `hp : Int, amount : Int`; parameters aren't grouped.
- refused, a `:`'s spacing: fix: the line put right — what: this `:` gives a type, so it has a space on each side /
  this `:` gives a value, so it has no space before it
  - why: a `:` giving a type has a space on each side, as `name : Text`, and one giving a value has none before it, as
    `by: 10`.
- refused, `Enemy[name: "Gob"]`: fix: with `{ }` — what: `Enemy` is built with `{ }`
  - why: `{ }` holds a record's or a case's values, each named, as `Enemy{name: "Gob", hp: 30}`; `[ ]` only says which
    one, as `xs[pos: 1]`.
- refused, `xs{pos: 1}`: fix: with `[ ]` — what: an item is reached with `[ ]`
  - why: `[ ]` says which item, as `xs[pos: 1]`; `{ }` lists the parts of something.
- refused, `[1, 2]`: fix: `{1, 2}` — what: a list is written in `{ }`
  - why: `{ }` lists the parts of something, as a list's items, `{1, 2, 3}`; `[ ]` only says which one, as
    `xs[pos: 1]`.
- refused, `range[…]`: fix: `range(…)` — what: `range` is called with `( )`
  - why: `range` gives back a run of numbers, so it's called as a procedure is, as `range(from: 1, to: 3)`.
- refused, `<?Item>`: fix: `<?Item: any.type>`, or `: any.unit` in a unit's slot — what: `?Item` doesn't say what it
  takes
  - why: a type or unit to be filled in says what it takes after `:`: `any.type`, `any.unit`, a requirement, as
    `Number`, or a unit group, as `time`.
- refused, `goblin.is_alive()`: fix: `goblin |> is_alive`, bracketed where more is around it, with `;` when the line
  then has two `|>` — what: `is_alive` is a method, so it's called with `|>`
  - why: `|>` gives the value on its left as a method's first argument; `.` only reads fields, facts such as `.len`,
    families and narrowings.
- refused, `is_alive(goblin)`: fix: `goblin |> is_alive` — what (the design session's): `is_alive` is a method of
  `Enemy`, so it's called on one, as `goblin |> is_alive`
  - why: a method is called with `|>`, which gives it the value on its left first.
- D180's three `;` refusals now say "a statement with two or more `|>`" in place of "a statement holding a slide".

**New on 2026-11-28 (C25, C26), sent to the design session:**
- refused, `*` as a jump mark: fix: the line with `^` in its place, as `level = load_level(name) ?? _::^give_up`
  - why: `*` only multiplies; `^` after `::` says a handler can `return`, `break` or `fail`.
- refused, a `^` anywhere but right after `::`: `^` marks a handler that can jump, right after `::`
  - why: `^` says a handler can `return`, `break` or `fail`, as `?? _::^give_up`; a power is written `**`, as `2 ** 3`.
- refused, a blank line in a split slide: this blank line is inside a split slide
  - why: a slide carries on to the line starting with `|>` and reads as one block, with comment lines between its steps but no blank line.
- The jump mark's existing refusals now say `^`: "`_::give_up` can `return`, `break` or `fail`, so it's marked
  `_::^give_up` where it's used", "… so it takes no `^`".

**New on 2026-11-27 (C19 to C23), sent to the design session:** C23's, for D180:
- refused, a missing `;`: fix: the slide's last line with `;` added, as `x = 3 |> doubled |> doubled |> be.Text;`
  - why: `|>` points on to the next step, so a `;` says where the slide ends.
- refused, a `;` on a statement with no slide: fix: the line without it
  - why: the end of a line ends a statement; a `;` marks where a slide ends, since `|>` points on.
- refused, a `;` inside brackets or with more after it: a `;` comes only at the end of a statement holding a slide
  - why: the end of a line ends a statement, and a `;` marks where a slide ends; two statements never share a line.

C21's, for D179:
- refused, a bare `::`: fix: the line with `_` before the `::`
  - why: `::` reaches into a group, so something always stands on its left: the group's name, or `_` for the one assumed from where it stands.
- refused: a handler group holds only handlers, each `_::name` / a unit group holds only units, each `_::name`
  - why: a handler group's (a unit group's) members are written with the `_::` that reaches them from inside it, as `_::start_over` (`_::cents base`).
- Every message naming a member writes it `_::name`, as "`level_failed` has no handler `_::begin_again`".

C19 reuses the wordings a change with its type known already has. C20's, for D72:
- refused, as a script loads with the host's types: the host's `{name}` holds itself with no way for a value to end
  - why: (the script's own: a type can hold itself only where a value can end, …)
- refused, a host's call: argument {n} of `{procedure}` is nested more than 256 deep, too deep to go into a script
- refused, a resume: this task was resumed with a value nested more than 256 deep, too deep to go into a script
- host's mistake, a door's value: a door gave a value nested more than 256 deep, too deep to go into a script
- check failed, a script's value going to its host: this value is nested more than 256 deep, too deep to go to the host
  - why: a value reaches its host as a copy, which the host's own code goes through one level at a time on its stack, and that holds only so many.

422 wordings, taken from the code by `crates/wax-check-all/wordings.py` on 2026-11-26, after both of the design
session's reviews (`design/wording-review-2026-11-26.md` and `-26b.md`) were built. The ones marked **(changed
2026-11-26)** differ from the list the first review read (60d4717), as that review and D157, D158 and D115 changed
them. The 29 marked **(new since the second review)** came after it, and were sent to the design session: refusals for
what a type parameter's requirement doesn't allow, and the C API's host mistakes as the second review reworded them.
`{…}` stands for what the message fills in; a `why:` held in a constant (as an `Int`'s and a `Float`'s range) isn't
picked up by the script, so it doesn't show here.

**`crates/wax/src/check/calls.rs`**

- refused: this isn't a procedure, so it can't be called
  - why: `( )` calls a procedure.
- refused: this is a chain of {length} calls, each inside the next, and three or more are written as a slide
  - why: a slide reads in the order it runs, as in `points |> double |> be.Text |> show_msg`.
- refused: `{word}` is a variable, not a procedure, so it can't be called
  - why: `( )` calls a procedure.
- refused: `sqrt` takes a `Float`, but this is {found}
  - why: `sqrt` gives a `Float`'s square root; a number written with a point, as `9.0`, is a `Float`.
- refused: a `range` is written with `[ ]`, as in `range[from: 1, to: 3]`
  - why: `( )` calls a procedure, and a range runs nothing.
- refused: there's no procedure or door named `{word}`
- refused: `{word}` has no narrowing `.{narrowing}`
  - why: `{word}` takes an angle in `rads`, `degs` or `turns`, as `{word}(90 degs)`, or a plain `Float` in radians.
- refused: `{word}` takes a `Float`, but this is {found}
  - why: angles and `lerp` work on `Float`s; a number written with a point, as `2.0`, is a `Float`.
- refused: `{word}` takes values of one type, but this is {right} and the first is {left}
  - why: `Int` and `Float` don't mix quietly: `be.Float(…)` turns an `Int` into a `Float`.
- refused: `{word}` takes an angle, but this is {found}
  - why: an angle is in `rads`, `degs` or `turns`, or a plain `Float` in radians.
- refused: `{word}` takes values of one type, but this is {right} and the first is {left}
  - why: the two are `Float`s of one unit group, or both plain.
- not designed yet: a `clamp` whose `low:` is more than its `high:` isn't decided yet
- refused: `{word}` is only ever one of its kinds
  - why: `{word}`'s narrowings are {}.
- refused: `{word}` has no narrowing `.{narrowing}`
  - why: `{word}` has no narrowings.
- refused: `{word}` has no narrowing `.{narrowing}`, so there's no `{full}`
  - why: `{word}`'s narrowings are {}.
- refused: `{name}` has no narrowing `.{narrowing}`
  - why: `{name}` can't be narrowed further.
- refused: `{name}` takes one value, with no label
- refused: `{name}` has no label `{}:`
  - why: a call writes the labels its procedure declares, and no others.
- refused: this argument needs its label, `{label}:`
  - why: a call writes every label its procedure declares.
- refused: `{name}` doesn't take this many arguments
- refused: this argument is given twice
- refused: this call leaves out `{label}:`
  - why: a call writes every label its procedure declares, unless the label has a default.
- refused: `{name}` takes {} argument{}, but this call gives {}
- refused: `be` is narrowed by the type the value becomes, as in `be.Int`
  - why: `be.Type(value)` converts a value to a type.
- refused: there's no conversion to `{target}` **(changed 2026-11-26)**
  - why: `be` converts to `Text`, `Int`, `Float`, `Bool`, `HugeInt`, `Decimal` and `HugeDecimal`; other values are built as they're written.
- refused: there's no `{full}`
  - why: `be`'s narrowings are `be.Text`, `be.Float`, `be.Int`, `be.Bool`, `be.HugeInt`, `be.Decimal`, `be.HugeDecimal`, `be.Decimal.shown` and `be.Decimal.nearest`, and `.floor`, `.trunc`, `.ceil`, `.nearest` and `.nearest.even` after `be.Int` or `be.HugeInt`.
- refused: there's no conversion from {found} to a `Bool` **(changed 2026-11-26)**
  - why: a number is compared, as `n not_eq 0`, for a `Bool`.
- refused: this is already a `{target}`, so `be.{target}` does nothing **(changed 2026-11-26)**
  - why: it gives back the same value, so the `be.` can go.
- refused: there's no conversion from {written} to a `Bool` **(changed 2026-11-26)**
  - why: `be.Bool` reads `"true"` or `"false"` from text; a number is compared, as `n not_eq 0`, for a `Bool`.
- refused: there's no conversion from {written} to a `Float`
  - why: `be.Float` turns an `Int` into a `Float`.
- refused: `{full}` takes a `Float`, but this is {written}
  - why: `.floor`, `.trunc`, `.ceil`, `.nearest` and `.nearest.even` say how a `Float`'s fraction goes.
- refused: `be.Int` on a `Float` needs to say how the fraction goes **(changed 2026-11-26)**
  - why: the ways are `be.Int.floor`, `be.Int.trunc`, `be.Int.ceil`, `be.Int.nearest` and `be.Int.nearest.even`.
- refused: there's no conversion from {written} to an `Int`
  - why: `be.Int` reads an `Int` from text, and turns a `Float` into one with `.floor`, `.trunc`, `.ceil`, `.nearest` or `.nearest.even`.
- not designed yet: calling `{}`, which changes its value, on something other than a variable isn't decided yet
- not designed yet: `{}` changing its value and able to fail, which leaves the variable it's lent undecided isn't decided yet
- refused: {found} has no method `has`
- refused: `.has` takes `key:` and its value
- refused: `{name}` splits a text, but this is {found}
- refused: `{name}` takes `by:` and the text to split at
- refused: this splits a text by an empty text **(changed 2026-11-26)**
  - why: an empty text is never found between two pieces; `for_each` goes through a text's characters, as `for_each letter in name`.
- refused: {found} has no method `{}`
- refused: `.add` takes the item, then `pos:` or `offset:` when it goes at a place
- refused: `.add` takes the item to add
- refused: `.remove` takes `pos:` or `offset:` and its number
- refused: `.remove` takes `key:` and its value
- refused: an `Array` has no `.{}`
  - why: an array holds exactly its length, so nothing is added or taken away; its items can still change.
- not built yet: working out a type from a later line (D5), which this `.{}` needs, isn't built yet

**`crates/wax/src/check/expressions.rs`**

- refused: `{digits}` is too big for an `Int`
  - why: an `Int` goes up to 9223372036854775807.
- refused: `_` is the value of what an `=` changes, and nothing is changed here **(changed 2026-11-26)**
  - why: on the right of an `=` that changes a variable, `_` is what's on the left, as `score = _ + 10`.
- refused: a `{name}` is built with `[ ]`, naming every field
  - why: a record is built as `Name[field: value]`.
- refused: `{name}` is a type, not a value
- refused: `{path}` is a procedure, and a call writes `( )`
  - why: every call writes `( )`, even with nothing inside.
- refused: there's no variable `{word}` here
- refused: `.len.{}` is a text's length, but this is {found}
  - why: only a text's length comes in graphemes, code points and bytes.
- refused: `[:]` can't say what the dictionary holds, so the variable's type has to be written
  - why: a type is written where the value can't say it, as in `name: Dict<key: Text, value: Int> = [:]`.
- refused: `-{digits}` is too small for an `Int`
  - why: an `Int` goes down to -9223372036854775808.
- refused: `?` hands a failure to a caller, and the top level has none
  - why: a failure at the top level is handled on the spot, with `??` or `otherwise`.
- refused: `?` follows something that can't fail
  - why: `?` passes a failure up, so it goes after a call that can fail.
- refused: a unit stands right after its number, as `2 secs`, or in a type, as `Float[unit: secs]`
  - why: a unit says what a number counts, so it goes with one.
- refused: `places:` takes an integer written out, but this is `{places}`
  - why: `places:` says how many digits a `Float` shows after its point, as `{speed, places: 2}`.
- refused: `{{inside}}` measures in `{unit}`, which isn't a unit's name **(changed 2026-11-26)**
  - why: `to` in braces measures a variable in one of its group's units, as `{total to secs}`.
- refused: `{{inside}}` isn't a variable with its fields and facts
  - why: braces in text hold a variable, which may be followed by its fields and facts, never a calculation or a call; a `Float` can add `, places: 2`.
- refused: there's no variable `{first}` here
  - why: a variable in braces is checked when the script loads; a brace shown as it is, is written `\{`.
- refused: `places:` shows a `Float` to so many digits, but this is {found}
  - why: `places:` is only for a `Float`, which otherwise shows every digit it needs.
- refused: `{text}` is too big for a `Float`
  - why: a `Float` goes up to about 10 to the 308.
- refused: `{sign}{text}` can't be stored exactly as a `Float`; the inexact number is written `{sign}~{text}`
  - why: a `~` marks a `Float` that's only close to what's written.
- refused: `{text}` is stored exactly as a `Float`, so it takes no `~`
  - why: a `~` marks a `Float` that's only close to what's written.
- refused: `{name}` is marked `unused`, so it can't be read
  - why: `unused` marks a variable that's never read on purpose.
- refused: `{name}` fills in braces in text, so it's written `"{{name}}"`
  - why: `{newln}` and `{tab}` give a line break and a tab inside text; the text holding just one is written `"{newln}"`.
- refused: `{name}` is a procedure, and a call writes `( )`
  - why: every call writes `( )`, even with nothing inside.
- refused: there's no variable `{name}` here
- refused: {operator} takes {wanted}, but this is {found}
- refused: {quoted} can't mix an `Int` and a `Float`
  - why: `Int` and `Float` don't mix quietly: `be.Float(…)` turns an `Int` into a `Float`, and a number written with a point, as `2.0`, is a `Float`.
- refused: {quoted} has {left_text} on its left, but {right_text} on its right
- refused: an `Int` raised to a negative power isn't an integer
  - why: an `Int`'s power is 0 or more; `be.Float(…)` gives `Float`s, whose powers can be negative.
- refused: `{path}` is a procedure, and a call writes `( )`
  - why: `( )` calls a procedure; `[ ]` holds or describes values.
- refused: an item is reached with one of `pos:`, `offset:` or `key:`
- refused: `key:` reaches a value of a `Dict`, but this is {found}
- refused: an item is reached with `pos:`, `offset:` or `key:`
  - why: `pos:` counts from 1 and `offset:` from 0, so a bare number is never guessed at.
- refused: a `Maybe` is written `Maybe.none` or `Maybe.some[value: …]`
  - why: `Maybe` has the cases `none` and `some[value]`.
- refused: `{type_name}` is a record, which has no cases
- refused: a `{type_name}` is written as one of its cases, as in `{type_name}.case`
  - why: a case is written as a narrowing of its type.
- refused: `{type_name}` has no case `{}`
  - why: `{type_name}`'s cases are {}.
- refused: `{type_name}` is a type, not a value
- refused: there's no type named `{type_name}`
- refused: `{what}` carries values, so it's built with `[ ]`, as in `{what}[{}]`
  - why: a case's values are named in `[ ]`, as a record's fields are.
- refused: `{what}` carries no values, so it has no `[ ]`
- refused: each value of `{what}` is named, as in `field: value`
  - why: a record is built naming every field, so which value is which can be seen.
- refused: `{what}` has no field `{}`
- refused: `{}` is given twice
- refused: `{what}` is built without {}
  - why: a record is built naming every field; one left out is refused.
- refused: this list has {} items, but its `len.max` is {max}
  - why: a list never holds more than its `len.max`.
- refused: this has {} items, but the array holds exactly {length}
  - why: an array's length is part of its type.
- refused: `[]` can't say what the list holds, so the variable's type has to be written
  - why: a type is written where the value can't say it, as in `name: List<Text> = []`.
- refused: `[all: value]` is only allowed where the length is known, as for an `Array`
  - why: `[all: value]` takes its length from the type, as in `board: Array<Int>[len: 64] = [all: 0]`.
- refused: the key {plain} is written twice in this dictionary
  - why: a dictionary holds one value for each key, so one of the two would vanish.
- refused: this call gives nothing, so there's no value to stand in for
  - why: after a call that gives nothing, a failure is dealt with by `?? ignore`.
- refused: `?? ignore` follows a call that gives a value
  - why: with the failure ignored there'd be no value to carry on with; `?? ignore` goes after a call that gives nothing.
- refused: a handler deals with a call's failures, and a `Maybe` isn't a failure
  - why: a `Maybe` is given a value to use when it's `none`, as `?? 0`, or `?? crash` when it can't be `none`.
- refused: `?? ignore` would leave nothing in place of a `Maybe` that's `none`
  - why: a `Maybe` is given a value to use when it's `none`, as `?? 0`, or `?? crash` when it can't be `none`; `?? ignore` goes after a call that gives nothing.
- not built yet: working out a type from a later line (D5), which this `??` needs, isn't built yet
- refused: `??` follows something that can't fail and isn't a `Maybe`
  - why: `??` deals with a failure, or gives a fallback when a `Maybe` is `none`.
- refused: `otherwise` follows something that can't fail
  - why: `otherwise` handles each failure of the call before it.
- refused: the failure `{name}` is handled twice
  - why: an `otherwise` handles each failure once, with its own `case` or an included handler's.
- refused: the failure `{}` is handled twice
  - why: an `otherwise` has one `case` for each failure.
- refused: this call gives nothing, so there's no value to give `instead`
  - why: after a call that gives nothing, a case may just end.
- refused: the case `{}` can reach its end without giving a value
  - why: each case ends with `instead` and a value, `return`, `break` or `fail`.
- refused: this slide is a chain of {calls}, and one or two calls are written as calls
  - why: a chain of three or more calls is a slide; a shorter one is written with `( )`, as in `show_msg(be.Text(n))`.

**`crates/wax/src/check/finish.rs`**

- refused: this can fail with {}, and nothing deals with the failure
  - why: every call that can fail is dealt with, by `?`, `??` or `otherwise`.
- refused: {what} {}
- refused: this `otherwise` has a `case` for {}, which the call can't fail with
  - why: the call can fail with {}.
- refused: `{method}` reaches `{}` itself, so it can't be called on it
  - why: while a variable is lent to a method that changes it, nothing else touches it; the method works on the value it's given.
- refused: `{called}` can change `{name}`, which this `for_each` is going through **(changed 2026-11-26)**
- refused: this can pause, while a `for_each` is going through the top-level variable `{name}`
- refused: `{name}` has no requirement that allows {action} **(new since the second review)**
  - why: a type parameter with no requirement takes any type, so only what every type can do is allowed; `<{name}: Number>` allows maths and ordering. **(new since the second review)**
- refused: `{name}` requires a `Number`, which doesn't allow {action} **(new since the second review)**
  - why: a `Number` allows maths and ordering, and a requirement listing methods allows those methods. **(new since the second review)**
- refused: `{name}` requires `{required}`, which doesn't allow {action} **(new since the second review)**
  - why: a requirement allows the methods it lists, and nothing else that not every type can do. **(new since the second review)**
- refused: {purpose}, but this is {found}
- refused: two texts aren't put in order with `<`, `>`, `at_least` or `at_most`
  - why: text has no one right order: by character codes `"Zebra"` comes before `"apple"`, and alphabetical order differs between languages.
- refused: this is already a `Text`, so `be.Text` does nothing **(changed 2026-11-26)**
  - why: it gives back the same value, so the `be.` can go.
- refused: a `Dict`'s value is reached with `key:`
- refused: this is {found}, but {} is {wanted}
- refused: what `{name}` gives back can't be worked out from its body
  - why: a procedure's result comes from its `return`s; where they can't say, it's written with `-> Type`.
- refused: this value's type can't be worked out
- refused: `{name}`'s type can't be worked out
- refused: `{}` can fail with {}, but its header doesn't say so (shown with a `fix:` line)
- refused: `{}`'s written failures don't match: {body} (shown with a `fix:` line)
- refused: this pauses, and the top level can't pause
  - why: the host waits for loading to finish; a pause belongs in a procedure the host calls.

**`crates/wax/src/check/generics.rs`**

- not built yet: a generic procedure filled in with more than 10,000 sets of types isn't built yet
- not built yet: a generic procedure filled in with types nested more than 100 deep, as one calling itself with a list of what it was given, isn't built yet
- refused: this call can't work out what `{name}` stands for in `{}`
  - why: a call works its types out from its arguments, or from where its result goes, as `top: Maybe<Int> = first(scores)`; a type is written where nothing says it.

**`crates/wax/src/check/handlers.rs`**

- refused: the handler group `{}` is declared twice
  - why: each handler group is declared once.
- refused: `{}` is already a top-level variable, so a handler group can't be named `{}`
- refused: the handler `::{}` is listed twice in `{}`
  - why: each handler in a group has a name of its own.
- refused: there's no procedure or door named `{full}` for `{}` to handle
- refused: `{full}` can't fail, so `{}` has nothing to handle for it
  - why: `handles [ … ]` names the procedures, doors and built-ins that can fail, whose failures the group's handlers deal with.
- refused: there's no handler group named `{}`
- refused: `::{member}` could be {}
  - why: when two groups that handle the call both have the handler, the group is written, as `group::name`.
- refused: `{}` has no handler `::{member}`
  - why: `{}`'s handlers are {}.
- not designed yet: a handler used inside its own cases isn't decided yet
- refused: `{}` isn't one of `::{member}`'s parameters
- refused: `{}` isn't one of `::{member}`'s labels
- refused: the failure `{}` is handled twice
  - why: a handler has one `case` for each failure.
- not designed yet: a `mut` parameter other than a method's first, whose words Unio D130 leaves open isn't decided yet
- refused: `{}` is never used
  - why: a handler's parameter that's never read on purpose is marked, as `unused {}`.

**`crates/wax/src/check/mod.rs`**

- refused: `{}` is one of the host's types, so the script can't declare it
  - why: the host opens its own types for a script, which uses them by name, as it uses a door.
- refused: `{}` is one of Wax's own types, so a script can't declare it
  - why: each type has one meaning.
- refused: the type `{}` is declared twice
  - why: each type is declared once.
- refused: the case `{}` is listed twice
  - why: each case is listed once.
- refused: `{}` has no cases, so no value of it could exist
  - why: a `one_of`'s value is exactly one of its cases, listed one per line.
- refused: the field `{}` is listed twice
  - why: each field is listed once.
- refused: `{}`'s field `{field}` holds {found}, with no way for a value to end
- refused: every case of `{}` holds more that can't end, so no value of it could end
- refused: `{}` has no setting `{setting}`
  - why: a number's settings are its limits: `min:`, `max:`, `min.clamp:` and `max.clamp:`.
- refused: the {edge} edge is written twice
  - why: each edge is written once, with `min:` or `min.clamp:`, and `max:` or `max.clamp:`.
- refused: this number's lowest edge is above its highest
  - why: a ranged number's `min` is at most its `max`, so some value fits.
- refused: `{name}` isn't an immutable top-level variable made from a number written out
  - why: a number's limits are known while loading: a number written there, or an immutable top-level variable made from one.
- refused: this number's limit has to be a `HugeInt`, written out **(changed 2026-11-26)**
  - why: a number's limits are known while loading, and are of its own type.
- refused: this number's limit has to be {wanted}, written out **(changed 2026-11-26)**
  - why: a number's limits are known while loading, and are of its own type.
- refused: this is {side} its type's `{word}: {shown}` **(changed 2026-11-26)**
  - why: a ranged number's `min:` and `max:` are hard limits, and one written past them never fits; `min.clamp:` and `max.clamp:` pull a value back instead.
- refused: `{digits}` is too big for an `Int`
- refused: a type's setting is an integer known while loading, never a calculation or a call
  - why: a type's setting is an integer written there, or an immutable top-level variable made from one, as `max_items = 10`.
- refused: `{name}` isn't one of this procedure's type parameters
  - why: a type parameter is declared in `< >` right after its procedure's name, as `proc first<?Item>[items: List<?Item>]`, and used inside that procedure.
- refused: `{name}` is a type parameter, so it takes nothing in `< >` or `[ ]`
  - why: a type parameter stands for a whole type, which each call fills in.
- not designed yet: units and limits on a `{name}` isn't decided yet
- refused: `{name}` has no setting `{setting}`
- refused: `{setting}` can't be less than 0
- refused: `{setting}` is written twice
- refused: `{name}` holds one type, written without a label, as `List<Text>` **(changed 2026-11-26)**
  - why: a type that holds one type needs no label, since nothing can be mixed up.
- refused: an `Array` says how many items it holds, as in `Array<Int>[len: 64]`
  - why: an array's length is part of its type.
- refused: a `Dict` labels the two types it holds, `key:` and `value:`, as `Dict<key: Text, value: Int>` **(changed 2026-11-26)**
  - why: a type that holds more than one type labels each.
- refused: there's no type named `{name}`
- refused: a `Float` can't be a `Dict`'s key
  - why: two neighbouring floats that print alike would be different keys.
- not designed yet: {written} as a `Dict`'s key isn't decided yet
- refused: `{}` is a narrowing, so it's declared inside a `fam.proc` block
  - why: a word and its kinds are declared together.
- refused: `{}` isn't `{}` or a kind of it
  - why: each member of a family is the word itself, or reads as "a Y kind of X" for its name `X.Y`.
- refused: `{name}` already names a type or a requirement
  - why: each name means one thing. **(new since the second review)**
- refused: there's no requirement named `{}`
  - why: a type meets requirements the script declares with `requirement`.
- refused: `{type_name}` meets `{}`, but has no method `{name}`
  - why: a type meeting a requirement has every method the requirement lists.
- refused: `{type_name}`'s `{name}` isn't the one `{}` lists: {why}
  - why: a method meeting a requirement takes the same types, with `?Self` as the type, the same labels, and gives the same result and failures.
- refused: `{type_name}` has two methods named `{word}`
  - why: each of a type's methods has a name of its own.
- refused: a method's name is one word, but this is `{word}`
  - why: a method is called with a dot after its value, as `goblin.is_alive()`, so a narrowing would read as a field.
- refused: `{word}`'s first parameter isn't a value of `{type_name}`, the type it's a method of
  - why: a method's first parameter is the value before the dot, as `goblin` in `goblin.is_alive()`.
- refused: `{word}` is one of Wax's own words, so a procedure can't be named `{word}`
- refused: `{word}` is one of the host's doors, so a procedure can't be named `{word}`
- refused: the procedure `{name}` is declared twice
- refused: two type parameters are named `{}`
  - why: each type parameter has a name of its own.
- refused: there's no requirement named `{}`
  - why: a type parameter requires `Number`, or a requirement the script declares with `requirement`.
- refused: two parameters are named `{}`
  - why: each parameter has a name of its own.
- refused: `{}` isn't in `{name}`'s parameters or result
  - why: a call works a type parameter out from its arguments, or from where its result goes, so it's used in one of them.
- refused: `{}` isn't one of `{name}`'s parameters
- refused: two parameters have the label `{}`
  - why: each label names one argument.
- refused: `{}` is given two labels
- refused: `{}` isn't one of `{name}`'s labels
  - why: only a labelled parameter can have a default.
- refused: this default is {found}, but `{}` is {wanted}
- refused: `{}` has two defaults
- refused: a default is a value written out plainly, never a calculation or a call
  - why: a default is the same every time: a number, text, a `Bool`, a list, a record, a case, or an immutable top-level variable made from one.
- refused: `{name}` is reached here before the top level has made it
- refused: a name can't be `all`
  - why: `[all: value]` always means a list or array whose every item starts as `value`, so `all` can't name anything else.
- refused: `{word}` is already {taken_by}, so nothing else can be named `{word}`
- refused: `{}` is already a top-level variable, so {what} can't be named `{}`
- refused: the case `{}` has no value `{}`
  - why: a case's values come out by name.
- refused: the case `{}`'s values are taken out in the order they're declared: `{}`
  - why: a case's values come out in the order its type declares them, skipping any that aren't read.
- refused: `{}` already exists, so it can't be made again
- refused: `{name}` is never changed, so it's made without `mut` **(changed 2026-11-26)**
  - why: `mut` marks a mutable variable, one that changes; one that never does is made without it.
- refused: `{name}` is never used
- refused: `{name}` is never used
  - why: a parameter that's never read on purpose is marked, as `unused {name}`.
- refused: `{name}` is never used
  - why: a `for_each` variable that's never read on purpose is marked, as `for_each unused {name}`.
- refused: `{name}` is never used
  - why: an `at` variable that's never read is marked, as `at key unused {name}`, or the `at` part is left out.
- refused: `{name}` is never used
  - why: a `case` takes out only the values it reads.
- refused: `{}` gives a value, but it can reach its `end` without a `return`
  - why: when any `return` in a procedure gives a value, every way through ends in one; a `while` counts as able to end, whatever its condition.
- refused: this `return` is the procedure's last line, where the procedure ends anyway
  - why: a bare `return` leaves a procedure early.
- refused: `{}` says it gives {wanted}, but it has no `return` with a value
  - why: a procedure's result comes from its `return`s.
- refused: this line can never run
- refused: this line follows an `if` that can leave
- refused: this line follows a `match` that can leave
- refused: this line works out {found}, but nothing uses it
  - why: a line that only works out a value does nothing; keep the value in a variable, or give it to a mutable variable with `=`.
- refused: this call gives {found}, but nothing uses it
  - why: a call that gives a value is used: kept in a variable, passed on, or compared; `unused name = …` drops it on purpose.
- refused: this `break` isn't inside a loop
  - why: `break` leaves the innermost loop it's in.
- refused: `fail` hands a failure to a caller, and the top level has none
- refused: this `instead` isn't inside an `otherwise` case
  - why: `instead` gives the value an `otherwise` case carries on with.
- refused: this is {found}, but {role} is {wanted_text}
- refused: `{word}` checks a `Bool`, but this is {found}
  - why: a number or text doesn't stand for true or false; compare it{hint}.
- refused: `{}` compares two `Float`s in a `while` condition **(changed 2026-11-26)**
  - why: a `Float` that changes each pass rarely lands exactly on a value, so the loop could never stop; `<`, `>`, `at_least` or `at_most` say "until it reaches".
- refused: `{kind}` leaves out what it holds, and the value doesn't show it
  - why: a written type leaves out only what its value shows, so this one writes it, as `{example}`.
- refused: `Maybe.none` can't say what the `Maybe` holds, so the variable's type has to be written
  - why: a type is written where the value can't say it, as in `name: Maybe<Int> = Maybe.none`.
- refused: this gives nothing, so there's no value for the variable
  - why: a procedure that gives nothing back can't be used as a value.
- refused: `{name}` is being gone through by a `for_each`, so it can't change here **(changed 2026-11-26)**
  - why: what a `for_each` goes through can't change inside it.
- refused: `{name}` can't be given a new value (shown with a `fix:` line) **(changed 2026-11-26)**
- refused: {name} is {found}, which has no fields to change
- refused: {found} has no field `{}`
- refused: a list's item is reached with `pos:` or `offset:`
  - why: `pos:` counts from 1 and `offset:` from 0, so a bare number is never guessed at.
- refused: a dictionary's value is reached with `key:`
- not built yet: working out a type from a later line (D5), which this change needs, isn't built yet
- refused: {name} is {found}, which has no items to change
- refused: a change reaches into a mutable variable, and this isn't a variable
  - why: a change is a variable changing its own value.
- refused: this is {found}, which has no fields
- refused: a change can't go through a `Dict`'s key on its way, since the key might be missing
  - why: a lookup is dealt with on its own line: the value is taken out, as `mut north = shops[key: "north"] ?? crash`, changed, and put back, as `shops[key: "north"] = north`.
- refused: this is {found}, which has no items
- refused: `return` hands a value to a caller, and the top level has none
- refused: this `return` gives back {}, but the procedure's header has no `-> Type`
- refused: this `return` gives a value, but an earlier one gives none
- refused: this gives nothing, so there's nothing to return
  - why: a procedure that gives nothing back can't be used as a value.
- refused: this `return` gives {found}, but the procedure gives {wanted}
- refused: this `return` gives no value, but the procedure gives one
- refused: `at key` is for going through a `Dict`
- refused: `at {word}` is for going through a list; a `Dict` is gone through `at key` (shown with a `fix:` line)
- refused: `at key` is for going through a `Dict`, but this is {found}
- refused: a `range` takes `from:`, one of `to:` or `before:`, and an optional `step_by:`
  - why: `to:` includes its number and `before:` stops short of it.
- refused: this range's step is 0
  - why: a range with a step of 0 never reaches its end.
- refused: this range counts by {step} from {from}, away from its end, {end}
  - why: a range's step points towards its end; a negative `step_by:` counts down.
- not built yet: working out a type from a later line (D5), which this `match` needs, isn't built yet
- refused: `match` reads which case a value is, but this is {found}
  - why: only a `one_of` or a `Maybe` has cases.
- refused: {found} has no case `{}`
- refused: the case `{}` is handled twice
  - why: a `match` has one `case` for each case.
- refused: this `match` has no `case` for {}
  - why: a `match` covers every case; there's no catch-all.

**`crates/wax/src/check/numbers.rs`**

- refused: a `{name}` holds exactly what's written, so its number takes no `~`
  - why: a `~` marks a `Float` that's only close to what's written; a decimal counts in tens, so `0.1` is exact.
- refused: `{text}` has more digits than a `Decimal` keeps
  - why: a `Decimal` keeps 34 digits; a `HugeDecimal` keeps any number of them.
- refused: {quoted} has {left_type} on its left, but {right_type} on its right
- refused: {quoted} can't mix a `{left_type}` and a `{right_type}`
  - why: a number becomes a bigger type by itself only where it always fits; `be.` converts the other ways, and a `Float` mixes with none of these.
- refused: `**` on a `{}` takes a whole power, but this is {found}
  - why: a `HugeInt`, `Decimal` or `HugeDecimal` is raised to an `Int` power.
- refused: a `HugeInt` to a negative power isn't an integer **(changed 2026-11-26)**
  - why: a negative power is one over the number, as `2 ** -3` is `1 / 8`; a `HugeDecimal` holds it when its digits end, as `0.125` does.
- refused: there's no `{full}`
  - why: `be.HugeInt` takes `.floor`, `.trunc`, `.ceil`, `.nearest` and `.nearest.even` for a decimal, and `be.Decimal` takes `.shown` and `.nearest` for a `Float`.
- refused: there's no conversion from {found} to a `{name}`
  - why: a number type converts from text and from the other number types.
- refused: this is already a `{name}`, so `be.{name}` does nothing **(changed 2026-11-26)**
  - why: it gives back the same value, so the `be.` can go.
- not designed yet: converting a `Float` to a `{name}` isn't decided yet
- refused: `be.Decimal` on a `Float` needs to say which `Decimal` it becomes **(changed 2026-11-26)**
  - why: `be.Decimal.shown` takes the number the `Float` shows, so `~0.1` gives `0.1`; `be.Decimal.nearest` takes the `Decimal` nearest the value it holds.
- refused: `{full}` takes a `Float`, but this is a `{}`
  - why: `.shown` and `.nearest` say which `Decimal` a `Float` becomes.
- refused: `be.HugeInt` on a `{}` needs to say how the fraction goes **(changed 2026-11-26)**
  - why: the ways are `be.HugeInt.floor`, `.trunc`, `.ceil`, `.nearest` and `.nearest.even`.
- refused: `{full}` rounds a fraction, and a `{}` has none
  - why: `be.HugeInt` converts an integer or text with nothing to round.
- refused: `be.Int` on a `{source}` needs to say how the fraction goes **(changed 2026-11-26)**
  - why: the ways are `be.Int.floor`, `be.Int.trunc`, `be.Int.ceil`, `be.Int.nearest` and `be.Int.nearest.even`.
- refused: `{full}` rounds a fraction, and a `HugeInt` has none
  - why: `be.Int` converts a `HugeInt`, failing with `too_big` when it doesn't fit.

**`crates/wax/src/check/units.rs`**

- refused: the unit group `{}` is declared twice, or is one of Wax's own
  - why: each unit group is declared once; `time`, `angle` and `distance` are Wax's own.
- refused: `{}` has {bases} units marked `base`, where it needs exactly one
  - why: a unit group's base is the unit every other one is counted in, so there's exactly one.
- refused: the unit `::{}` is listed twice in `{}`
  - why: each unit in a group has a name of its own.
- refused: `{}` isn't a unit listed above in `{}`
  - why: each unit is counted in one listed before it, so every size is known.
- refused: a unit's size is a number written out
  - why: a unit is so many of an earlier one, as `::dollars = 100 cents`.
- refused: a unit's size can't be 0
- refused: `{}` could be {}
  - why: when two groups have a unit of the same name, the group is written before it, with `::`.
- refused: a rate isn't a point
  - why: `.point` marks a place counted from a fixed one, as `px.point`; a rate, as `px per secs`, is an amount.
- refused: this is {found}, but {wanted_text} goes here, and {why}
  - why: units of one group convert by themselves only where nothing is lost: into an `Int`, a finer unit; into a `Float`, any unit with a fixed size.
- refused: this plain number goes where `{unit_text}` is wanted
  - why: where something takes a unit, the number says it, so seconds and milliseconds, or degrees and radians, can't be mixed up.
- refused: this has a unit, `{unit_text}`, where a plain number goes **(changed 2026-11-26)**
  - why: a value with a unit gives its plain number when it's measured in one, as `value to {unit_text}`.
- refused: `to` measures a value with a unit, but this is {found} **(changed 2026-11-26)**
  - why: `value to unit` gives the plain number a value with a unit is, as `total to secs`.
- refused: a value in `{from_text}` isn't measured in `{to_text}`
  - why: only a unit of the value's own group measures it, and only one with a fixed size, which `frames` and `tiles` haven't.
- not designed yet: a `HugeInt` measured in a unit it isn't always an integer of isn't decided yet
- refused: `{operator}` has {left_text} on its left, but {right_text} on its right
  - why: units of different groups, as seconds and pixels, don't go together, and an `Int` and a `Float` don't mix quietly.
- refused: this can't be brought to the other side's unit for `{operator}`: {why}
  - why: units of one group combine where they convert exactly, in the finer unit.
- refused: {quoted} can't mix an `Int` and a `Float`
  - why: `Int` and `Float` don't mix quietly, units or not.
- not designed yet: {quoted} on these units, whose answer's unit has no written form, isn't decided yet
- refused: `+` adds two points, and two places can't be added **(changed 2026-11-26)**
  - why: a point plus an amount is a point, and a point minus a point is the amount between them; two points aren't added.
- refused: {quoted} has a value with a unit on one side and a plain number on the other
  - why: a number with a unit is added only to another of its group, so the unit is written on both, as `2 secs + 500 ms`.
- refused: {quoted} compares a value with a unit and a plain number
  - why: a number with a unit is compared only with another of its group, so the unit is written on both.
- refused: this can't be brought to the rate's unit: {why}
  - why: a rate times an amount of its own unit gives the rate's unit, as `px per secs` times `secs` gives `px`.

**`crates/wax/src/compile/compiler.rs`**

- not built yet: more than 65,000 top-level variables used by procedures (D4) aren't built yet
- not built yet: {what} aren't built yet

**`crates/wax/src/host/doors.rs`**

- refused (at a door): `{name}` isn't spelt as a type: a capital first, then letters and digits
  - why: a type's name joins its words with capitals, as `HighScore`, so a capital always means a type.
- refused (at a door): `{word}` is one of Wax's keywords, so it can't name a door or a label
- refused (at a door): `{first}` is one of Wax's own words, so it can't name a door
  - why: each word has one meaning.
- refused (at a door): the door `{name}` is opened twice
  - why: each door is opened once.
- refused (at a door): only a record or a `one_of` is opened as a type
  - why: a host opens its own records and `one_of`s for a script; Wax's own types are there already.
- refused (at a door): the unit group `{name}` is declared twice, or is one of Wax's own
  - why: each unit group is declared once; `time`, `angle` and `distance` are Wax's own.
- refused (at a door): the unit `{unit}` is listed twice in `{name}`
- refused (at a door): `{unit}`'s size, `{size}`, isn't an integer above 0 **(changed 2026-11-26)**
- refused (at a door): `{name}` needs exactly one unit marked `base`
- refused (at a door): `{name}` takes {} values, but {} labels are given
  - why: each of a door's values has one label, or none.
- refused (at a door): two of `{name}`'s values have the label `{label}`
  - why: each label names one argument.
- refused (at a door): `{name}` takes {} values, but {} units are given
  - why: each of a door's values has one unit, or `None`.
- refused (at a door): only an `i64` or an `f64` has a unit, but `{door}` is given `{unit}` for another type
  - why: a unit says what a number measures, as `secs` or `px per secs`.
- refused (at a door): `{unit}` isn't written as a unit
  - why: a unit is written as a script writes it: `secs`, `px.point`, `px per secs`, or `time::secs`.

**`crates/wax/src/host/script.rs`**

- not designed yet: a host calling `{procedure}`, a method, which a script calls only with a dot isn't decided yet
- not designed yet: a host calling `{procedure}`, a generic procedure, which needs its types worked out from the host's values isn't decided yet

**`crates/wax/src/syntax/lexer.rs`**

- refused: this `///` has no declaration after it
  - why: a `///` comment describes the declaration on the line after it.
- refused: this `end` closes `comment {name}`, so its note is `\\ {wanted}` (shown with a `fix:` line)
- not designed yet: a `\r` that isn't right before a line break isn't decided yet
- refused: this blank line is inside an open bracket
  - why: a statement carries on over lines only inside its brackets, with no blank line between them.
- refused: {extra} extra blank {lines}, after the one on line {}
  - why: one blank line is enough to separate the parts of a script.
- refused: this line is indented with a tab (shown with a `fix:` line)
- refused: this blank line has spaces on it
  - why: a blank line is empty.
- refused: this `///` is inside an open bracket
  - why: a `///` comment describes the declaration on the line after it.
- refused: this line carries on a statement, so it's indented {wanted} spaces, one level deeper than the statement's first line
- refused: this `comment` is never closed with `end`
  - why: a block comment closes with `end`, at the depth of its `comment` line.
- refused: this `{}` is never closed
- refused: this comment is indented {indentation} spaces, where the line after it puts it at {wanted}
- refused: this line has a tab in it
  - why: spacing is written with spaces, since a tab can't be told from them.
- refused: `\\` outside text starts a note after `end`
  - why: an `end` can carry a note naming its block, as `end \\ proc on_hit`; nothing else uses `\\`.
- refused: this text is never closed with `"`
- refused: `\{shown}` isn't something text can hold
  - why: in text, `\` goes only before `"`, `\` or `{`; a line break is `{newln}` and a tab `{tab}`, so `\n` isn't a new line in Wax.
- refused: this text has a tab character in it
  - why: a tab can't be told from spaces, so a tab in text is written `{tab}`.
- not designed yet: a comment inside an open bracket isn't decided yet
- refused: a statement has no `;`
  - why: the end of a line ends its statement.
- refused: a name has no `$`
  - why: Wax's names are plain words.
- refused: `{other}` is beyond the plain English letters a script is written in
  - why: outside text, a script is written in plain English letters, digits and symbols, for now.
- refused: `{other}` can't be read here **(changed 2026-11-26)**
- refused: `{}` closes nothing open here; the `{}` still open closes with `{closer}` **(changed 2026-11-26)**
- refused: this `{}` closes nothing
- refused: a type's name has no `_`, so `{word}` is written `{fixed}`
  - why: a type's name joins its words with capitals, as `HighScore`.
- refused: the name `{word}` {problem}
- refused: a letter comes right after this number (shown with a `fix:` line) **(changed 2026-11-26)**
- refused: `~` goes in front of a number with a point, as in `~0.1`
- refused: a number has no leading zero, so this is written `{shown}`
  - why: a number is written without zeros in front, as `7`, not `007`.
- refused: `~` goes in front of a number with a point, as in `~0.1`
  - why: only a `Float` can be inexact.
- refused: this line's spacing isn't the fixed spacing (shown with a `fix:` line)

**`crates/wax/src/syntax/parser.rs`**

- refused: this line is indented {} spaces, where its block's body is indented {wanted}
- refused: this line is indented, but it isn't inside a block
  - why: only a block's body is indented.
- refused: {wanted} goes here, but {} was found
- refused: {wanted} goes here, but the line ends
- refused: `{}` is a keyword, so it can't be a name
  - why: a name can't be one of Wax's own words.
- refused: a type's name starts with a capital, but `{name}` doesn't
  - why: a capital always means a type.
- refused: {} comes after the end of this line's statement
  - why: each statement goes on a line of its own.
- not built yet: blocks nested more than {MAX_BLOCK_DEPTH} deep (D20) aren't built yet
- refused: this `end` is at the wrong depth
- refused: the `{}` on line {} has no `end`
- refused: this `end` closes `{}` on line {}, so its note is `\\ {}` (shown with a `fix:` line)
- refused: a requirement holds only methods' first lines
  - why: a requirement lists the methods a type meeting it has, as `proc score[item: ?Self] -> Int`, each with no body.
- refused: a type parameter is written with `?` in front, as `?{}`
  - why: `?` marks a type that each call fills in, so it can't be mistaken for a real type.
- refused: a procedure's parameters go in `[ ]`, not `( )`
  - why: `( )` calls a procedure; `[ ]` describes one.
- refused: a procedure that takes nothing has no `[ ]`: it's written `{written}`
  - why: `[ ]` describes the values a procedure takes, and this one takes none.
- refused: the parameter `{}` has no type
  - why: a procedure's header writes each parameter's type, as `amount: Int`, or a group's, as `[hp, amount : Int]`.
- refused: `labels` has one narrowing, `labels.any_order`
  - why: `labels.any_order [ … ]` lets a call write the labelled arguments in any order.
- refused: a group is `group.handler`, a named set of handlers
  - why: `group.handler name` declares a handler group; Wax has no other kind of group yet.
- refused: a handler group holds only handlers, each `::name`
  - why: a handler group's members are written with the `::` they're reached with, as `::start_over`.
- refused: a unit group holds only units, each `::name`
  - why: a unit group's members are written with the `::` they're reached with, as `::cents base`.
- refused: handlers live in a `group.handler`, not a family
  - why: a family is a word and its kinds; a handler group is a named set, reached with `::`.
- refused: a family's member is written without `proc` (shown with a `fix:` line)
- refused: a `fam.proc` block holds only procedures
  - why: a family holds only the kind of thing it's declared for.
- refused: {what} comes after a method
  - why: {belong} come first, then its methods, so a type's data reads before what it does.
- not designed yet: a `///` before a variable made inside a block isn't decided yet
- refused: a `{}` is declared at the top level, not inside a block
  - why: procedures, families, records and `one_of`s are declared at a script's top level only.
- refused: a `{}` line goes at the top of a procedure's body
  - why: `labels` is the first line of a procedure's body, and `defaults` comes right after it.
- refused: this `{}` has no block to belong to
- refused: this can't be given a value
  - why: `=` gives a value to a variable, a field or an item.
- refused: `otherwise` opens a block of cases; on one line, a handler follows `??` (shown with a `fix:` line)
- refused: Wax writes `elif`, not `else if`
  - why: `elif` is short for "else if".
- not built yet: values nested more than {MAX_EXPRESSION_DEPTH} deep in one statement aren't built yet
- refused: {} comes after a slide's last step
  - why: a slide's step is a procedure, so anything after the slide needs the slide in `( )`.
- refused: two comparisons in a row
  - why: each comparison stands alone; join two with `and`, as in `1 < x and x < 10`.
- refused: this is maths measured with `to`, without brackets **(changed 2026-11-26)**
  - why: `to` has no place in maths' order, so the maths it measures is in brackets, as `(a + b) to ms`.
- refused: `&` doesn't join text; text is joined by filling it in with braces
  - why: text is joined only with braces, as in `"Score: {score}"`, which looks like what it shows.
- refused: `{0}` needs `.floor` or `.trunc`, as in `{0}.floor`
  - why: how the fraction goes is always said.
- refused: this line ends where a value is still wanted
  - why: a line carries on only inside an open `(` or `[`, so wrap the value in `( )`.

**`crates/wax/src/vm/machine.rs`**

- check failed: the result is too big for an `Int`
- check failed: this divides by zero
  - why: dividing by zero has no answer.
- check failed: the result isn't a real number a `Float` can hold
- check failed: there's no item at this place
  - why: an item is reached at a place the list has.
- check failed: there's no character at this place
  - why: a text is reached at a place it has, counting what a person sees as one character.
- check failed: this `Maybe` is `none`
  - why: `?? crash` says the `Maybe` can't be `none` here, so the script stops when it is.
- check failed: this value is {side} its type's `{word}: {}`
  - why: a ranged number's `min:` and `max:` are hard limits; `min.clamp:` and `max.clamp:` pull a value back instead.
- check failed: this raises an `Int` to a negative power
  - why: an `Int`'s power is 0 or more, since a negative one isn't an integer; `be.Float(…)` gives `Float`s.
- check failed: `{name}` takes a value from -1 to 1
  - why: no angle has a sine or cosine past 1 or below -1.
- check failed: this splits a text by an empty text **(changed 2026-11-26)**
  - why: an empty text is never found between two pieces; `for_each` goes through a text's characters.
- check failed: this division leaves a remainder
  - why: `/` on two `Int`s divides exactly; `div.floor` and `div.trunc` say how a fraction goes.
- check failed: a negative number has no square root
  - why: the square root of a negative number isn't a real number.
- check failed: this range's step is 0
  - why: a range with a step of 0 never reaches its end.
- check failed: this range's step points away from its end
  - why: a range's step points towards its end; a negative `step_by:` counts down.

**`crates/wax/src/vm/numbers.rs`**

- check failed: the result is too big for a `Decimal`
  - why: a `Decimal` keeps 34 digits, up to almost 10 to the 6145; a `HugeDecimal` has no limit.
- check failed: this has no exact decimal answer
  - why: a `HugeDecimal` is exact, so `/` and `sqrt` give the exact answer or stop; a `Decimal` rounds to 34 digits.
- check failed: this raises a `HugeInt` to a negative power
  - why: an integer's power is 0 or more, since a negative one isn't an integer.
- check failed: this division leaves a remainder
  - why: `/` on integers gives the exact answer or stops; `div.floor` and `div.trunc` say how to round.
- check failed: this value is {side} its type's `{word}: {edge_text}`
  - why: a ranged number's `min:` and `max:` are hard limits; `min.clamp:` and `max.clamp:` pull a value back instead.

**`crates/wax-c/src/lib.rs`**

- host mistake (C API): `{function}`: `{parameter}` is null **(new since the second review)**
- host mistake (C API): `{function}`: `{parameter}` isn't UTF-8 **(new since the second review)**
- host mistake (C API): `{function}`: `{parameter}` is null, but `{counted_by}` says there are {count} **(new since the second review)**
- host mistake (C API): `{function}`: `{parameter}` is null, so there's nowhere to write {what} **(new since the second review)**
- host mistake (C API): `{function}`: a {what} handle that's freed, or was never one **(new since the second review)**
- host mistake (C API): `wax_doors_add`: `function` is null **(new since the second review)**
- host mistake (C API): `{ADD}`: `value_types[{place}]` is {why} **(new since the second review)**
- host mistake (C API): `{ADD}`: `result_type` is {why} **(new since the second review)**
- host mistake (C API): `wax_doors_labels`: there's no open door named `{name}` **(new since the second review)**
- host mistake (C API): `wax_script_load`: `source` isn't UTF-8 **(new since the second review)**
- host mistake (C API): `{function}`: the script is running, and was called again from one of its doors **(new since the second review)**
- host mistake (C API): `{CALL}`: `args[{place}]` is {why} **(new since the second review)**
- host mistake (C API): `wax_script_resume`: `value` is {why} **(new since the second review)**
- host mistake (C API): `wax_value_text`: `text` isn't UTF-8 **(new since the second review)**
- host mistake (C API): `wax_value_number`: `kind` is {kind}, but it makes only `WAX_HUGE_INT`, `WAX_DECIMAL` or `WAX_HUGE_DECIMAL`; a plain number goes in a `wax_arg` itself **(new since the second review)**
- host mistake (C API): `wax_value_number`: `{written}` isn't a number written as a script writes one **(new since the second review)**
- host mistake (C API): `wax_value_list`: `items[{}]` is {why} **(new since the second review)**
- host mistake (C API): `wax_value_maybe`: `inner` is {why} **(new since the second review)**
- host mistake (C API): `wax_value_get_text`: `value` is {}, which has no text; it reads a `WAX_TEXT` or a big number **(new since the second review)**
- host mistake (C API): `wax_value_count`: `value` is {}, which has no items **(new since the second review)**
- host mistake (C API): `wax_value_item`: `position` is {position}, but `value` has {count} items, counted from 0 **(new since the second review)**
- host mistake (C API): `wax_value_item`: `value` is {}, which has no items **(new since the second review)**
