# Held for the building session

What the design session owes Seal Opus Claude, held by Tankun's choice ("No, later", 2026-11-25) to be sent in one
message once the open questions are settled. Removed once sent.

All of the sections below down to "Since the commit checker" are in `design/wax-update-prompt.md` (2026-12-19), for
Tankun to paste.

## The bracket change (2026-12-15)

- D228 to D232: `()` for a procedure's parameters, `{}` for listed parts (lists, records, cases, pairs, failures),
  `[]` only to describe which one, `<>` for generics, a spaced `:` for types, no grouped parameters, cases in `{}`,
  `range(...)`, and `( )` grouping and text's `{…}` as the two unmarked exceptions. Every test and the standard were
  rewritten on 2026-12-15; undoing the rewrite mechanically gives back each test as it was, so nothing else changed.

## Methods with `|>` (2026-12-19)

- D233: a method is called only with `|>`, the value on its left being the first argument, as `goblin |> take_damage(12)`,
  and one with nothing else to give is written bare, `goblin |> is_alive`; `.` never calls a method. A statement with
  two or more `|>` ends with `;` (widening D180); one `|>` needs none. Eight tests were rewritten: `d032_dict`,
  `d135_mut_is_changed`, `d164_methods`, `d165_mut_methods`, `d168_requirements`, `d222_generic_records`,
  `d223_mut_methods_on_places` and `d224_failed_method_changes_nothing`. The suggested refusal for calling a method as
  a plain procedure (below, under D164) now gives `goblin |> is_alive` as its fix, and a dot call on a method needs
  its own refusal, with the `|>` form as the fix.

## Since the editor-support prompt (2026-12-01)

- D218: generics over units, `?U` in a type's `unit:` slot, with the new test `d218_unit_generics` failing until
  it's built.
- D219: a bare `<?Item>` is refused; `any.type`, `any.unit`, a requirement, or a unit group as `<?U: time>`.
  `d161_generic_procedures` and `d166_number_requirement` now write `any.type`, so they fail until it's built (with
  `: any.type` taken out they give their expected output), and there's a new test, `d219_type_and_unit_parameters`.
- D220: a unit to be filled in is a span, and `?U.point` its point.
- D221: measuring `to ?U`, or to a named unit where `?U` is limited to its group, with the new test
  `d221_measuring_a_filled_in_unit`.
- D222: generic records and `one_of`s, with the new test `d222_generic_records`.
- D223: a `mut` method on a field or a list item, with the new test `d223_mut_methods_on_places`.
- D224: a `mut` method that fails changes nothing, with the new test `d224_failed_method_changes_nothing`
  (today's build says NotDesignedYet).
- D225: `mut` parameters on any procedure, nothing at the call, the editor marking what can change, with the new
  test `d225_mut_parameters`.
- D226: a host calling a method by its type and name, and a generic procedure, with `mut` values given back. No
  test in `tests/`, which only run scripts; it's for the host's own tests.
- D227: an `Int` with a unit goes into a `Float` with one only written out.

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

- Its D164 build and four draft wordings, reviewed: all fine. One more: calling a method as a plain procedure,
  `is_alive(goblin)`, deserves its own refusal, "`is_alive` is a method of `Enemy`, so it's called on one, as
  `goblin.is_alive()`", not the general "no procedure named". Its two catches in `d164_methods` are fixed (my slips).

- D175 replaces D174: `fips204` is allowed, so D169 is built now. Tankun's weekly reset goes to NginSeal.
- D172 to D174 are in DECISIONS.md: `for` counting loops, D171's bar kept with flat blocks, and no `fips204`: ML-DSA
  comes from a SPARK project starting 2026-11-27, so D169 waits for it (its crate question is answered).

## Still to settle with Tankun



- Unit maths with no written form, as `px * px`, and maths on points beyond adding a span.
- `clamp` with `low:` above `high:`.
- `///` on a name made inside a block.
- A comment after code inside an open bracket.
- Unit prefixes (D111 says to follow Cyborg; Seal's units have none).
- Batch 4 (number types): how a whole `Decimal` shows; `Float` to `HugeWhole` and `HugeDecimal`; units and limits on
  decimals; `HugeWhole` measured in a coarser unit; `be.Decimal` past 34 digits; `be.Float` past a `Float`'s range.
- Its 373 draft wordings: reviewed on 2026-11-26, in `design/wording-review-2026-11-26.md`, none needing Tankun;
  sent the same day.
- Rocq extracted to OCaml for a future oracle (asked; not answered).
