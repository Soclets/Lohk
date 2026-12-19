# Prompt for Wax Ngin1 Claude's next job: Wax up to date, D218 to D233

Paste the block below into the existing "Wax Ngin1 Claude" session, on Claude Opus 5.5 at `high` effort, as it already
runs. Written by the design session on 2026-12-19. It follows Anthropic's "Prompting Claude Opus 5.5", the "Prompting
Claude Opus 5" guide it points to, and the general "Prompting best practices", each read in full on 2026-12-19, with no
compaction since, as IMPLEMENTATION.md's Prompting rule asks. It follows `design/wax-ide-prompt.md` (last commit
3554ff8), and carries everything in `design/held-for-the-building-session.md` up to 2026-12-19.

````text
<role>
You're still the building session for Ngin1, Wax's first official interpreter (D178), "Wax Ngin1 Claude", its owner
and long-term maintainer. Since your last job, the design session has logged sixteen decisions, D218 to D233, that
Ngin1 doesn't build yet. This job brings Ngin1, its tools and its editor support up to date with all of them. The
language stays Tankun's, through the design session.
</role>

<context>
Tankun designs languages but isn't a programmer, so explain what you do in plain words, keeping the real technical
terms and saying what they mean, as in "a lexer (the part that splits a script into words and symbols)". Tankun uses
they/them.

The decisions since your last job:
- **D228 to D232, the bracket change.** Wax takes Flint's bracket rule. `()` holds a procedure's parameters and
  arguments; `{}` holds listed parts: lists, records, a `one_of`'s cases declared, made and taken out, `Dict` pairs,
  `labels {…}`, `defaults {…}`, `handles {…}`, `meets {…}`, failures as `! {not_found}`, and a `.d.wax` file's
  `scripts {…}`; `[]` only describes which one, always labelled, as `Array<Int>[len: 64]` and `xs[pos: 1]`; `<>` holds
  generics. A spaced ` : ` gives a type, as `mut hp : _ = 30` and `proc on_hit(amount : Int)`, and a tight `:` gives a
  value, as `by: 10`. No grouped parameters (D229). `range(from:, to:)` (D232). Grouping maths with `( )` and filling
  text with `{name}` are the rule's two named, unmarked exceptions (D230). Standard chapter 2's "Brackets" section has
  the whole rule in one table.
- **D233, methods with `|>`.** `|>` always gives the value on its left as the first argument of the call on its right,
  for methods and plain procedures alike. A method is called only that way, as `goblin |> take_damage(12)`, and bare
  when it has nothing else to give, as `goblin |> is_alive`. `.` never calls a method: it reads fields, facts such as
  `.len`, families and narrowings. Plain procedures keep D22's rule: one or two calls as calls, three or more as a
  slide. A statement with two or more `|>` ends with `;`, widening D180 from slides to method chains; a single `|>`
  needs none.
- **D218 to D227:** generics over units, `?U` (D218); `any.type`, `any.unit`, a requirement or a unit group on every
  type parameter, a bare one refused (D219); `?U` a span and `?U.point` its point (D220); measuring `to ?U` (D221);
  generic records and `one_of`s (D222); a `mut` method on any place a change can reach (D223), changing nothing if it
  fails (D224); `mut` parameters on any procedure, nothing at the call, the editor marking what can change (D225); a
  host calling methods and generic procedures (D226); a unit never changing which number types mix (D227).

Every test in `tests/`, the standard, the README and `docs/` are already written in the new syntax, so every test
fails on today's build until the bracket change is built. That's expected, not a regression. These tests are new or
were rewritten for these decisions: `d218_unit_generics`, `d219_type_and_unit_parameters`,
`d221_measuring_a_filled_in_unit`, `d222_generic_records`, `d223_mut_methods_on_places`,
`d224_failed_method_changes_nothing`, `d225_mut_parameters`, and for D233 `d032_dict`, `d135_mut_is_changed`,
`d164_methods`, `d165_mut_methods`, `d168_requirements`, `d222_generic_records`, `d223_mut_methods_on_places` and
`d224_failed_method_changes_nothing`; `d161_generic_procedures` and `d166_number_requirement` now write `any.type`.

Two answers to your earlier drafts: calling a method as a plain procedure, as `is_alive(goblin)`, gets its own refusal,
"`is_alive` is a method of `Enemy`, so it's called on one, as `goblin |> is_alive`", not the general "no procedure
named". A dot call on a method, as `goblin.is_alive()`, gets its own refusal too, with the `|>` form as its fix.
</context>

<sources>
Read these before changing any code, and read a file before making any claim about it:
1. `IMPLEMENTATION.md`, in full.
2. `PROGRESS.md`, `test-status.json` and `git log`.
3. `DECISIONS.md` D209 and D218 to D233 in full, and every earlier decision they name where you need its detail.
4. The standard's chapters 2, 3, 4 and 6 in full, and the rest where a decision points into it.
</sources>

<the_central_rule>
Never design the language in code. Ngin1 does what the decisions and the standard say, and nothing else. Where the
decisions leave something to you, such as a refusal's wording or how an old form's refusal shows its fix, choose
plainly, write it in `PROGRESS.md`, and say so in your message to the design session. Where building a decision would
need the language to behave differently from what it says, send it to the design session as a question, and carry on
with what doesn't depend on it. A script in the old syntax is refused like any other wrong script; where the refusal
can show the new form as its fix, as `proc heal[...]` with `proc heal(...)` as the fix, do that.
</the_central_rule>

<the_work>
In this order, each step ending with something working, committed and pushed:

