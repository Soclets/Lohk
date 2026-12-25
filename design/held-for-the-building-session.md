# Held for the building session

## For Wax Ngin1 Claude's next prompt (from 2026-12-23), held by Tankun: "It should be a prompt, I think. Just not now, let's design more"

All 53 tests pass here too, and D243 is in the standard now. Tankun has settled your four questions, there's one more
thing we found, and two things from before change. D254 to D284 are pushed, with tests where there's something to test:

**The language is renamed Lohk: D279.** The command, the crates, the extension, `.lohk`, `.lohkc` and `.d.lohk`, every message, and
the `bench/` and `editors/` scripts are its part. The standard, the README and `tests/` are done, so every test is `program.lohk`
and fails until the runner reads it. `docs/getting-started.md` still shows the old package names, and needs the new ones.

0. **Types go by their names again: D262.** `hp : Int`, `loot : List<Text>[len.max: 3]`, `proc is_alive(enemy : Enemy) ->
   Bool`, and `answer as Int`. The backticks go (D245, D247). Everything else from D235 to D253 stays, names without types
   and `as` included. 120 test lines were rewritten, each converting back exactly, so those tests fail until it's built.
   The spelling from before D245 is in git. An old backticked type is refused, with its name as the fix.
   **And a value's part is written with `'`: D263.** `goblin'hp`, `names'len`, `name'len.bytes`. `.` only narrows. 38 test
   lines changed. The extension shouldn't add a second `'` by itself.
   **And `Float` is renamed `BinRat`: D266,** in types, after `as` and in every message, which now explain it with fractions.
   14 test lines changed. `Float` where a type goes is refused, with `BinRat` as the fix.

1. **`HugeDecimal` and your choice 8: D254.** Past 34 digits, an exact number grows in front of the point and rounds only
   behind it. `HugeDecimal` goes. Measure it first against D251's 5%, with today's build as the "before". If it doesn't
   pass, send me the numbers.
2. **`handles`: D259.** List a conversion as it's used, `handles {as Int}`.
3. **Units and limits: D257 and D256.** `as` keeps a value's unit, and a unit or limit after it is refused. Exact numbers
   take limits like any other.
4. **`1_000_000`: D255.** Wanted, in groups of three. Today's message takes `_000_000` for a unit.
5. **Not on your list: D258.** Reading `"4.5"` as a `BinRat` is refused today, and its message contradicts itself. Text can now be
   read as any kind of number.

Your other choices are fine as they are, and so are your draft wordings. The wordings for a `Decimal`'s 34 digits will need
to follow D254.

One question: multiplying a whole number by 105 in a loop ran out of a million steps before 2,000 rounds, though it never
passed 220 words. Is big-number work counted in bytes, not one step per 64 units?

6. **Maths on units: D267 and D275.** `px per secs per secs`, `px times px`, `newtons times metres` and `per secs`, in values, types
   and messages, and `sqrt` of a `px times px` is in `px`. `4.0 px ** 2` with no brackets is refused. `d267_maths_on_units` is new.

7. **A comment after code inside an open bracket is allowed: D268.** `d268_comment_after_code_in_brackets` is new.

8. **A closing bracket on its own line lines up with its statement's start: D269.** `d269_closing_bracket_lines_up` is new.

9. **Each bracket inside another is one level deeper: D270.** `d270_brackets_inside_brackets` is new.

10. **No comma after the last item, as now: D271.** What's new is that the editor adds one left out between two items when the
    next line is typed, and a comma after the last gets a message saying that a comma means another one is coming.

11. **`clamp` with `low:` above `high:` is a failed check: D272,** with its wording there, and refused before the script runs
    when both ends are written out.

12. **Prefixes on units: D273 and D274.** `_::kilograms` with no number, nine prefixes built in, and `group.prefix`. The
    `prefixes {…}` list in D273 is gone again. A size can be an exact number, as `exactly 0.001`, which today's build refuses.
    `d274_units_named_by_prefix` is new.

13. **Scripts using scripts: D276 to D278, D280 and D281.** `uses {…}`, `priv`, one script in several files, a door of the game's that
    gives each file, and a ready-made one that reads a folder. The test host needs one too, reading beside `program.lohk`, and tests
    for these are still to write.

14. **`defaults {…}` in a record: D282.** `d282_record_defaults` is new.

15. **`break name`: D283.** `d283_break_a_named_loop` is new.

16. **Names have English letters only: D284.** Only the message changes, losing its "for now".

**From Mult's Claude, 2026-12-25: Wax loses pandemic to Luau on an Intel Xeon** (2.80 GHz, a shared cloud VM, Wax at 2b5c27b,
Luau 0.751 with `-O2`): least 4.15 s against 3.19 s over 46 runs each, with every day's answer right. The design session then
ran Luau 0.751, the same commit, on the M5, in turns with Wax, both checked, least of 20 runs, in ms:

| | fib | nbody | spectral | fannkuch | trees | wordcount | textbuild | pandemic |
|---|---|---|---|---|---|---|---|---|
| Wax | 29.23 | 50.47 | **17.32** | 97.57 | 101.60 | 25.12 | 0.32 | 1,073 |
| Luau 0.736 `-O2` | 67.75 | 68.43 | 16.29 | 202.02 | 132.73 | 29.62 | 158.19 | 1,229 |
| Luau 0.751 `-O2` | 65.21 | 68.37 | **16.12** | 203.64 | 125.97 | 30.52 | 156.47 | 1,248 |
| How much slower on the Xeon, Wax | 3.0x | 3.4x | 3.5x | 3.0x | 2.6x | | | **3.9x** |
| How much slower on the Xeon, Luau 0.751 | 2.6x | 2.9x | 3.6x | 2.9x | 3.5x | | | 2.6x |

Two separate things:

1. **`bench/` runs Luau with no flags, which is `-O1`.** At `-O2` spectral-norm goes from 26.8 to 16.6 ms, and Wax loses it, on
   the M5 and on the Xeon alike. The other seven hardly change with the level, and Wax wins them all on the M5.
   **D264: Wax is judged against the newest Luau at `-O2` from now on,** so that goal isn't met, and getting spectral-norm
   back under Luau's time is part of this job. Its hot call is one tiny procedure, which `-O2` most likely puts inline. Every
   other Luau row in `RESULTS.md` needs a new run, loading included.
2. **Pandemic is slower on x86 than it should be, and the newer Luau isn't why.** The cause isn't known. One suspect is
   `rem.floor 2147483647` on numbers up to 2^47, a 64-bit divide, slow on older Xeons: pandemic does 6.4 million of them. By the
   design session's estimate that's about a fifth of the extra second, so there's more to find. Nothing here can measure x86.

D260 and D261 are design rules, with nothing to build.

Tankun still doesn't want to try a build, so please don't install anything.

## Since the update prompt (2026-12-19)

- D235: `name = value` where no `name` exists says "there's no variable `scroe` to change", with no `fix:`; `why:` shows
  how a new variable is made. The editor offers no one-click fix for it either.
- D236: on loading, "never used" and "never changed" are shown only when nothing else is refused; the editor's marks
  stay as D206 and D207 have them.
- D237: `=` is for good, and `<-` makes and changes a `mut` name, through the parser, messages and fixes, formatter,
  fuzzer, Unio translator, language server, extension colouring and tours. 21 tests were rewritten on 2026-12-21, only
  in this: turning each ` <- ` back into ` = ` gives the test as it was.
- D238: `range` is gone. `for_each i in range(…)` keeps its refusal with the `for` line as the fix, and `range` is an
  ordinary name otherwise. This answers the question on D232's example, which was a slip: D172 stands.
- D239: a name never has its type written, nor `_` for it, only its limits, right after it, as `mut hp[min: 0] <- 30`.
  Types are still worked out and checked before the script runs, an empty `{}`'s from its first use. Every test that
  makes a name was rewritten on 2026-12-22, dropping only the type; `d209_making_needs_a_type` is now
  `d239_names_without_types`. Speed should stay about where it is.
- D240: `exactly 4.99` is a `Decimal`, as written.
- D241 and D242: messages describe a built-in value by how it's written, then give its type's name and the standard
  behind it in brackets, in every wording that names a built-in type.
- D243: one whole number, `Int`, 64 bits while it fits and as many as it needs when it doesn't, with `HugeInt` gone.
  To measure first, on `bench/`'s programs: it goes in only if whole-number maths stays about as fast. If it doesn't,
  send the numbers and stop there.
- D244: a `Decimal` or `HugeDecimal` can have a unit, which answers the question on D227.
- D233's chaining example was a slip, as found: a `mut` method that gives nothing back can't be chained. Built right.
- D245: a type is written as the plainest value of its kind, as `hp : 0`, `name : ""`, `enemies : {Enemy}`,
  `{"": 0}` and `0.0 secs`, in procedures, records and `one_of`s, and in `\\` type notes. 67 test lines were rewritten on
  2026-12-22, each one converting back exactly.
- D246: dividing by a rate cancels units, `90.0 frames / fps` giving `secs`, and bare `frames` filling a `<?U: time>`
  measured `to secs` are refused at the call. This answers the question on D221.
- D247: a type's plainest value goes in backticks, with no ` : ` or `->`, as `` proc double(a `0`) `0` ``, and one made only
  of names has none, as `enemy Enemy`. `` answer as `0` `` replaces `be.Int(answer)`. This replaces D245's ` : `.
- D248: rounding is written `` 2.75 as.floor `0` ``, with `as.ceil`, `as.trunc`, `as.nearest` and `as.nearest.even`, in
  place of `be.Int.floor` and the rest. A bare `` 2.75 as `0` `` is refused.
- D249: maths next to `as` needs brackets, as it does with `to`. The refusal shows both ways to write it.
- D250: `` as.shown `exactly 0.0` `` and `` as.nearest `exactly 0.0` `` replace `be.Decimal.shown` and `.nearest`.
- D251: no benchmark more than 5% slower than before the job, loading included, which is also D243's bar.
- D252: `fam` is written `kinds`, as `kinds.proc spawn`; `d043_families` is now `d043_kinds`. Not in the prompt of
  2026-12-22, so Building rule 10 is how it's found.
- D253: a comparison is a value, `return` included. Nothing to build: today's build already passes its test.
- `d135_mut_is_changed`: the test was stale, not the build; its expected list is now `{"Gem"}` (9369293).

## Since the commit checker (2026-11-30)

All of these are in `design/wax-editor-prompt.md` (2026-11-30), for Tankun to paste:
- D189 to D207: the editor: `.d.wax` descriptions of a host's doors, the "Wax" extension, suggestions, hover,
  refusals as you type with spacing kept right, Auto Save, no Tab-to-accept text, Run, going to definitions and
  renaming, a language server a host can build in, the debugger with stepping back, and when unused names are marked.
- D208: `\\` notes giving a name's type, checked, with "Type notes" and "Block notes" settings, off by default.
- D209: making a name needs a type or `_`, as `x: _ = 19`. Every test now makes names this way, so all of them fail on
  today's build until it's built; with `: _` taken out, all 35 old ones still give their expected output.

## Since the big-number job (2026-11-29)

Its new trailer and the SPARK commit checker were in `design/wax-commit-checker-prompt.md`, pasted by Tankun and built
on 2026-11-29 (512c1da).

## Answers to send

All of them are now in `design/seal-next-prompt.md` (2026-11-26), for Tankun to paste.

## Since the third prompt was pasted (2026-11-27)

All of these were in `design/wax-rename-prompt.md`, pasted by Tankun and built on 2026-11-28 (7a1b0b8).

- D183, Seal renamed Wax, to carry out on the code side: the crates and the command (your names, suggested
  `wax-lang` on crates.io, where `wax` is taken, and `wax` for the command), `.seal` scripts read as `.wax` and
  compiled files written as `.waxc`, every message and doc in `crates/`, `bench/` and `PROGRESS.md`, and the test
  runner, which must now read `tests/*/program.wax`: the design session renamed all 35 test files, so every test fails
  until it does. The repository becomes `Soclets/Wax-lang`; the folder on disk stays `/Users/ts/Seal` for now.
- D182 to build: a handler that can jump is marked `^`, as `?? _::^give_up`, in place of `*` (D179); `d179` now uses
  it and `d182_jump_mark_caret` is new.
- D181 to build, answering its comment-line reading: a comment on a line of its own may stand between a split slide's
  steps; a blank line may not. `d181_comment_in_slide` tests it.
- Its D180 wordings: fine, but the missing-`;` example, `x = 3 |> doubled;`, is a one-step slide D128 refuses; use a
  chain of three, as `x = 3 |> doubled |> doubled |> be.Text;`.
- Its D179 and D72 draft wordings (its message of 2026-11-27): all fine as drafted, except that a message naming a
  handler writes it as the script did, `level_failed::begin_again` or `_::begin_again`, not always `_::name`.
- Its 256-level crossing limit (Building rule 1): fine as it is.

## Since the second prompt was pasted

- D163 to D171 are in DECISIONS.md too: methods (D163 to D165), requirements (D166 to D168), signing with ML-DSA
  (D169), no type-following verifier (D170, its question answered), and a `.sealc` loading goal against `luajit -b`
  (D171).
- Its 111 newer draft wordings (78cb5bc): reviewed on 2026-11-26 in `design/wording-review-2026-11-26b.md`; sent
  yet.
- D160 (no macros or comptime), D161 (generic procedures, `<?Item>`), D162 ("variable", mutable and immutable, in
  messages where they mean one) are in DECISIONS.md; it finds them by Building rule 10.

- D175 replaces D174: `fips204` is allowed, so D169 is built now. Tankun's weekly reset goes to NginSeal.
- D172 to D174 are in DECISIONS.md: `for` counting loops, D171's bar kept with flat blocks, and no `fips204`: ML-DSA
  comes from a SPARK project starting 2026-11-27, so D169 waits for it (its crate question is answered).

## Still to settle with Tankun



- Unit maths with no written form, as `px * px`, and maths on points beyond adding a span.
- `clamp` with `low:` above `high:`.
- `///` on a name made inside a block.
- A comment after code inside an open bracket.
- Unit prefixes (D111 says to follow Cyborg; Seal's units have none).
- Batch 4 (number types): how a whole `Decimal` shows; `Float` to `HugeWhole` and `HugeDecimal`; limits on decimals; `HugeWhole` measured in a coarser unit; `be.Decimal` past 34 digits; `be.Float` past a `Float`'s range.
- Its 373 draft wordings: reviewed on 2026-11-26, in `design/wording-review-2026-11-26.md`, none needing Tankun;
  sent the same day.
- Rocq extracted to OCaml for a future oracle (asked; not answered).
