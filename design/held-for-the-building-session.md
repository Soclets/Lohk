# Held for the building session

## Since Ngin1 finished D235 to D253 (2026-12-22)

Answers to its questions, settled with Tankun one at a time, then sent in one message:
- Its question 1, and its choice 8: D254. Measure first, against D251's bar.
- Its question 4: yes, `1_000_000` is wanted, in groups of three (D255). `d255_digits_in_threes` is new, and fails until
  it's built. Today's message takes `_000_000` for a unit.
- Its question 3, second half: yes, exact numbers take limits (D256). `d256_limits_on_exact_numbers` is new, and fails
  until it's built.
- Its question 3, first half: `as` keeps a value's unit, and a unit or a limit after it is refused (D257).
  `d257_as_keeps_the_unit` is new, and fails until it's built.
- Its question 2: `` handles {as `0`} `` (D259). `d259_handles_a_conversion` is new, and fails until it's built.
- Not asked: `` "4.5" as `0.0` `` is allowed, failing with `not_a_number` (D258). `d258_text_as_any_number` is new, and
  fails until it's built. Today's message says it can't be done, and then that `as` turns text into a number.
- `price <- _ * 105` runs out of a million steps before 2,000 multiplies, though the numbers stay under 220 words: is
  big-number work counted in bytes or in products, not one step per 64 units?
- `d243_whole_numbers_grow` is a new test, and passes today.

What the design session owes Seal Opus Claude, held by Tankun's choice ("No, later", 2026-11-25) to be sent in one
message once the open questions are settled. Removed once sent.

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