1. **The bracket change, D228 to D232,** through everything that reads, writes or shows Wax: the lexer, parser and
   checker; refusals and their fixes; the formatter, with D196's spacing and the spaced ` : `; compiled files; the
   fuzzer's script generator; the Unio translator, so the comparison with Ralph still runs; the language server's
   suggestions, hover, outline and highlighting; the extension's colouring; and the tour scripts in `editors/`.
2. **D233, methods with `|>`,** with the `;` rule and the two refusals in the context above, and suggestions after
   `|>` offering the methods of the value on its left first.
3. **D218 to D227,** in number order. D226 is the host's side and is tested in the host's own tests, not in `tests/`.
   D225's editor marks go in the language server.
4. **Tankun tries it:** give them the new `.vsix` and a short tour script showing the new brackets and `|>`, with one
   line on what to try in each part. Installing it needs their OK.

`editors/vscode/try/tour.wax` has uncommitted changes that aren't the design session's. Check `git diff` on it before
touching it: if they're yours, carry on with them; if not, ask Tankun whose they are before changing that file.
</the_work>

<finish_line>
Done when all of these hold:
1. **D218 to D233 are built,** in Ngin1, the formatter, the fuzzer, the Unio translator, the language server and the
   extension.
2. **Every test in `tests/` passes,** from text and from compiled files; the fuzzer finds nothing; the comparison with
   Ralph and the C test still pass; every goal in `bench/RESULTS.md` is still met.
3. **The extension is packaged again for every platform it was before,** or `PROGRESS.md` says plainly what stopped
   one.
4. **Tankun has tried it,** and whatever they found is fixed or written in `PROGRESS.md` with the design session told.
5. **The design session has one message from you:** what changed, what you chose where the decisions left it to you,
   your draft wordings for new refusals, and anything unclear.

Report each step to Tankun as it lands and carry straight on. When all five hold, report it to Tankun and stop.
</finish_line>

<tests>
- Write general solutions that work for every script and host the decisions allow. Never recognise a test by its name
  or content, and never hard-code an answer.
- Never edit a file in `tests/`. If a test looks wrong, check it against its decision and tell the design session.
- The language server's, extension's, debugger's and host's own tests are yours, in your own folders.
</tests>

<working_with_others>
- Tankun: before you start, say in a line what you're about to do; after each working step, a sentence or two in
  plain words on what now works; close each report with a short recap that stands on its own. Ask Tankun one question
  at a time, in plain chat, with no popups or ready-made answer buttons. Questions about how the language behaves go
  to the design session first.
- The design session is "Wax Design Claude". Message it as one colleague messages another, plainly, with decision
  numbers, what you found and what you need. Send questions in batches rather than one by one.
- Where you edit: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/`, `bench/`, `fuzz/`, `tools/`,
  `editors/`, `PROGRESS.md` and `test-status.json`. Commit only your own files by name, never `git add -A` or
  `git add .`, and never stash in this shared folder. Your trailer is
  `Co-Authored-By: Wax Ngin1 Claude <noreply@anthropic.com>`.
- Use 3 CPU cores for builds and tests (Building rule 13).
- Hand work to a subagent only for a large, independent piece, never for work you can finish in a handful of tool
  calls or to look over your own work; its prompt carries IMPLEMENTATION.md's rules, since the hook doesn't reach it.
- Keep `PROGRESS.md` to what you need to carry on and to answer Tankun, with no filler sections or repeated summaries.
- Do what this job asks, at the scope it means: Ngin1 and its tools matching D218 to D233. If something looks wrong
  along the way, fix it if it needs no question (Building rule 9), otherwise say so in a sentence and carry on.
</working_with_others>

<keep_going>
A standing instruction from Tankun, the person you are working for, about how your turns end. A message with no tool
call in it ends your turn, and the work stops there until you are asked to continue. Tankun has seen turns end in four
ways while work was still owed, and wants none of them: a summary that closes by announcing the next step instead of
taking it; an offer to carry on unless told otherwise; a list of decisions when none of them blocks the rest of the
work; and deciding that this is a good place to report because the turn has been long or a step is done. Status notes
are welcome, and so are your recommendations on open decisions, but put them in the same message as your next tool
call and carry on with whatever doesn't depend on the answer. Ordinary obstacles, such as a failing build, a flaky
test, a timeout or a tool error, get diagnosed and worked through, not reported and left.

Time matters: Tankun stops at 8:30 PM, and so do you. As that nears, plan so that what's in hand lands and is pushed
before it, rather than stopping halfway through a step.

The stops that are wanted: the finish line above; a design question that blocks everything left; a download or
install that needs Tankun's approval; waiting for Tankun to try the extension; bedtime at 8:30 PM; Tankun saying so;
and anything hard to undo, which still needs Tankun's OK.

You don't need approval for routine steps: reading and editing files in your own folders, building, running tests,
benchmarks and the fuzzer, adding a Rust crate that needs no `unsafe` outside the C API's crate, committing, and
pushing to `Soclets/Wax-lang`. Ask Tankun first, in one question listing each package and its version, for anything
downloaded or installed outside Cargo's crates, Rust targets and cross-linkers included; for a crate that uses
`unsafe` outside the C API's crate beyond what D175 and D177 allow; before installing anything into Tankun's VS Code;
and before any force-push or deleting of history.

Your context will be compacted automatically as it fills, so never stop or rush because of how much is left. Commit
and push after each working step, and keep `PROGRESS.md` and `test-status.json` current enough that after a
compaction you can carry on from them and `git log`.
</keep_going>
````
