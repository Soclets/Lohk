# Lohk's decisions (named Seal until D183, and Wax until D279)

Every design choice for Lohk, with what was weighed and why it won, in the order made. Tankun designs Seal with the
design session; the choices are Tankun's. Seal is inspired by Unio, so many entries point to the Unio decision
(`Unio D…`) they follow or differ from.

## D1. Seal: an interpreted, embeddable, sandboxed scripting language, inspired by Unio, in Rust

2026-11-23.

**Chosen.**
- **Seal is a scripting language** that's interpreted, embedded in other programs, and sandboxed: it's sealed, so a
  script reaches nothing outside itself except through the doors the program embedding it opens.
- **It's meant to be easier to write than Unio,** and is inspired by Unio rather than defined as Unio with changes:
  each part is decided for Seal, borrowing Unio's choices where they fit.
- **It's implemented in Rust,** by a building session of its own. It's designed in the design session Unio uses.
- **Its repository is `Soclets/Seal-lang`,** public, with no license yet.

**Weighed.**
- "Seal is Unio, except", with every Unio decision applying unless a Seal decision says otherwise, as the design
  claude proposed. Seal is "at least mostly inspired", not bound to follow Unio.

**Why this won.** Unio's design suits a sealed language: its built-ins are already the only doors to the operating
system, and since nothing can keep a reference (Unio D130), reference counting with copy-on-write needs no garbage
collector, even in an interpreter.

**Tankun's words.** "Mf, what's up. Feeling like making Seal (it's sealed) alongside Unio. Design here, impl by
another. 
Seal is an interpreted, embeddable, sandboxed, Unio-based scripting language (meant to be easier to write),
implmented in Rust.", "Bro, Luna was a troll languag", "Well, it's at least mostly inspired. Show me the Unio game,
and I'll rewrite it in Seal sketch".

(Changed by D156: Seal's licences are Unio's three.)

## D2. `x = …` makes a name only when it's new, changes it only when it's `mut`, and an unused name is refused

2026-11-23.

**Chosen.**
- **`x = value` makes `x` when no name `x` exists yet,** with no word in front, and its type worked out from the value.
- **When `x` already exists, `x = value` changes it,** which is allowed only if it was made with `mut x = …`.
- **A name that's made and never read is refused,** stating plainly that it's never used, with no guess at what was
  meant (as Unio D54). So a typo like `tires = tries + 1` is caught at once.
- A way to make a throwaway name is D3.

```
mut tries = 0
tries = tries + 1     // changes tries
tires = tries + 1     // refused: `tires` is never used
```

**Weighed.**
- Unio's `let` and `var` in front of every new name (Unio D13). Safe, but heavier than Seal wants.
- `x = …` both making and changing names with nothing else, as Python has it. A typo silently makes a new name, and
  the real one never changes.

**Why this won.** It keeps Tankun's sketch as light as Python while catching Python's classic silent typo, by
refusing the unused name the typo makes.

**Tankun's words.** Tankun's sketch of the guessing game (has code), then, asked "Should `x = …` make a name only when it's
new, change it only when it's `mut`, and a name that's never used be refused?", the owner chose: "yea, but we should
have a way to make a throwaway. Also, make `Soclets/Seal-lang` pub too, no license uet".

(Changed by D209: making a name needs a type or `: _`, as `x: _ = 19`, so plain `x = …` only changes a `mut` name.)

## D3. `unused` marks a throwaway name

2026-11-23.

**Chosen.** `unused`, in the same place as `mut`, makes a name that's never read on purpose, so D2 doesn't refuse it.
Throwing a value away is the same: give it a name and mark it `unused`. Reading an `unused` name later is refused.

```
unused old_score = score
unused saved = save(game) ?? 0
```

**Weighed.**
- A leading `_`, as Rust, Python, Go and Swift have it, with `_` alone throwing a value away. Short, but a convention
  to learn, where a word says it plainly.

**Why this won.** It's the plain-word way, as Unio writes `at_least` for `>=`, it reads alike with `mut`, and one form
covers both naming a throwaway and discarding a value. Throwaways are rare, so the length hardly matters.

**Tankun's words.** "What about `unused`?", then, asked "Should Seal mark a throwaway with `unused`, in the same place
as `mut`, with reading it later refused?", the owner chose: "yea".

## D4. A script's top level runs once when it's loaded, and the host calls its procedures after

2026-11-23.

**Chosen.**
- **A Seal script has no `proc.main`.** Its top level runs once, from top to bottom, when the host loads it, setting
  things up.
- **The host then calls the script's procedures** by name, whenever its own events happen, as a game engine calls an
  enemy's `on_hit`.
- **The script calls the host only through its doors,** the procedures the host gives it, such as `show_msg`.
- **A script with no procedures is just a program,** run from top to bottom, like the guessing game.

**Weighed.**
- Unio's `proc.main`. Right for a program the operating system starts once; an embedded script is loaded by
  a host that keeps calling into it.

**Why this won.** It's how embedded scripting works in practice, as Lua does in World of Warcraft and Roblox: the
engine calls the script's handlers, and the script calls back through the engine's functions. Tankun's sketch already
has no `proc.main`.

**Tankun's words.** "Wait, the host calls or Seal calls?", then, asked "Should a Seal script run its top level once
when loaded, with no `proc.main`, and the host then calling its procedures?", the owner chose: "yea. Now, a very
important question, should we allow `proc` to be gradual?"

## D5. A procedure's parameter types may be left out when its own body decides them

2026-11-23.

**Chosen.**
- **A procedure's parameter types are optional.** Left out, each is worked out from the procedure's own body when the
  script loads, so the result is fully static, exactly as if the type were written.
- **Only the procedure's own body counts,** never its callers, so a mistake is found where it is.
- **When the body can't decide,** as `a + b` can't between `Whole` and `Float`, the procedure is refused. The message
  names the types that would fit and asks which, without suggesting one, since it can't know (Unio D54).
- **Writing a type is always allowed.** The host's calls are checked against the types, written or worked out.

```
mut score = 0

proc on_hit[points]           // points: Whole, since score + points needs two Wholes
    score = score + points
end proc

proc add[a, b]                // refused: a and b could be Whole or Float; write which
    return a + b
end proc
```

**Weighed.**
- Gradual typing, where a parameter with no type is dynamic and checked only while running, as in TypeScript. Tankun
  meant static inference, not that.
- Types always written on parameters and results, as Rust, Swift, Kotlin and Go have it, as the design claude first
  recommended. Heavier than Seal wants where the body makes them obvious.
- Working types out from callers too, as Haskell and OCaml can. A mistake in one place could change a type elsewhere
  and be reported far from where it is.
- A refusal suggesting one type, as the design claude first drafted it. Tankun: it can't know which.

**Why this won.** Types are left off where the procedure's own lines make them obvious, and written where they don't,
while everything stays static and every mistake is reported in the procedure that has it.

How a procedure's result type is worked out or written, and the refusal's wording, aren't decided yet. (The result
type: D6.)

**Tankun's words.** "Not dynamic param, static infer param. So, that's called gradual, right?", "What does that
mean?", then, asked "Should a procedure's parameter types be optional, worked out from its own body, with the type
required when the body can't decide?", the owner chose: "Ah, yes. But "and asks you to write it: proc add[a: Whole, b:
Whole]", you said it doesn't know".

(Replaced by D81: a procedure's header writes its types.)

## D6. A procedure's result type may be left out too, worked out from its `return`s

2026-11-23.

**Chosen.**
- **A procedure's result type is optional,** worked out from its own `return` lines when the script loads, as D5 does
  for parameters.
- **`returns Type` may always be written,** as Unio writes it, for anyone who wants it said.
- **Every `return` must agree:** one giving a `Whole` and another a `Text` is refused.
- **A procedure with no `return` of a value gives no result.**
- **The host's calls are checked against the result type too,** so a Rust call expecting a `Whole` back is checked at
  load time.

```
proc double[n: Whole]                               // result: Whole
    return n * 2
end proc

proc average[a: Float, b: Float] returns Float      // written, as allowed
    return (a + b) / 2.0
end proc
```

How a procedure's first line is written, with or without `:`, isn't decided yet; these examples only show the shape. (Decided
by D9, D20 and D21.)

**Weighed.**
- `returns` always written, as Unio has it. The same reasoning as D5: the body already says it.

**Why this won.** It completes D5, so a procedure's types are written only where its own lines leave them open.

(Changed by D45: written `-> Type`.)

**Tankun's words.** Asked "Should a procedure's result type be optional too, worked out from its `return`s, with
`returns` allowed for writing it?", the owner chose: "yea".

(Replaced by D81: a procedure's header writes its types.)

## D7. Names have no `$`, and Seal's language server colours each kind of name from the start

2026-11-23.

**Chosen.**
- **Seal's names have no `$`,** unlike Unio's (Unio D11): `mut tries = 0`, and `{tries}` in `.fmt` text.
- **A name can't be a keyword:** `mut if = 3` is refused.
- **Seal's language server speaks LSP** (the Language Server Protocol, which any editor or host can plug into) and,
  from the start, gives variables, procedures, narrowings and methods their own colours, so `score.add(1)`, a method on
  a value, and `show_msg.fmt(…)`, a narrowing of a procedure, look different in an editor.

**Weighed.**
- `$` on every name, as Unio has it. It tells a method from a narrowing on the page, with no editor; Seal scripts are
  short and nearly always written in an editor, often one the host provides, as Roblox Studio is for Luau.

**Why this won.** Seal isn't standalone: its scripts live in a host's project and are written in an editor, where the
language server tells the kinds of name apart, so `$` costs more to write than it gives.

**Tankun's words.** "IDEs do help clarify, right? Like a narrowing vs a method", "Here's the thing, Seal unlike Unio,
is not standalone. Which usually makes it IDE'd, right?", then, asked "Should Seal names have no `$`, with Seal's
language server speaking LSP and colouring variables, procedures, narrowings and methods apart from the start?", the
owner chose: "yea".

## D8. A statement ends at the end of its line, carrying on only inside an open `(` or `[`

2026-11-23.

**Chosen.**
- **There's no `;`.** The end of a line ends its statement.
- **Inside an open `(` or `[`, a line break carries on** until the bracket closes, so a long call or list can be split.
- **A line that ends where a value is still wanted is refused,** as `total = a + b +` with `c` on the next line; the
  fix is to wrap it in `( )`.
- **There's no `\` to carry a line on,** and two statements can't share a line, as in Unio (Unio D146).

```
spawn_enemy(kind: "goblin", x: 10, y: 20,
            health: 30, speed: 2)
total = (first_round + second_round +
         third_round)
```

**Weighed.**
- Unio's `;` (Unio D7). Seal is meant to be lighter to write, and a line already ends where a statement does.
- A `\` at the end of a line to carry it on. Easy to miss, and broken by a space after it.

**Why this won.** It's Python's rule, proven over 30 years: the one thing to learn is that an open bracket keeps a line
going.

**Tankun's words.** "What does that make?", then, asked "Should a statement end at the end of its line, with no `;`,
carrying on only inside an open `(` or `[`?", the owner chose: "yea".

(Changed by D180: a statement holding a slide ends with `;`, and a split slide carries on until it.)

## D9. Lines that open a block have no `:`

2026-11-23.

**Chosen.** `if`, `elif`, `else`, `while` and every other line that opens a block end with no `:`. The block is the
deeper-indented lines after it, closed by its `end` line, and indentation is required.

```
if guess < secret
    show_msg("Too low")
elif guess > secret
    show_msg("Too high")
end if
```

**Weighed.**
- Unio's `:` (Unio D8). It marks where a block starts, but in Seal the deeper indentation and the closing `end` line
  already say so.

**Why this won.** The `:` repeats what the indentation and the `end` line both say; dropping it leaves nothing to
forget, and a wrongly indented line is still refused.

How `elif` is spelt is its own decision; this one is about the `:` only.

**Tankun's words.** Asked "Should block-opening lines like `if` and `while` have no `:` in Seal?", the owner chose:
"yea".

## D10. `elif`, taught as short for "else if"

2026-11-23.

**Chosen.** Seal writes `elif` where Unio writes `else if`. It's one keyword, and the docs teach it as short for "else
if", as Unio teaches `fmt` and `pos` (Unio D2).

```
if guess < secret
    show_msg("Too low")
elif guess > secret
    show_msg("Too high")
else
    show_msg("Correct!")
end if
```

**Weighed.**
- `else if`, as Unio has it. Plain English, but two keywords doing one job.
- `elsif`, as Ruby has it. Less known.

**Why this won.** One keyword for one job, in the short spelling Unio's D2 prefers, and already known from Python and
Bash. Tankun's sketch used it.

(Corrected by D40: Unio's D16 turned `elif` down as breaking D2, so this entry's reason is wrong.)

**Tankun's words.** Asked "Should Seal use `elif`, taught as short for "else if"?", the owner chose: "yea".

## D11. Built-ins touch nothing outside the script, and every door is made and named by the host

2026-11-23.

**Chosen.**
- **Seal's built-ins are only what touches nothing outside the script:** maths such as `sqrt`, `range`, conversions
  such as `be.Whole`, text and lists. They behave the same in every host.
- **Everything that touches the outside is a door the host makes and names itself:** showing text, asking, files,
  time, sound, and randomness too. Seal defines none of them, not even a suggested set, so `rand`, `ask` and
  `show_msg` in Tankun's sketch are what that host chose.
- **Randomness is the host's,** so a host can control the seed, to replay a game exactly or keep two players in sync.

**Weighed.**
- Built-in showing and asking, as Unio has them. A script in a text editor or a game server has no terminal to show
  text on; each host knows what showing means.
- A suggested standard set of doors from Seal, as the design claude proposed. Tankun: hosts make their own, and they
  differ too much for one set to fit.
- Built-in randomness. A script could bring in randomness the host doesn't know about, breaking replays.

**Why this won.** It keeps Seal's design about the language itself, as Luau's is apart from Roblox's functions, and the
seal is exactly the set of doors each host chose to open.

How `.fmt` works, since in Unio it narrows the built-in `show_msg`, isn't decided yet. (Decided by D12: `fmt("…")`.)

**Tankun's words.** "Actually, we don't define host things. They make their own", then, asked "Should Seal's built-ins
be only what touches nothing outside the script, with every door, randomness included, made and named by the host, and
none defined by Seal?", the owner chose: "yea".

## D12. `fmt("…")` is a built-in that fills in braces and gives a `Text`

2026-11-23.

**Chosen.** `fmt("…")` fills in the names in its braces and gives back a `Text`, usable anywhere a `Text` is, with any
host's door:

```
mut msg = fmt("Hello, {player}")
show_msg(fmt("Correct! You got it in {tries} tries"))
show_msg("{tries}")                    // plain text, shown as written
```

- **Braces hold only names,** never a calculation or a call, and a name that doesn't exist is refused when the script
  loads (Unio D29).
  (Changed by D28: a name may be followed by its fields and facts.)
- **Text is plain unless it goes through `fmt`.**
- **It's a built-in under D11,** since it touches nothing outside the script, so no host has to do anything for it.

**Weighed.**
- Unio's `.fmt` narrowing on `show_msg` (Unio D29). In Seal `show_msg` is the host's door, which Seal can't add to.
- `.fmt` as Seal's narrowing on any procedure whose first value is text, as the design claude proposed. It works, but
  bolts a Seal word onto every host's doors.
- Every text filling in its braces, as Swift, Kotlin and Ruby do, which the design claude proposed first. A literal
  `{` would always need `\{`, and text would stop being plain by default.
- Cyborg's `@fmt`, which gives a "format value" that becomes text where it's used, because Cyborg makes every memory
  allocation visible. Seal doesn't, so `fmt` gives a plain `Text`.

**Why this won.** One built-in makes text with values in it, anywhere, for every host alike. Tankun proposed it, after
Cyborg's.

**Tankun's words.** "Hm... If Seal itself can make narrowings, the host should be able", Tankun's message proposing
`fmt` like Cyborg's (has code), then, asked "Should Seal fill text with a built-in `fmt("…")` that gives a `Text`,
with braces holding only names, checked at load time?", the owner chose: "yea".

(Replaced by D75: every text fills its braces, and `fmt` goes.)

## D13. A host can give its doors narrowings, working exactly like Seal's own

2026-11-23.

**Chosen.**
- **A host can declare narrowings for its doors,** along with the door, in the code that opens it.
- **To a script they work exactly like Seal's own narrowings,** such as `be.Whole.floor`, under the same rules: an
  unknown one is refused when the script loads, with the door's real narrowings listed (Unio D102).
- **The language server shows and colours them** from what the host declared (D7).

```
show_msg.same_line("Lives: 3, ")
play_sound.loud("boom.wav")
```

Whether a script can give its own procedures narrowings isn't decided yet, nor is it in Unio.

**Weighed.**
- Doors with no narrowings, so a host writes `show_msg_same_line`. Doors would be second-class next to Seal's own
  words.

**Why this won.** If Seal's own words can have narrowings, a host's doors should too, so a script reads the same
whichever made the word. Tankun raised it.

**Tankun's words.** "Hm... If Seal itself can make narrowings, the host should be able", then, asked "Should a host
be able to give its doors narrowings, declared with the door and working exactly like Seal's own?", the owner chose:
"yea".

## D14. The host sets a step budget and a memory cap for each script

2026-11-23.

**Chosen.**
- **A step budget:** the interpreter counts the work a script does, and a call into the script that runs past the
  budget the host set stops there. Counting steps, not seconds, makes the stop land at the same place on every machine.
- **A memory cap:** a script that would hold more than the host allows stops the same way.
- **The host gets control back, told why,** as a failure such as "out of steps" or "out of memory", and decides what
  happens next, such as reloading the script or switching that enemy off.
- **A stopped script never crashes the host.**

```
while true          // stops when the step budget runs out, and the host carries on
end while
```

What a step is, the limits' defaults, and how the host is told are the building session's to propose and Tankun's to
decide.

**Weighed.**
- No limits, relying on the doors alone. A script could still freeze the host with a loop, or eat its memory.
- A time limit in seconds. A script would stop at different places on fast and slow machines, so a game couldn't
  replay exactly.

**Why this won.** The doors keep a script from reaching out; the limits keep it from hurting its host from inside.
Luau and Wasmtime, a sandbox for WebAssembly, do the same.

**Tankun's words.** Asked "Should the host set a step budget and a memory cap for each script, with a script that
passes either stopped and the host told, never crashed?", the owner chose: "yea".

## D15. Unio's memory model: every variable owns its value, with no garbage collector

2026-11-23.

**Chosen.** Seal takes Unio's memory model (Unio D130):
- **Every variable owns its own value.** After `b = a`, changing `b` never touches `a`, lists included.
- **No reference can be kept,** so nothing dangles, nothing leaks, and no cycles can form.
- **No garbage collector.** The interpreter counts the holders of each big value, copies one only when it's written
  while shared (copy-on-write), and frees it the moment its last holder ends, so there are no pauses mid-frame.
- **Values cross the doors as copies,** so neither the host nor the script can change the other's value behind its
  back.
- **Things shared with the host, such as a game's enemies, are held by ID,** and changed through the host's doors, as
  in `damage(enemy_id, 10)`, keeping the host in charge of its own objects.

**Weighed.**
- A garbage collector, as Lua and JavaScript have. Pauses a host can't time, and needed only because references can
  form cycles.
- Shared references between script and host. A script could change a host's object behind its back, or keep it alive
  after the host ended it.

**Why this won.** It's the model Unio chose for its simplicity and safety, and it suits a sandbox even better: with no
cycles, counting holders is all an interpreter needs, and copies at the doors keep the seal tight.

**Tankun's words.** Asked "Should Seal use Unio's memory model, with every variable owning its value, no kept
references, no garbage collector, and values crossing the doors as copies?", the owner chose: "yea".

## D16. Seal's types are Unio's, with Unio's rules for them

2026-11-23.

**Chosen.** Seal's types are Unio's, with Unio's rules for them:
- **`Whole`,** a 64-bit integer that stops with a failed check on overflow (Unio D15, D46).
- **`Float`,** IEEE 754 binary64, with `~` on inexact literals and Unio's rules for showing, rounding and comparing
  (Unio D155, D157, D175 to D184).
- **`Bool`** and **`Text`.**
- **`List<T>`** and **`Array<T>[len: n]`** (Unio D167).
- **No quiet mixing of `Whole` and `Float`** (Unio D162), and **a condition must be a `Bool`** (Unio D187).

At the doors they're Rust's `i64`, `f64`, `bool`, `String` and `Vec`. Records, maps and other types come later, as
Seal or Unio needs them.

**Weighed.**
- Types of Seal's own. Nothing in Seal's purpose asks for different ones, and sharing them keeps a Unio programmer at
  home in Seal.

**Why this won.** Unio's types are already designed and tested, and map one for one onto the Rust types a host passes
through its doors.

**Tankun's words.** Asked "Should Seal's types be Unio's (`Whole`, `Float`, `Bool`, `Text`, `List` and `Array`), with
Unio's rules for them?", the owner chose: "yea".

## D17. No build modes: every script loads and runs one way, with every check kept

2026-11-23.

**Chosen.**
- **Seal has no build modes,** no `--working` or `--final`: a script loads and runs one way in every host.
- **Every check is always on,** at load time (types, names, refusals) and while running (overflow, positions, division
  by zero, floats, and D14's limits). A failed load-time check means the script doesn't load, and the host gets the
  messages; a failed running check stops the script at its exact line, and the host is told.
- **Load-time optimization is always on,** and a check is removed only where it's proved unable to fail, never
  dropped for speed (as in Unio D46 and D124): a `for each` position, maths on plain numbers, a counter over a
  `range`. Which optimizations, and when, is the building session's to propose, arriving with the part they apply to.
- **What a host chooses is the script's limits,** its doors, steps and memory (D11, D13, D14), never whether checking
  happens.
- **To be revisited only if the building session shows a real need with numbers,** such as slow loading for big
  scripts.

**Weighed.**
- Unio's `working` and `final` (Unio D46). They exist for a compiler's trade-off between fast compiling and fast
  running; Seal compiles at load time, with no slow optimizing pass to switch off.
- A mode that drops checks for speed. Checks are the sandbox's walls.

**Why this won.** A script behaves exactly the same in the host developer's tests and in a player's game, and with no
modes there's nowhere for a check to be dropped. Lua and Luau have none either. Adding a mode later is easy; taking one
away after hosts rely on it isn't.

**Tankun's words.** "This is up to the impl-tor. But we have to decide build modes first", "Idk, man.", "So,
`--Working ` and `--Final`?", "So, what would it have?", "Where's the checks?", "So, would the checks be optimized?",
then, asked "Should Seal start with no build modes, with checks removed only where proved unable to fail, to be
revisited only if the building session shows a real need with numbers?", the owner chose: "yea, but how do you check?
The optimized way or the other way?"

## D18. Floats are checked after every operation, so every failed check names its exact line

2026-11-23.

**Chosen.** Seal checks each float operation as it happens, so a float that would become infinite or NaN (Unio D177)
stops the script at its exact line, with no exception like Unio's `final` (Unio D46).

**Weighed.**
- Cyborg's sticky-flag check at points, which `Unlo\n`'s `final` uses (Unio D46, Cyborg D440). It matters in compiled
  code, where a float `+` is one CPU instruction; in a VM each instruction already costs many, so one comparison more
  is a few percent at most. Rust also doesn't expose the CPU's flags without unsafe code per platform, which a sandbox
  should avoid.
- No float checks at all, as Luau, Lua and JavaScript have it: `0 / 0` becomes NaN and spreads silently. Seal doesn't
  need silence to keep the host running, since a stopped script never crashes it (D14).

**Why this won.** Exact lines in every message for almost nothing, paid for many times over by static types, which
spare Seal's VM the type checks a dynamic VM makes on every operation.

**Tankun's words.** "yea, but how do you check? The optimized way or the other way?" (quoted in D17), "What does Luau
do?", "What the fuck did I just hear", "Would our static help with speed?", then, asked "Should Seal check floats after
every operation, so every failed check names its exact line?", the owner chose: "yea".

## D19. Seal compares what it shares with Unio against Ralph, as a black box

2026-11-23.

**Chosen.**
- **What Seal shares with Unio is checked against Ralph,** Unio's proven oracle: values, `Whole` and `Float` maths,
  overflow, float printing and rounding, comparisons and lists (D15, D16).
- **A small translator turns a Seal script into the same Unio program,** adding `$`, `let` or `var`, `;` and `:`, and
  wrapping it in `proc.main`, with a test host whose doors `show_msg` and `ask` become Unio's built-ins.
- **The fuzzer feeds both:** random scripts using the shared parts run on Seal's VM and, translated, on Ralph. A
  difference is a bug in one of them, and the decisions say which.
- **Unio's tests of shared meaning get Seal versions,** with the same expected output.
- **Ralph stays a black box:** Seal's building session runs Ralph's program but never reads `oracle/` in Unio's
  repository, so their bugs can't agree (as Unio's Building rule 12).

What's Seal's alone, such as type inference, doors and limits, is covered by Seal's own tests and the fuzzer.

**Weighed.**
- Seal tested on its own. Its interpreter has no proofs, and the shared meaning, above all float printing, is where
  subtle bugs hide.
- Reusing Ralph's code in Seal. OCaml inside a Rust sandbox, and a copied bug would agree with itself.

**Why this won.** It lends Seal some of Ralph's proven certainty for the price of a translator, the same idea as
Csmith, which found hundreds of bugs in GCC and LLVM by comparing compilers.

**Tankun's words.** "Should Seal compare behaviour with Ralph?", then, asked "Should Seal compare its shared behaviour
with Ralph's, as a black box, through a translator and the fuzzer?", the owner chose: "yea".

## D20. Every block closes with a plain `end`

2026-11-23.

**Chosen.** Every block in Seal, `if`, `while`, a procedure and the rest, closes with a plain `end`, at the depth of the
line that opened it. An `end` at the wrong depth is refused, and a missing one is reported naming the block it should
close, as in "the `while` on line 3 has no `end`".

```
proc on_hit[points]
    if points > 10
        play_sound("crit.wav")
    end
    score = score + points
end
```

**Weighed.**
- Unio's `end` with what it closes, `end while` and `end proc on_hit` (Unio D8). It reads well on paper, without an
  editor; in Seal, required indentation already says which block a line belongs to, and the language server shows
  which block an `end` closes (D7).
- `end proc` with no name, as the design claude first proposed. It breaks Unio's rule that a block closes with what it
  closes, which for a procedure includes its name, as Tankun pointed out.
- No closer at all, as Python has it. A visible bottom keeps a block's end clear, and survives text pasted with its
  indentation lost.

**Why this won.** Seal's indentation and editors already carry what `end while` would repeat, so one short word is
enough, as in Lua and Luau, which most game scripters know. It changes Tankun's sketch's `end if` and `end while`.

**Tankun's words.** "`ebd proc`? The fuck", "Wait, wait. Doesn't Unio use `end while` too? Because it doesn't have a
name, but `proc` does", "What if we went just `end`?", then, asked "Should every block in Seal close with a plain
`end`?", the owner chose: "yea".

(Changed by D76: a block closes with `end` and what it closes.)

## D21. A procedure's first line is `proc name[params]`, with optional types and `returns`

2026-11-23.

**Chosen.** A procedure starts with `proc`, its name, and its parameters in `[ ]`, as in Unio (Unio D165, D166). Each
parameter's type is optional (D5), `returns` with the result type is optional (D6), the line has no `:` (D9), and the
procedure closes with `end` (D20).

```
proc on_hit[points]
    score = score + points
end

proc average[a: Float, b: Float] returns Float
    return (a + b) / 2.0
end
```

**Weighed.**
- A shape of Seal's own, such as `fn` or `def`. Unio's `proc` and `[ ]` already fit, and keep a Unio programmer at
  home.

**Why this won.** It's Unio's procedure line with only what Seal's earlier decisions removed or made optional.

(Changed by D45: `-> Type` in place of `returns`.)

**Tankun's words.** Asked "Should a Seal procedure's first line be `proc name[params]`, with optional types and an
optional `returns`?", the owner chose: "yea".

## D22. Seven groups of Unio's features come into Seal as they are, in Seal's syntax

2026-11-23.

**Chosen.** These come into Seal as Unio has them, changed only by what Seal's own decisions change (no `$`, `;` or
`:`, and a plain `end`):
1. **Comparisons and logic:** `==`, `!=`, `<`, `>`, `at_least`, `at_most`, `and`, `or`, `not` (Unio D17, D34).
2. **Loops:** `while`, `break`, `for each … in` with `at pos` and `at offset`, `range[from:, to: or before:,
   step_by:]`, and no changing what a `for each` goes through (Unio D19, D32, D170 to D174).
3. **Lists:** `[ ]` literals, `pos:` and `offset:`, `.add`, `.remove`, `.len`, `len.max` with its failure `full`, and
   `[all: value]` (Unio D75 to D80, D167 to D169).
4. **Failures:** `?`, `??` with a value, `ignore` or `crash`, and `otherwise` with `case`, `instead` and a case that
   just ends after a call that gives back nothing (Unio D23, D40, D186).
5. **Conversions:** `be.Whole`, `be.Float`, `be.Text`, with `be.Whole.floor` and the rest (Unio D22, D153, D178).
6. **Calls:** labels, as in `heal(50, by: 10)`, and slides `|>` for chains of three or more (Unio D24, D128).
7. **Maths:** `+`, `-`, `*`, `/`, `div.floor`, `div.trunc`, `rem` and `sqrt` (Unio D27, D70, D71, D185).

```
for each name at pos i in names
    show_msg(fmt("{i}. {name}"))
end
```

A later Unio decision changing one of these is brought to Tankun for Seal too; it doesn't change Seal by itself (D1).

**Weighed.**
- A question for each feature. Slower, for features that already fit Seal unchanged.

**Why this won.** They're designed, tested and run in Ralph, and nothing in Seal's purpose asks for them to differ.

**Tankun's words.** Asked "Should Seal adopt these seven groups from Unio, with Seal's syntax changes applied?", the
owner chose: "Yea. How the fuck does Luau shorten Workspace, should we have that?"

(Changed by D180: a statement holding a slide ends with `;`.)

## D23. No host-given values: a script gets what it needs from the host through doors

2026-11-23.

**Chosen.** A host gives a script doors only (D11), not ready-made named values. A script that needs a host's object or
value gets it through a door, once, at its top level:

```
ws = get_service("Workspace")
level = level_name()
```

The name it makes is read-only unless made with `mut` (D2), and an object arrives as an ID (D15).

**Weighed.**
- Named, read-only values from the host, as Roblox gives every script `workspace`, `game` and `script`, which the
  design claude first proposed. They save one line per script, for one more concept with rules of its own: read-only,
  clashes with the script's names, and how the language server shows them.

**Why this won.** A door already does it in one line, as Roblox's own `game:GetService("Workspace")` does. If many
hosts come to want ready-made names, they can be added later without breaking anything.

**Tankun's words.** "That's the same as doing `local ws = game:GetService("Workspace")`, right?", then, asked "Should
Seal leave out host-given values, with doors covering them?", the owner chose: "yea. What about Seal naming
conventions? `GetService` or `get_service`".

## D24. Names are lowercase words joined by `_`, the host's doors included

2026-11-23.

**Chosen.** Seal names follow Unio's D99: lowercase English letters, digits and `_` between words, starting with a
letter, as in `get_service`, `player2` and `hp_max`. Types are capitalised, as `Whole` and `List`, so a capital always
means a type. This holds for the host's doors and their narrowings too (D11, D13): a door named `GetService` is refused
when the host opens it, in the host's own code, so a script reads the same in every host.

**Weighed.**
- Each host naming its doors in its own style. Roblox's API mixes `GetService`, `FindFirstChild`, `workspace` and
  `game.Players`, and Luau can't stop it, since the names are Roblox's.
- `GetService`, capitalised as Roblox has it. A capital would then mean a type in one place and a door in another.

**Why this won.** One style everywhere, the one Unio already has, and since Seal's hosts name their own doors (D11),
checking them is the only way to keep scripts uniform.

**Tankun's words.** "yea. What about Seal naming conventions? `GetService` or `get_service`" (quoted in D23), then,
asked "Should Seal names, the host's door names included, follow Unio's D99: lowercase words joined by `_`, with types
capitalised?", the owner chose: "yea".

## D25. Seal scripts use the `.seal` extension

2026-11-23.

**Chosen.** A Seal script is a file ending in `.seal`, as in `goblin.seal`, matching Unio's `.unio`. Tools and the
language server recognise Seal files by it.

**Weighed.**
- `.sl` or `.se`. Shorter, but `.sl` is already used by other tools, and neither says "Seal".

**Why this won.** It's the language's own name, short, and not used by any well-known format. Tankun's first sketch
was already `guessing_game.seal`.

**Tankun's words.** Asked "Should Seal scripts use the `.seal` extension?", the owner chose: "yea".

(Changed by D183: scripts end in `.wax`.)

## D26. Every message goes to the host as Unio-style text and as its separate parts

2026-11-23.

**Chosen.** A message, from a script refused at load time or stopped while running, goes to the host two ways:
- **as ready-made text,** in Unio's layout (Unio D54), which a host can show as it is;
- **as its parts:** its kind (`refused` or `check failed`), file, line, column, and its `what`, `when`, `fix` and
  `why`, so a host can show them its own way, such as underlining the word in its editor.

The wording follows Unio's rules: plain sentences, no error codes, no "did you mean" guesses (Unio D54).

```
refused: goblin.seal:4:5, line 4 column 5
 4 |     tires = tries + 1
   |     ^^^^^
 what:    `tires` is never used
```

**Weighed.**
- Text only, as Unio prints it. A host showing messages in its own editor would have to take the text apart again.
- Parts only. Every host would have to lay messages out itself, and they'd differ.

**Why this won.** A Seal message's reader is the host, which may print it, log it or show it in an editor; both forms
cost little and suit each.

**Tankun's words.** Asked "Should Seal give every message to the host both as Unio-style text and as its separate
parts?", the owner chose: "yea".

## D27. Records: declared with `record Name`, built with `Name[field: value]`, read with `.field`

2026-11-23.

**Chosen.**
- **`record Name` declares a record,** its fields one per line, each with its type written, closed by `end` (D20). The
  fields are its contract, as a procedure's line is.
- **It's built with `[ ]`, naming every field:** `Enemy[name: "Goblin", hp: 30, x: 0.0, y: 0.0]`, the shape labels
  and settings already have (Unio D24, D165, D167, D170). A field left out is refused, so adding a field later makes
  every place that builds one say its value.
- **A field is read with `.field`,** and changed only through a `mut` name. A record is a value, so `b = a` gives `b`
  its own copy (D15).
- **At the doors a record is a Rust struct,** so a host can pass whole records in and out (D15, D16).

```
record Enemy
    name: Text
    hp: Whole
    x: Float
    y: Float
end

mut goblin = Enemy[name: "Goblin", hp: 30, x: 0.0, y: 0.0]
goblin.hp = goblin.hp - 5
```

Defaults for fields, methods on records, records inside records, and `fmt` braces holding `name.field`, which D12
doesn't allow yet, aren't decided.

**Weighed.**
- `struct`, as C, Rust, Swift and Go have it: short for "structure", jargon to a beginner. `class` and `object`: they
  promise methods, inheritance and shared references, which Seal doesn't have. `type`: too general.
- Building by position, as `Enemy["Goblin", 30, 0.0, 0.0]`: which number is which can't be seen, and reordering the
  fields silently breaks every place a record is built.
- `Enemy[name = "Goblin"]`, as Python and Kotlin have it: in Seal `=` makes or changes a name (D2).
- `Enemy{name: "Goblin"}`, as Rust and JavaScript have it: in Seal braces fill in text (D12).

**Why this won.** "Record" is the standard technical name for exactly this, a fixed set of named, typed fields, from
the office record card of facts about one thing, and it says what D15 makes it: values written down together and
copied as a whole. Unio has no records yet, only the word in passing in D165, so Seal's choice is likely to become
Unio's.

**Tankun's words.** "Why `record`?", "Unio doesn't have records yet", "Is it accurate?", "What does record mean in
Englusg", "Why `field: value`?", then, asked "Should Seal have records, declared with `record Name`, built with
`Name[field: value]`, and read with `.field`?", the owner chose: "yea".

## D28. `fmt` braces may hold a name followed by its fields and facts

2026-11-23.

**Chosen.** Inside `fmt`'s braces, a name may be followed by its fields (D27) and facts, such as `.len` (Unio D79):
`{goblin.name}`, `{names.len}`. A calculation or a call is still refused, and a field or fact the value doesn't have is
refused at load time.

```
show_msg(fmt("{goblin.name} has {goblin.hp} HP"))
show_msg(fmt("{names.len} names"))
show_msg(fmt("{goblin.hp - 5}"))        // refused: a calculation
```

This changes D12's "braces hold only names".

**Weighed.**
- Names only, as D12 had it, so a field needs a name of its own first. A field or a fact is read directly, running
  nothing and unable to fail, so D12's reason doesn't apply to it.

**Why this won.** Text still never hides work or something that can fail, which is what D12 and Unio's D29 guard
against, while records show cleanly.

**Tankun's words.** Asked "Should `fmt` braces allow a name followed by its fields and facts, like `{goblin.name}` and
`{names.len}`?", the owner chose: "yea. Should Seal be able to join text with `&`?"

## D29. `&` turns a `Whole` or a `Bool` into text by itself; a `Float`, a list or a record is still refused

2026-11-23.

**Chosen.** When `&` joins text with a `Whole` or a `Bool`, it turns that value into text by itself: `42` becomes
`"42"`, and a `Bool` becomes `"true"` or `"false"` (Unio D153). A `Float` joined with `&` is still refused, with
`be.Text(…)` as the fix, and so are lists and records, which have no text form yet.

```
show_msg("Score: " & score)          // "Score: 42"
show_msg("Alive: " & alive)          // "Alive: true"
show_msg("Speed: " & speed)          // refused, fix: be.Text(speed)
```

This changes, for Seal, the rule D16 brought in from Unio's D28, which refuses every number joined with `&`.

**Weighed.**
- Unio's rule, refusing every number with `be.Text(…)` as the fix, so the step into text is always visible. For a
  `Whole` or a `Bool` there's only one text it can become, so there's nothing to see.
- Turning a `Float` into text by itself too. Its text follows Unio's D155, with the `~` and every digit, as in
  `~0.30000000000000004`, which a player shouldn't see by accident.

**Why this won.** Seal is meant to be easier to write, and only the conversions that can't surprise anyone happen by
themselves.

**Tankun's words.** "I think `&` should auto-convert where good", then, asked "Should `&` in Seal turn a `Whole` or a
`Bool` into text by itself, while a `Float`, a list or a record is still refused?", the owner chose: "yea".

(Replaced by D77: `&` goes, and text is joined only with braces.)

## D30. A name's type is written `name: Type = value`, required only when the value can't say it

2026-11-23.

**Chosen.** A name's type may be written after it, as `name: Type = value`, the shape a parameter's type has (D21). It's
optional everywhere, and required only when the value can't say the type, as with an empty list; that is refused with a
message saying the type has to be written. It reads the same after `mut` or `unused`.

```
mut bag = []                            // refused: a list of what?
mut bag: List<Text> = []
mut bag: List<Text>[len.max: 10] = []
lives: Whole = 3                        // allowed, though 3 already says it
```

**Weighed.**
- Types never written on names, only on parameters. An empty list, or a list with a limit, couldn't be made.
- Writing the type before the name, as `List<Text> bag = []`, as C and Java do. Unlike every other type Seal writes,
  which comes after a name and `:`.

**Why this won.** It's the shape Unio writes and Seal's parameters already use, written only where it's needed.

**Tankun's words.** Asked "Should a name's type be written `name: Type = value`, optional, and required only when the
value can't say it?", the owner chose: "yea".

## D31. A type with more than one blank to fill in labels each one

2026-11-23.

**Chosen.** Inside `< >`, a type with more than one blank to fill in labels each one, as `Map<key: Text, value:
Whole>`. A type with one blank, as `List<Text>`, leaves it unlabelled, since nothing can be mixed up (Unio D24's
convention for a lone first argument).

**Weighed.**
- By position, as `Map<Text, Whole>` in Rust, Swift and Java: the reader has to know which blank comes first, the same
  problem D27 refused for building a record by position.

**Why this won.** Wherever two things could be mixed up, each says what it is, as labels do in calls (Unio D24) and
field names do in records (D27). It adds labels to `< >`, which Unio's D165 has only as "a type, filled in".

**Tankun's words.** "Where's the labels?", "No, I meant the label on the type", then, asked "Should a type with more
than one blank to fill in label each one, as in `Map<key: Text, value: Whole>`, while `List<Text>` stays unlabelled?",
the owner chose: "yea".

## D32. `Dict<key: …, value: …>` pairs keys with values, reached with `key:`, with a missing key as a failure

2026-11-23.

**Chosen.**
- **`Dict<key: Key, value: Value>` holds values looked up by key,** each key once (D31's labels). `Dict` is taught as
  short for dictionary, as Unio teaches `proc` and `fmt` (Unio D2).
- **It's written with its keys as values:** `["sword": 1, "potion": 3]`, and `[:]` is an empty one.
- **It's reached with `key:`,** as a list is with `pos:` and `offset:` (Unio D75): `stock[key: "potion"]`. Setting
  `stock[key: "potion"] = 4` replaces the value, or adds the key, through a `mut` name.
- **A missing key is a failure, `missing`,** handled with `??` or `otherwise` (Unio D23), never a quiet "nothing".
- **It keeps the order keys were added in,** so going through one is the same on every machine.
- **It's a value,** copied as a whole (D15), and a Rust `HashMap` at the doors.

```
mut stock: Dict<key: Text, value: Whole> = ["sword": 1, "potion": 3]
stock[key: "potion"] = 4
potions = stock[key: "potion"] ?? 0
```

Going through a `Dict` with `for each`, its methods, such as removing a key or asking whether one is there, and which
types can be keys, aren't decided yet.

**Weighed.**
- `Map`, as Java, Go, C++, Kotlin and JavaScript have it, from maths' mapping. In games, a map is the level or world
  map, one of the likeliest record names a script would want.
- `Dictionary`, as Swift and C# have it. The same word in full, longer where it's typed, as `Bool` is short for
  Boolean.
- `HashMap`, as Rust has it: names how it's stored inside. `Table`, as Lua has it: Lua's tables are its lists and
  objects too.
- Arbitrary order, as a plain hash map gives. A game going through one would differ from machine to machine.
- Luau's `nil` for a missing key. The failure comes later, far from the lookup.

**Why this won.** It works as a paper dictionary does: look up by the word, not by position, each word once, and a word
that isn't there isn't there. The name comes from Smalltalk's `Dictionary`, shortened as Python's `dict`.

**Tankun's words.** "Why `Map`?", "Why `Dict`?", "No, I meant why `Dict`", then, asked "Should Seal's key-to-value
type be `Dict<key: …, value: …>`, taught as short for dictionary, with the rest as proposed?", the owner chose: "yea".

## D33. `for each` goes through a `Dict`'s values, with `at key name` giving each key

2026-11-23.

**Chosen.** `for each` goes through a `Dict`'s values in the order their keys were added (D32), and `at key name` gives
each value's key, as `at pos` and `at offset` give a list item's position (Unio D174). Like a list, the `Dict` can't
change inside the loop (Unio D173).

```
for each count at key item in stock
    show_msg(fmt("{item}: {count}"))
end

for each count in stock
    total = total + count
end
```

**Weighed.**
- `for item, count in stock`, as Python has it. Shorter, but which name is the key and which the value is by position,
  the problem D27 and D31 removed.

**Why this won.** One shape for going through anything, and it reads aloud as a sentence: "for each count, at key item,
in stock".

**Tankun's words.** "`for each count at key item in stock`
Holy shit, that's an entire sentence", then, asked "Should `for each` go through a `Dict`'s
values, with `at key name` giving each key, in the order they were added?", the owner chose: "yea".

## D34. A `Dict` has `.remove(key:)`, `.has(key:)` and `.len`, with `Whole`, `Text` or `Bool` keys

2026-11-23.

**Chosen.**
- **`.remove(key: k)`** takes a key out, through a `mut` name, and fails with `missing` if it isn't there, as reading
  one does (D32).
- **`.has(key: k)`** gives a `Bool`: whether the key is there.
- **`.len`** is the number of keys, a fact read without running anything, as for lists (Unio D79).
- **Keys can be `Whole`, `Text` or `Bool`,** types whose equality is exact and unsurprising. A `Float` key is refused,
  since two neighbouring floats that print alike are different keys (Unio D184).

```
stock.remove(key: "sword")
if stock.has(key: "potion")
    show_msg(fmt("{stock.len} kinds"))
end
```

Lists and records as keys, and other methods, aren't decided yet.

**Weighed.**
- `Float` keys, as Python allows. `~0.1 + ~0.2` and `~0.3` would be two keys, the classic trap.
- Removing a missing key quietly. Unlike Seal's reading of one, and a typo in the key would go unnoticed.

**Why this won.** The methods take `key:` as lookups do, so a `Dict` reads alike everywhere, and keys stay to the types
where "the same key" can't surprise anyone.

**Tankun's words.** "Don't you have a tool for that?", then, asked "Should a `Dict` have `.remove(key:)`, `.has(key:)`
and `.len`, with keys of `Whole`, `Text` or `Bool` only?", the owner chose: "yea".

## D35. One construct for options, plain ones and ones carrying values, with its cases as narrowings

2026-11-23.

**Chosen.**
- **One construct declares a type whose value is exactly one of several cases,** listed one per line and closed with
  `end` (D20). Its keyword isn't decided yet; `enum` stands in for it below. (Decided by D36: `one_of`.)
- **A case may carry values,** named in `[ ]`, as `hurt[amount: Whole]`, built as a record is (D27). A case with none
  is a plain option.
- **A case is written as a narrowing of its type:** `Event.hurt[amount: 5]`, "a hurt kind of Event", and `State.idle`
  (Unio D41). A case the type doesn't have is refused at load time.
- **It's a value** (D15), and a Rust enum at the doors.

```
enum Event
    idle
    hurt[amount: Whole]
    healed[amount: Whole, by: Text]
end

mut last = Event.hurt[amount: 5]
```

Reading which case a value is, and its values, needs a construct of its own, such as a `match`, not decided yet.

**Weighed.**
- A plain list of options now, and a second construct for cases carrying values later. Two constructs for one idea;
  Cyborg covers both with one, its tagged union (Cyborg D33).
- `Event::hurt`, as Rust has it: `::` names a package in Unio (Unio D64). `.hurt`, as Swift has it: which type it
  belongs to is invisible. A bare `hurt`: could be any name.
- Text for options, as `state = "chasing"`: a typo like `"chasnig"` never matches, silently.

**Why this won.** One construct for one idea, with nothing new to learn: its cases are narrowings and its values are
built as records are, and a typo in a case is caught at load time.

**Tankun's words.** "That's an `enum`, right?", "The fuck?", "`one_of`?", "Cyborg uses tagged unions for more complex ones", "Its cases as
narrowings?", "What does Enumeration mean in maths", "Does Seal have `match`?", then, asked "Should Seal have one
construct for options, plain ones and ones carrying values in `[ ]`, with its cases as narrowings, as Cyborg's tagged
union does?", the owner chose: "yea".

## D36. Options are declared with `one_of`

2026-11-23.

**Chosen.** D35's construct is declared with `one_of`: "an Event is one of these".

```
one_of Event
    idle
    hurt[amount: Whole]
    healed[amount: Whole, by: Text]
end
```

**Weighed.**
- `enum`, short for enumeration, as C, Rust, Swift and Roblox's `Enum` have it. In maths, an enumeration counts a set
  out member by member, which is exact for plain options but not for cases carrying values, such as
  `Event.hurt[amount: 5]`, which can't be counted out. Rust and Swift stretched the word.
- `union.tagged`, as Cyborg has it (Cyborg D33). Precise, but jargon twice over for Seal.
- `choice`. Plain, but no more accurate than `one_of`, and it says less.

**Why this won.** It's exact for the whole construct, plain and in the style of `at_least`, and Protocol Buffers'
`oneof` means the same thing. The cost is one new word for scripters who know `Enum`.

**Tankun's words.** "`one_of`?" (quoted in D35), then, asked "Should the keyword be `one_of`?", the owner chose:
"yea".

## D37. `match` reads which case a value is, covering every case

2026-11-23.

**Chosen.**
- **`match value` opens a block with a `case` for each of the value's cases** (D35, D36), closed by one `end` (D20).
  No `:` on either line (D9).
- **Every case must be covered,** as `otherwise` requires for failures (Unio D40), so a case added later makes every
  `match` that misses it refused at load time. There's no catch-all.
- **A case's values come out by name,** as `case hurt[amount]`, as read-only names for that case's body.
- **A case runs until the next `case`,** like `elif` and `else` inside one `if`, and one `end` closes the whole block.
  The same holds for the cases of `otherwise`, which chapter 7 of the standard left open.

```
match last
    case hurt[amount]
        hp = hp - amount
    case healed[amount, by]
        hp = hp + amount
        show_msg(fmt("{by} healed you"))
    case idle
end
```

**Weighed.**
- A catch-all for every other case, as Rust's `_` and Swift's `default`. It would quietly swallow a case added later,
  which is what covering every case is there to catch.
- An `end` for each case. Unlike `if`, whose `elif` and `else` share one `end`.
- A plainer word than `match`, as Unio's D40 chose `otherwise` over `match` for failures. `otherwise` follows a call
  and reads as English there; `match` starts a line about a value, as in Cyborg, Rust and Python.

**Why this won.** It reuses `case` and "cover every case" from `otherwise`, so options and failures are handled alike,
and a new case can't be forgotten anywhere.

**Tankun's words.** Asked "Should Seal have `match`, with a `case` for every case, values taken out by name, and one
`end` closing it, the same for `otherwise`'s cases?", the owner chose: "yea".

## D38. No `nil`: "might not be there" is a built-in `Maybe<T>`

2026-11-23.

**Chosen.**
- **Seal has no `nil`, `null` or `None`.** A name of a type always holds a real value of that type.
- **`Maybe<T>` is built in,** a `one_of` (D35, D36) with two cases: `none`, and `some[value: T]`. It's read with
  `match`, which must cover both (D37), and `??` gives a fallback when it's `none`, as for a failure (Unio D23).
- **At the doors it's Rust's `Option<T>`,** so a door like `nearest_enemy()` can say it found nothing.

```
target = nearest_enemy()
match target
    case some[value]
        attack(value)
    case none
end
id = nearest_enemy() ?? 0
```

**Weighed.**
- `nil`, as Luau has it. It sneaks into every type, and the crash comes later, elsewhere; Tony Hoare, who invented
  null, called it his "billion-dollar mistake".
- No built-in, each script or host writing its own `one_of`, as the design claude first proposed. Every host would
  invent its own for Rust's `Option`, each named differently.
- `Option`, as Rust has it: Seal already calls `one_of`'s cases its options. `Optional`, as Swift has it: longer.
  `Nullable`, as C# has it: built on null.

**Why this won.** Nothing is ever missing silently, "might not be there" is said in the type, and the host's
`Option<T>` crosses the doors one for one. `Maybe` reads as what it means, "maybe a whole number", as in Haskell and
Elm.

**Tankun's words.** "Why not?", "Why `Maybe`?", then, asked "Should Seal have no `nil`, but a built-in `Maybe<T>`, a
`one_of` with `none` and `some[value]`, usable with `match` and `??`?", the owner chose: "yea".

## D39. No contracts for now

2026-11-23.

**Chosen.** Seal has no `requires` or `ensures` for now. A check a procedure needs on its arguments is written as an
ordinary check in its body. Contracts can be added later, when a real script wants one.

**Weighed.**
- Optional contracts, as Cyborg has them in its base (Cyborg D29), as `requires` and `ensures` lines at the top of a
  body. Without a prover, each is a runtime check, a tidier way of writing one by hand; the gain is that the promise
  sits at the top, where a reader, the language server and the host can see it.
- Waiting for Unio, as the design claude first argued, "with Ralph able to prove them". Ralph proves things about the
  language, not about one program's code, and Unio plans no program verifier, so contracts in Unio would be runtime
  checks too.

**Why this won.** The gain is small without a prover, and adding a feature later is easy where taking one away isn't.
Types worked out at load time, `Maybe` in place of `nil` (D38), and `match` covering every case (D37) already catch much
of what simple contracts would.

**Tankun's words.** "Should there be contracts?", "Huh? Are they required?", "Ralph able to prove them? What does that
mean", "Are labels, families, and defaults decided in Seal?", then, asked "Should Seal leave contracts out for now?",
the owner chose: "yea".

## D40. `elif` stays, for Seal's own reasons, and D10's reason is corrected

2026-11-23.

**Chosen.** Seal keeps `elif` (D10), for its own reasons: Tankun's sketch chose it, Python and Bash scripters already
know it, and it's lighter to write. D10 said it follows Unio's D2; it doesn't. Unio's D16 turned `elif` down because
it's a made-up contraction, not short for one word, breaking D2's "learn the concept, then type it short". So this is
a deliberate difference from Unio, as Seal is inspired by Unio, not bound to it (D1).

**Weighed.**
- Unio's `else if`: two plain words, consistent with Unio, for three more characters.

**Why this won.** Seal parts from Unio on purpose wherever writing gets lighter, as with no `$` (D7), no `;` (D8) and a
plain `end` (D20), and `elif` belongs with those. The design claude found D10's wrong reason while reading Cyborg's
and Unio's decisions on contracts.

**Tankun's words.** Asked "Should Seal keep `elif`, with a new decision giving the real reason and noting that Unio
refused it?", the owner chose: "yea".

## D41. Labels are declared with Unio's `labels` line at the top of the body

2026-11-23.

**Chosen.** A procedure declares its labels as Unio does (Unio D25), on a `labels` line, the first line of its body, in
Seal's syntax: no `$` and no `;`.

```
proc heal[target, amount, times]
    labels amount as by, times as times
    hp = hp + amount * times
end

heal(goblin, by: 10, times: 2)
```

**Weighed.**
- Labels in the parameter list, as `proc heal[target, amount as by]`, as the design claude proposed, so the first line
  holds the whole promise. Tankun: "Fuck no".

**Why this won.** The parameter list stays just the names, with types where wanted, and labels keep Unio's form.

(Changed by D42: the list goes in `[ ]`.)

**Tankun's words.** "Fuck no", then, asked "Should Seal declare labels with Unio's `labels` line at the top of the
body?", the owner chose: "yea".

(Changed by D210: the `labels` line is part of the procedure's description, not its body.)

## D42. `labels [ ]` and `defaults [ ]`, with a default written as the call would write it

2026-11-23.

**Chosen.**
- **`labels` puts its list in `[ ]`,** as `labels [amount as by, times as times]`, changing D41's bracket-free line. A
  long list can then be split over lines inside the `[` (D8).
- **`defaults [ ]` comes right after `labels`,** as in Cyborg (Cyborg's standard, 5.4), giving a value for a labelled
  argument a call leaves out.
- **A default is written as the call would write it,** the label, `:` and the value: `defaults [times: 1]`, so
  `heal(goblin, by: 10)` means exactly `heal(goblin, by: 10, times: 1)`. With `amount as by`, it's `defaults [by: 10]`.
- **Only labelled parameters can have one,** since leaving out an unlabelled argument would make the rest ambiguous.
- **A default is a plain value,** worked out at load time, never a calculation or a call, as D12 keeps braces free of
  hidden work.
- **The host's calls can leave defaulted arguments out too.**

```
proc heal[target, amount, times]
    labels [amount as by, times as times]
    defaults [times: 1]
    hp = hp + amount * times
end

heal(goblin, by: 10)
```

**Weighed.**
- `labels` with no brackets, as Unio's D25 and D41 have it. Such a line can't be split, with no `;` or `\` in Seal.
- `defaults [times = 1]`, as Cyborg writes it. In Seal `=` makes or changes a name (D2), which a default doesn't, as
  D27 refused `=` for building records.

**Why this won.** It fits Unio's D165, since the lists describe the parameters, already in `[ ]`, and a default reads
as the very piece of the call it stands for. Tankun asked for the brackets.

**Tankun's words.** "Wait a minute, can we use `[]` there now?", "That still fits the brackets rule, right?", "Is `=`
in `defaults` corect?", then, asked "Should `labels` and `defaults` put their lists in `[ ]`, with `defaults` written as
the call would write it, `[times: 1]`, after `labels`, for labelled parameters only, with plain values?", the owner
chose: "yea".

## D43. Unio's families: `fam.proc` now, `fam.handler` once Seal has handlers

2026-11-23.

**Chosen.**
- **Seal takes Unio's families** (Unio D41), in Seal's syntax: a word and its kinds declared together in a `fam.kind`
  block, holding only that kind, with no `:` and a plain `end` (D9, D20).
- **`fam.proc` now,** so a script can give its own procedures narrowings. Each member is the word itself or reads as
  "a Y kind of X" for its name `X.Y`; anything else is refused.
- **`fam.handler` comes with handlers,** once Seal decides how a procedure lists the failures it can give (Unio D39,
  D42), since a handler covers a known set of failures.

```
fam.proc spawn
    proc spawn[kind]
        ...
    end
    proc spawn.boss[kind]
        ...
    end
end

spawn.boss("dragon")
```

where each `...` stands for that procedure's body.

**Weighed.**
- Narrowings declared anywhere, as `proc spawn.boss` beside `proc spawn` with no block, as the design claude first
  proposed. Unio's D41 weighed and refused exactly that: variants scatter, and families stop being a visible thing.
  "Short scripts" doesn't change it; a script can grow past a screen.
- `fam.proc` alone, without handlers ever. `fam` is one idea in Unio, with two kinds.

**Why this won.** Every variant of a word sits in one place, checked as a kind of it, the same in Seal as in Unio, and
the same for a host's doors and their narrowings, declared together (D13).

**Tankun's words.** "Why no `fam`?", "You do know `fam` houses handlers too, right?", then, asked "Should Seal take
Unio's families, `fam.proc` now and `fam.handler` once Seal has handlers?", the owner chose: "yea".

(Changed by D97: family members are written without `proc`, and `fam.handler` arrives.)

(Changed by D252: `fam` is written `kinds`.)

## D44. `fail name` fails on purpose, and a procedure's failures are worked out from its body

2026-11-23.

**Chosen.**
- **`fail name` fails on purpose,** with a plain failure name, as Cyborg writes it.
- **A procedure's failures are worked out from its body:** every `fail` in it, and every failure it passes up with `?`,
  as its types are (D5, D6), so they never need listing by hand.
- **They may be written, as `fails [not_found, broken]`, on the first line,** after `returns` if that's written, in
  `[ ]` since it describes the procedure (Unio D165). Written, they must match what the body does.
- **A door can fail too:** the host declares its failures, in Rust a `Result` with its error cases, and a script
  handles them like any other.

```
proc load_level[name]
    if not level_exists(name)
        fail not_found
    end
    return read_level(name)?
end

level = load_level("cave") ?? default_level
```

**Weighed.**
- Failures always listed, as Unio's D39 has them after `returns`. Seal already works out what the body says (D5, D6).
- `fails` at the top of the body, beside `labels` and `defaults`. Those say how to call a procedure; a failure is what
  a call can give back, so it goes with `returns`, as in Unio and Cyborg.

**Why this won.** Failing on purpose gets a plain word, and failures are handled the way types are: worked out, and
written only where wanted.

(Changed by D45: written `! [ … ]`.)

**Tankun's words.** "Why is it there?", then, asked "Should Seal fail on purpose with `fail name`, with a procedure's
failures worked out from its body, optionally written as `fails [ … ]` on the first line?", the owner chose: "yea.
Should Seal have `->` instead of `returns`?"

(Changed by D84: a procedure that can fail writes `! [ … ]` in its header.)

## D45. `-> Type` for the result and `! [ … ]` for failures, in place of `returns` and `fails`

2026-11-23.

**Chosen.** A procedure's first line writes its result as `-> Type` and its failures as `! [ … ]`, result first, both
optional and worked out from the body when left off (D6, D44). `returns` and `fails` aren't keywords in Seal.

```
proc load_level[name] -> Level ! [not_found, broken]
proc average[a: Float, b: Float] -> Float
proc save[game] ! [disk_full]
```

This changes D6, D21 and D44.

**Weighed.**
- `returns Level fails [not_found, broken]`, as Unio writes them, which the design claude recommended keeping: words
  read aloud and explain themselves, and Seal so far chooses words where they read naturally. `!` means "not" in most
  languages, so a first guess at `-> Level ! [not_found]` could be "returns not a Level".

**Why this won.** Tankun's choice, compact where both parts are written, with `->` from Rust and Swift and `!` for
failures from Zig. Since both are usually worked out, they're written only where wanted.

**Tankun's words.** "What about `proc load_level[name] -> Level ! [not_found, broken]`", "No", then,
asked "Should Seal write a procedure's result as `-> Type` and its failures as `! [ … ]`, both optional, in place of
`returns` and `fails`?", the owner chose: "yea".

## D46. Scripts are compiled at load time to bytecode, run by a register VM, with no JIT

2026-11-23.

**Chosen.**
- **At load time,** a script goes from text, to a syntax tree, to a checked tree with its types worked out, to
  bytecode: instructions for a virtual machine (D17).
- **While running,** a register VM, the kind Lua and Luau use, runs the bytecode, counting steps (D14). Since every type
  is known before running, its instructions need no type checks, as `add_whole` just adds.
- **No JIT,** turning code into machine code while running: iPhones and game consoles forbid it, and it makes the
  sandbox harder to trust.
- **The instruction set, its names and the optimizations are the building session's** to propose, under D17.

```
load:  text → syntax tree → checked, types worked out → bytecode
run:   a register VM runs the bytecode, counting steps
```

**Weighed.**
- Walking the syntax tree directly. Simpler, but often several times slower, and would need replacing.
- A JIT. Far more work, harder to trust, and forbidden where embedded scripts often run.
- A stack VM, as the JVM and CPython have. A register VM does the same work in fewer instructions, as Lua found.

**Why this won.** It's the proven shape for a fast embedded interpreter, and Seal's static types make its VM faster
than a dynamic one can be: there's no type check left to make while running.

**Tankun's words.** "We should decide arch first?  Memory and impl lang is done", then, asked "Should Seal compile
scripts at load time to bytecode run by a register VM, with no JIT?", the owner chose: "yea. Btw, the impl-tor could
decide bytecode names".

(Changed by D141: a script can also be compiled ahead of time to a bytecode file, verified when loaded.)

## D47. One workspace of five parts, with the library alone what hosts depend on

2026-11-23.

**Chosen.** Seal is one Rust workspace, a set of packages built together, of five parts:
1. **`seal`, the library a host embeds:** reading, checking, compiling, the VM, and the host's side.
2. **The `seal` command:** checks a script, and runs it with a test host whose stand-in doors print to and read from the
   terminal.
3. **The language server** (D7).
4. **The fuzzer** (IMPLEMENTATION.md, Building rule 6).
5. **The Unio translator,** for checking against Ralph (D19).

Hosts depend on the library alone, so nothing else ships inside their programs. The other four are built on the
library, never copying its insides, so they all agree on what Seal means. How the library is split inside is the
building session's to propose.

**Weighed.**
- One package holding everything. A host would carry the language server and the fuzzer inside its game.
- Each tool with its own copy of the reading and checking it needs. They'd come to disagree.

**Why this won.** Each kind of user gets only what it needs, and one library is the single meaning of Seal.

**Tankun's words.** Asked "Should Seal be one workspace with these five parts, the library alone being what hosts
depend on?", the owner chose: "yea".

(Changed by D136: a sixth part, `seal-c`, a C API for hosts not written in Rust.)

## D48. The host's side: doors as typed Rust closures, chosen per script, and errors, never crashes

2026-11-23.

**Chosen.** The shape of embedding Seal from Rust; the exact names are the building session's:
- **A door is an ordinary Rust closure,** and Seal reads its types from the closure's signature, an `i64` being a
  `Whole` (D16), so the host never describes types twice.
- **The host chooses each script's doors and limits** when it loads it (D11, D14).
- **Loading checks everything and runs the top level** (D4, D17), and the host gets a handle to the loaded script. A
  refused script comes back as an error holding its messages (D26).
- **Calling in is checked by name and types.** A call to a procedure that doesn't exist, or with the wrong types, is
  refused; a script stopped by a failed check or a limit comes back as an error too, and the host carries on (D14).
- **Records and `one_of` cross the doors by deriving,** as `#[derive(Seal)]` on a Rust struct or enum (D27, D35).

```rust
let mut doors = Doors::new();
doors.add("show_msg", |text: String| println!("{text}"));
doors.add("damage", |id: i64, amount: i64| world.damage(id, amount));

let mut goblin_script = Script::load("goblin.seal", &source, &doors,
                                     Limits { steps: 1_000_000, memory: 16 * 1024 * 1024 })?;
goblin_script.call("on_hit", (10,))?;
```

A script's own data lives inside it, as `mut hp = 30`; the host's own data is reached by ID through doors (D15).

**Weighed.**
- Doors described by hand, their names and types listed apart from the closure. The types would be written twice, and
  could disagree.
- One set of doors for every script a host loads. A UI script would get an enemy's `damage`.

**Why this won.** A host writes plain Rust, Seal checks every crossing, and nothing a script does can crash the host.

**Tankun's words.** "Wait, isn't goblin made by Seal insdie?", then, asked "Should the host's side work this way: doors
as typed Rust closures, doors and limits chosen per script, and loading and calling returning errors, never
crashing?", the owner chose: "yea".

(Changed by D136: a host can also embed Seal through its C API, with the same guarantees.)

## D49. Scripts are fully separate and movable between threads, and pause through doors

2026-11-23.

**Chosen.**
- **Each loaded script is fully separate:** its own names, memory, limits and doors. Two scripts never share a value
  (D15), so a bug or an attack in one can't reach another, and loading a script twice gives two separate copies.
- **Scripts talk only through the host,** calling doors the host connects as it likes.
- **A script runs on one thread at a time, and can move between threads,** so a host can run many scripts at once,
  with nothing shared and no locks.
- **A door can pause a script.** Seal keeps exactly where the script was, the host's call comes back as paused, and
  the host resumes it whenever it likes, such as after two seconds of game time. Time stays the host's (D11), so `wait`
  is a door, not a built-in.
- **No parallelism inside one script for now,** unlike Unio's workers (Unio D68).

```
proc patrol[guard]
    while true
        walk_to(guard, x: 10)
        wait(seconds: 2)
        walk_to(guard, x: 0)
        wait(seconds: 2)
    end
end
```

How a door asks to pause, and how the host resumes, are the building session's to propose under D48's shape.

**Weighed.**
- No pausing. Every timed behaviour would be chopped into "what do I do this frame?" pieces, the classic mess pausing
  exists to avoid.
- A built-in `wait`. Time belongs to the host, which may run game time, real time, or none.
- Threads inside a script, as Unio's workers. Game scripts almost never need them, and a host already runs scripts in
  parallel.

**Why this won.** Game scripts get the waiting they need, as Lua's coroutines and Roblox's `task.wait` give them,
without Seal owning time, and parallelism comes for free from scripts sharing nothing.

**Tankun's words.** "Should Seal be able to be concurrent?", then, asked "Should Seal scripts be fully separate and
movable between threads, able to pause through a door and be resumed by the host, with no parallelism inside one script
for now?", the owner chose: "yea".

## D50. The same results on every machine, bit for bit, and future maths functions correctly rounded

2026-11-23.

**Chosen.**
- **A script, given the same calls and the same answers from its doors, gives the same results on every machine, bit
  for bit,** floats included. Seal's part is what happens inside the seal; recording and replaying what comes in, and
  keeping its own code deterministic, is the host's (D11).
- **What already keeps it:** step counting (D14), a `Dict`'s insertion order (D32), randomness through the host (D11),
  and `+`, `-`, `*`, `/` and `sqrt`, which IEEE 754 makes correctly rounded and so the same on every machine, with
  nothing fused or reordered (D17). The memory cap counts Seal's own sizes, not the operating system's.
- **A maths function Seal adds later, such as `sin`, must be correctly rounded:** the closest `Float` to the true answer.
  It's ported to Rust with no `unsafe`, following CORE-MATH's algorithms, and checked against Ralph, which computes the
  correctly rounded answer the slow, provable way, with extra digits and one final rounding, as Cyborg's oracle does
  (Cyborg D256), through D19's comparison.

**Weighed.**
- No promise, as Unio's D163 makes none. For Unio the cost was proofs and holding LLVM back; an interpreter does each
  float operation one at a time, so for Seal it's nearly free.
- Stability through one pure-Rust maths library, not correctly rounded. Enough for the same bits on every machine, as
  Cyborg's design session confirmed, but an update to the library can change the last bit, breaking replays recorded
  before it, and an independent implementation such as Ralph can only agree with a correctly rounded one.
- CORE-MATH itself. Correctly rounded and fast, but C: calling it needs `unsafe`, a bug in it would sit inside the
  sandbox's walls, and every host's build would need a C compiler for every target. Allowed only as a last resort,
  listed under IMPLEMENTATION.md's rule 2.
- Proving the functions in Rocq and turning them into Rust. Months of research per function, and Rocq can't produce
  Rust that's fast, or trusted.

**Why this won.** Replays and lockstep multiplayer become possible for a careful host, Seal's own tests give the same
output everywhere, and correct rounding keeps that true across library updates and lets Ralph check every bit. Proof
goes where it's cheap and decisive, in Ralph's definition of the right answer, and speed where it matters, in the Rust
port, with tests joining them.

**Tankun's words.** "Do we really need full stable floats?", "Wait, wait. Doesn't that depend on the host? The replay
accuracy?", "Why not full stable floats?", "Wait, doesn't stable floats mean both?", "Wait, so why does Cyborg even use
CORE-MATH?", "Yeah, but stable floats as you said, don't require that", "No, does stable floats mean that?", "Ah, so
CORE-MATH isn't about stable floats, just about math?", "Can you just fucking ask Cyborg Design Claude like the fucking
rule says?", "Why not CORE-MATH?", "80k LOC only? I thought it was gonna be 3m LOC and with Rocq", "So, do we port
some to Rust? Or port some to Rocq, and also make Rocq be able to transpile to Rust?", then, asked "Should Seal promise
the same results on every machine, bit for bit, with any maths function it adds later correctly rounded, ported to Rust
and checked against Ralph?", the owner chose: "yea".

## D51. Each call into a script is a task; one runs at a time, switching only at pauses

2026-11-23.

**Chosen.**
- **Each call the host makes into a script is a task.** While one task is paused at a door (D49), the host can call
  the script again, and the new call runs as another task.
- **Only one task of a script runs at a time,** and they switch only at pauses. Between two pauses a task is never
  interrupted, so nothing needs locks and no change is torn in half.
- **A script's tasks share its top-level names,** so a task that resumes sees what others changed meanwhile.
- **A door's name and labels, such as `wait(seconds: 2)`, are the host's** (D11); this decision is only about what
  pausing does.

```
mut hp = 30

proc patrol[guard]
    while true
        walk_to(guard, x: 10)
        wait(seconds: 2)
    end
end

proc on_hit[amount]
    hp = hp - amount
end
```

While `patrol` waits, the host can call `on_hit`; when `patrol` resumes, `hp` is lower.

**Weighed.**
- A paused script refusing every call until it's resumed. Simpler, but a patrolling guard couldn't be hit.
- Tasks switching at any moment, as threads do. Every shared name would need locks, and a change could be torn.

**Why this won.** It's how Lua's coroutines and Roblox's scripts behave, which game scripting relies on, and switching
only at pauses keeps every stretch between them as simple as a script with no tasks.

**Tankun's words.** "When the fuck are we gonna design `wait` shit?", "What the fuck is `seconds: 2`, isn't it
non-rich `wait(2 secs)`?", then, asked "Should each call into a script be a task, with only one running at a time,
switching only at pauses, and all sharing the script's top-level names?", the owner chose: "yea".

## D52. Where a script can pause is worked out, and the language server marks it

2026-11-23.

**Chosen.**
- **A host declares which of its doors can pause** (D49).
- **Seal works out which procedures can pause from their bodies:** one that calls a pausing door, or a procedure that
  can pause, can pause too, as failures are worked out (D44).
- **Nothing is written at a call.** The language server marks every line where a pause can happen (D7), so a reader
  sees where other tasks may change shared names (D51).

```
proc on_attack[target]
    old_hp = hp
    play_animation("swing")      // marked by the language server, if the host's door can pause
    hp = old_hp - 1
end
```

**Weighed.**
- Pauses invisible, as in Roblox. Simple, but a bug where another task changes a shared name during a pause is
  invisible too.
- A word at every pausing call, as JavaScript's `await`. Visible, but it spreads: every procedure calling one must be
  marked, and its callers, all the way up, the problem known as "what colour is your function".

**Why this won.** Pauses are visible where scripts are written, in the editor (D7), with nothing that spreads through a
script's code, the same way Seal treats types and failures.

**Tankun's words.** Asked "Should pausing be worked out, with hosts declaring which doors can pause, Seal finding which
procedures can from their bodies, and the language server marking each place a pause can happen?", the owner chose:
"yea".

## D53. The step budget counts each run between pauses; the memory cap covers the whole script

2026-11-23.

**Chosen.**
- **The step budget (D14) counts each run between pauses:** from a call or a resume to the next pause or the end. Each
  resume starts a fresh budget.
- **So a loop that pauses every pass can run forever,** as a patrol, a spawner or a day-night cycle wants, while a loop
  that never pauses is still stopped.
- **The memory cap covers the whole script,** across all its tasks (D51), since memory is held, not spent.

```
proc patrol[guard]
    while true
        walk_to(guard, x: 10)
        wait(seconds: 2)          // each pass starts a fresh step budget
    end
end
```

**Weighed.**
- A budget for a whole call, across its pauses. A patrol would eventually be stopped, though it never hogs the host.
- A memory cap per task. A script's tasks share its names and values (D51), so its memory is one whole.

**Why this won.** The step budget exists to stop a script freezing its host (D14), and a script that pauses hands
control back each time, so only a stretch with no pause can freeze anything.

**Tankun's words.** Asked "Should the step budget count each run between pauses, with a fresh budget at every resume,
while the memory cap covers the whole script?", the owner chose: "yea".

## D54. The host can cancel a paused task; a failed check or limit in any task stops the whole script

2026-11-23.

**Chosen.**
- **The host can cancel a paused task.** It ends right at its pause: nothing after the pause runs, and the script's
  other tasks carry on. A guard that dies mid-patrol has its `patrol` task cancelled.
- **A failed check or a limit in any task stops the whole script,** all its tasks, and the host is told (D14). Tasks
  share the script's top-level names (D51), and a task stopped halfway may have left them half-changed.
- **The host decides what comes next,** such as reloading the script.

```rust
goblin_script.cancel(patrol_task);     // a sketch; the names are the building session's
```

**Weighed.**
- Paused tasks that can never be cancelled. A dead guard's patrol would wait forever, holding its place.
- A failed check stopping only its own task. The other tasks would carry on with names it left half-changed.

**Why this won.** The host, which owns time and the game's world (D11), can end what no longer makes sense, while a
script that went wrong never keeps running on broken state.

**Tankun's words.** Asked "Should the host be able to cancel a paused task, ending it at its pause, while a failed
check or limit in any task stops the whole script?", the owner chose: "yea".

## D55. No units: hosts say units through their doors' labels

2026-11-23.

**Chosen.** Seal has no units. A host says what unit a door takes through its label, as in `wait(seconds: 2)` or
`move(guard, by_meters: 3)`, so every call says its unit and the language server shows it (D7). Units can come later
if scripts keep tripping over them.

**Weighed.**
- Units as Cyborg has them (Cyborg D255), on types, with conversions and families, so `wait(2 secs)` is a `Duration`
  and `wait(2)` is refused. They also catch adding seconds to meters, and an unlabelled value carried around before it
  reaches a door; far too heavy for an easy scripting language.

**Why this won.** Labels already give most of the benefit for no new concept, and a door's labels are the host's to
choose (D11).

**Tankun's words.** "What the fuck is `seconds: 2`, isn't it non-rich `wait(2 secs)`?" (quoted in D51), "Cyborg units?
💀", then, asked "Should Seal leave units out, with hosts saying units through their doors' labels?", the owner chose:
"yea. Shouldn't it be `secs:`?"

(Replaced by D111: units, as Cyborg's, as an optional layer.)

## D56. A name made inside a block ends where the block ends, and a loop's body is fresh each pass

2026-11-23.

**Chosen.** As in Unio (Unio D93, D94):
- **A name made inside a block ends where the block ends.** A loop's body is a fresh block on every pass, so a name made
  in it is made again each pass, and doesn't exist after the loop.
- **Names from outside a block are visible inside it,** so `tries = tries + 1` inside a loop changes the outer
  `mut tries` (D2).
- **While a name exists, it can't be made again;** `name = value` changes it instead, which needs `mut` (D2).

```
mut tries = 0
while tries < 7 and not won
    guess = be.Whole(ask("Your guess: ")) ?? 0     // a fresh guess each pass
    tries = tries + 1                              // changes the outer tries
end
```

**Weighed.**
- A name living on after its block, as in Python. The second pass's `guess = …` would be a change to a name not made
  with `mut`, refused, and Tankun's own guessing game would break.

**Why this won.** It's Unio's rule, and it's what the guessing game assumes: a value made for one pass belongs to that
pass. Found while writing Seal's first tests.

**Tankun's words.** Asked "Should a name made inside a block end where the block ends, with a loop's body a fresh block
each pass, as in Unio's D93?", the owner chose: "yea".

## D57. Performance goals, with Luau's and V8's interpreters as bars, on seven fixed benchmarks

2026-11-23.

**Chosen.** The building session gets goals, not a list of optimizations, and finds the optimizations that reach them
(D17, D46):
1. **Faster than Luau's interpreter,** with its native code generation off, on every benchmark below.
2. **Faster than V8 with `--jitless`,** which runs only Ignition, V8's bytecode register VM, on `fib` and n-body, where
   static types matter most; within twice its time on word count and text building, where V8's strings and hash
   tables are among the most tuned code anywhere.
3. **Full V8, with its JITs, measured for reference only,** with no target.
4. **Loading:** a 10,000-line script checked and compiled in under 100 ms.
5. **Footprint:** thousands of loaded scripts at once, each costing kilobytes beyond its code.
6. **Pausing:** pausing and resuming a task (D49) costs about as much as a call.
7. **Every number measured with every check on,** none dropped to reach it (D17).

The benchmarks are fixed; the building session may add more, never swap or drop any:

| Benchmark | Tests |
|---|---|
| `fib(32)`, recursive | calls |
| n-body, from the Computer Language Benchmarks Game | float maths, records |
| spectral-norm, from the Benchmarks Game | loops, arrays, floats |
| fannkuch-redux, from the Benchmarks Game | array shuffling, `Whole` maths |
| word count | `Dict` and `Text` |
| text building | joining text many times |
| 1,000 patrolling scripts | loading, pausing, footprint |

Luau and V8 run the Benchmarks Game's existing Lua and JavaScript versions where they exist. Binary-trees joins once
Seal has records inside records.

(Changed by D58: comparisons are Normal against Normal, under Cyborg's benchmark rules.)

(Changed by D139: the row loading each tiny script from a text of its own may stay unmet until a later rework.)

(Changed by D140: that rework is done now, so the row meets goal 1 like every other.)

(Changed by D142: goal 1 also has LuaJIT's interpreter, `luajit -joff`, as a bar; LuaJIT with its JIT is a reference.)

(Changed by D171: loading a `.sealc` must beat LuaJIT loading its own compiled bytecode.)

**Weighed.**
- A list of optimizations, as Unio's D124 gave `Unlo\n`. It would be a guess at what matters before anything runs.
- Benchmarks chosen by the building session. A goal whose test is picked by whoever has to meet it drifts towards
  tests it already passes.
- Beating full V8. It compiles hot code to machine code, which Seal doesn't do on purpose (D46).

**Why this won.** Measurable goals against the strongest interpreters in game scripting and the web, on programs
written by others, keep the building honest, and leave how to reach them to the session that can measure.

**Tankun's words.** "What should the optimizations be? Or say the goal of perf", "What about some V8 goals too? Not beat
all, just yk", "What benchmarks? Or let the impl-tor decide what benchmarks?", then, asked "Should the prompt fix these
seven benchmarks, with the Luau and V8 goals, letting the builder add more but never swap or drop any?", the owner
chose: "yea. What about benchmark types. Ask Cyborg".

(Changed by D264: Luau is the newest version, at its best, `-O2`.)

## D58. Seal's benchmarks follow Cyborg's rules, and D57's goals are judged Normal against Normal

2026-11-23.

**Chosen.** Seal takes Cyborg's benchmark rules (Cyborg's standard 10.9, from its D77, D78, D364 and D426):
- **Three kinds, by how a program is written:** Purpose, which isolates one thing and says what it measures; Normal,
  written as a normal person would, with no tuning; and Ceil, as fast as it can go, split as Cyborg's D364 does:
  `Ceil.source` (tuned code, built for the baseline CPU), `Ceil.machine` (adding a build for one exact CPU, as
  `target-cpu=native`), `Ceil.program` (adding a profile of its own run, profile-guided optimization) and
  `Ceil.machine.program` (both). There's no bare Ceil. A script is never compiled for a CPU (D46), so for Seal the CPU
  tuning and the profile apply to the VM that runs it.
- **Every benchmark runs in every kind,** and every number says its kind.
- **Every result reports six things:** run time (mean, standard deviation and minimum, after warm-up, over at least
  10 runs), peak memory, program size, load time (cold, and warm where Seal caches), correctness, checked before
  timing so a wrong answer is never timed, and the setup (machine, operating system, versions, and how busy the
  machine was). A language with a JIT also gets a warmed-up row.
- **D57's goals are judged Normal against Normal:** a plain Seal script against plain Luau and JavaScript versions,
  never against the Benchmarks Game's hand-tuned ones, which are Ceil. Ceil results are reported with no targets.
- **A Purpose benchmark for the cost of Seal's checks,** above all the float check after every operation (D18):
  measured, not guessed.
- **Binary-trees joins** once Seal has records inside records (D57).

**Weighed.**
- D57 as it stood, running the Benchmarks Game's existing Lua and JavaScript versions. Many are hand-tuned, so a plain
  Seal script would be compared with tuned code, making the numbers meaningless, as Cyborg's design session pointed out.

**Why this won.** They're the rules Tankun made for Cyborg, proven there: comparing like with like, labelling every
number, and checking answers before timing them caught real compiler bugs in Cyborg, and its check-cost benchmark is
what changed Cyborg's D440.

**Tankun's words.** "measured all?", "That isn't what `Ceil.machine` means", "It means shit like PGO", "Shit, what does
PGO mean", "Wait ,what the fuck. So, what does `Ceil.machine` do?", then, asked "Should Seal take Cyborg's benchmark
rules as listed, with D57's goals on Normal against Normal?", the owner chose: "yea".

## D59. Seal keeps `==` and `!=`, where Unio now writes `eq` and `not_eq`

2026-11-23.

**Chosen.** Seal keeps `==` and `!=` for comparing (D22), unchanged by Unio's D190, which replaced them with `eq` and
`not_eq`. Seal's `!` before a failure list (D45) and its `!=` don't clash: `!=` is a symbol of its own, as a longer
symbol always is (Unio D60).

```
if guess == secret
if guess != secret
proc load_level[name] -> Level ! [not_found, broken]
```

A deliberate difference from Unio, as D1 allows.

**Weighed.**
- `eq` and `not_eq`, following Unio's D190, as the design claude recommended, so that `!` has one job in Seal too.
  Seal is meant to be quicker to write, `not_eq` is longer than `!=`, and Tankun judged the overlap no real trouble.

**Why this won.** Seal keeps the short, familiar symbols, and Unio's reason, a beginner trap, matters less in a
language written in an editor (D7).

**Tankun's words.** "It's Seal, lol", "It's supposed to be shorter, that overlap isn't even that hard".

(Replaced by D158: `eq` and `not_eq`.)

## D60. A procedure that takes nothing has no brackets, and every call writes `()`

2026-11-23.

**Chosen.** As in Unio (Unio D4): a procedure that takes nothing is written with no brackets after its name, and every
call to it, by the script or by the host, writes `()`.

```
proc on_tick
    timer = timer + 1
end

on_tick()
```

**Weighed.**
- Empty brackets, as `proc on_tick[]`. A list describing nothing; `[ ]` holds or describes values (Unio D165).
- A call without `()`, as `on_tick`. A call would look like reading a name, hiding that something runs.

**Why this won.** It's Unio's rule, and a host's `on_tick` is one of the commonest things a game script has. Seal's
building session stopped on it as "not designed yet".

**Tankun's words.** Asked "Should a procedure that takes nothing be written with no brackets, and always called with
`()`?", the owner chose: "y".

## D61. Unread parameters and `for each` names take `unused`; a `case` takes out only what it reads

2026-11-23.

**Chosen.** D2's rule, that a name made and never read is refused, holds everywhere a name is made:
- **A parameter never read is refused,** unless marked `unused`, as `proc on_hit[unused amount]`, for a host's callback
  whose shape is fixed (D3).
- **A `for each` name never read is refused,** unless marked `unused`, as `for each unused round in range[from: 1, to:
  3]`.
- **A `case` takes out only the values it reads,** as `case healed[by]`; taking out a value and never reading it is
  refused. A case needs no `unused`.

```
proc on_hit[unused amount]
    show_msg("ouch")
end

match event
    case healed[by]
        show_msg(fmt("{by} healed you"))
    ...
end
```

where `...` stands for the other cases.

**Weighed.**
- Letting parameters and `for each` names go unread. A typo, as `amont` for `amount`, would hide there as D2 refuses it
  elsewhere.
- `unused` inside a case, as `case healed[unused amount, by]`. Leaving the value out says the same, shorter.

**Why this won.** One rule wherever a name is made, so a typo never hides, and `unused` says "on purpose" wherever it's
needed. Chapter 6's `match` example broke it, by taking out `amount` and never reading it; it's fixed with this entry.
Seal's building session stopped on it as "not designed yet".

**Tankun's words.** "`?` means "What?", `??` means "yes", `???` means "no". Only works if the msg only has that",
"?", then, asked "Should unread parameters and `for each` names be refused unless marked `unused`, with a `case`
taking out only the values it reads?", the owner chose: "??".

## D62. A `mut` name can be changed through any depth of fields and positions

2026-11-23.

**Chosen.**
- **A change can reach through any number of fields and positions** of a `mut` name, as `bodies[pos: i].vx = 1.0`,
  and a method can end the chain, as `goblin.items.add("Gem")`.
- **It changes only that name's own value** (D15), and copy-on-write lets it happen in place, so it costs no more than
  one step does.
- **Every step is checked:** a bad position anywhere stops the script at its line (Unio D46).
- **`Dict` keys partway along a chain,** as `stock[key: "sword"].count = 1`, aren't decided yet, since the key might be
  missing partway through a line.

```
mut bodies = [Body[x: 0.0, vx: 1.0], Body[x: 5.0, vx: -1.0]]
bodies[pos: 1].vx = 2.0
goblin.items.add("Gem")
```

**Weighed.**
- One step only, as decided before (D27, D32, Unio D80): a part of a part is copied out, changed, and put back, three
  lines for one change, as n-body showed Seal's building session.

**Why this won.** It's the same change as one step, a name changing its own value, written once; Hylo, which Seal's
memory model comes from, works the same way.

**Tankun's words.** Asked "Should a `mut` name allow changes through any depth of fields and positions, with a method at
the end, leaving `Dict` keys partway along for later?", the owner chose: "??".

## D63. Unio's line rules, in Seal's syntax: comments, blank lines, indentation, spacing, line endings and `\`

2026-11-23.

**Chosen.** Seal takes Unio's rules for how lines are written:
- **Comments:** `//` comments to the end of the line, and `///` is a doc comment on the lines right before a
  declaration (Unio D74). A block comment is `comment name` on its own line, closed by a plain `end` (D20), and
  everything between is ignored.
- **Blank lines:** one in a row anywhere; two or more in a row are refused (Unio D97).
- **Indentation:** 4 spaces per level; anything else, a tab included, is refused, with the corrected line as the fix
  (Unio D10).
- **Spacing:** fixed, as Unio's table has it, with one space on each side of operators, `->`, `!`, `==` and `!=`
  included (D45, D59), and none inside brackets; a spacing mistake is refused, with the corrected line as the fix
  (Unio D98, D100).
- **Line endings:** `\r\n` counts as one line break (Unio D144).
- **Text:** `\` makes the next character literal, as `\"` and `\\`, and `\{` inside `fmt` text (Unio D30).

**Weighed.**
- Free spacing, as Lua and Python allow. Every refusal gives the fix, and fixed spacing makes every script look alike
  to whoever reads it.

**Why this won.** They're designed and tested in Unio, and nothing in Seal's purpose asks for them to differ. Seal's
building session read Unio's conventions meanwhile and stopped on everything else.

**Tankun's words.** Asked "Should Seal take Unio's line rules as listed, in Seal's syntax?", the owner chose: "??".

## D64. `==` and `!=` compare two texts exactly, character by character

2026-11-23.

**Chosen.**
- **`==` and `!=` work on two `Text`s:** equal when they hold the same characters in the same order. It's exact and
  case-sensitive, so `"Yes" != "yes"`.
- **Nothing is normalised behind the script's back:** "é" stored as one character and "e" followed by an accent mark
  are different texts, the same on every machine (D50).
- **`<` and `>` on text,** alphabetical order, aren't decided yet: what counts as alphabetical depends on the language
  being written.

```
if answer == "yes"
if name != ""
```

**Weighed.**
- Normalising Unicode before comparing. It needs tables that change between Unicode versions, which would break D50
  across Seal versions, and it hides work. A way to normalise on purpose can come later.
- Ignoring case. "Yes" and "yes" being equal surprises as often as it helps, and lower- and upper-casing depend on
  the language too.

**Why this won.** The simplest rule that's the same everywhere, as Rust, Lua and JavaScript compare text. Unio leaves
comparing text open (its chapter 5); Seal's building session needed it for the word-count benchmark.

**Tankun's words.** Asked "Should `==` and `!=` compare two texts exactly, character by character, with no
normalising, and `<` and `>` on text left for later?", the owner chose: "??".

## D65. Text's length says its unit, `.len.egc`, `.len.ucp` or `.len.bytes`; text is reached by code points

2026-11-23.

**Chosen.**
- **A text's length always names its unit,** and a bare `.len` on text is refused, with the three as the fix:
  - `.len.egc`, extended grapheme clusters, what a person sees as one character: 👍🏽 is 1;
  - `.len.ucp`, Unicode code points: 👍🏽 is 2;
  - `.len.bytes`, its UTF-8 bytes: 👍🏽 is 8.
  The docs teach `egc` as short for extended grapheme cluster, Unicode's own abbreviation, and `ucp` as short for
  Unicode code point, as Unio's D2 has short forms taught.
- **Each Seal version pins one Unicode version,** so where a grapheme ends never changes within a version (D50); moving to
  a newer Unicode is a listed change in a new Seal version.
- **`[pos:]`, `[offset:]` and `for each` reach a text by code points,** each giving a `Text` of one code point.
- **`.split(by: t)` splits a text into a `List<Text>`,** keeping empty pieces, so `"a  b"` gives `["a", "", "b"]`;
  `.split.no_empty(by: t)` drops them.
- Lists keep their bare `.len`, since an item is never ambiguous.

```
words = line.split.no_empty(by: " ")
if name.len.egc > 12
    show_msg("That name is too long")
end
```

**Weighed.**
- A bare `.len` counting characters by default. Counting bytes as characters, or the other way round, is the classic
  text bug in C and Go.
- `.len.chars`. "Char" means a byte in C, a UTF-16 unit in Java and JavaScript, and a code point in Rust.
- `.len.code_points`, Unicode's term spelt out. Precise but long; `ucp` keeps the precision, with the `u` saying it's
  Unicode's.
- `cp`, for code point: an abbreviation with an unfortunate other meaning.
- `ugc` or `ugp` for graphemes: in games, UGC means user-generated content; `egc` is Unicode's own abbreviation.
- Graphemes left out for now, as the design claude first proposed, since Unicode's tables change between versions.
  Games need them, as for a name limit that counts what the player sees, and pinning one Unicode version per Seal
  version keeps D50.

**Why this won.** Every length says exactly what it counts, in short words that stay accurate, and a script can count
what players see without ever cutting an emoji in half.

(Changed by D66: graphemes are the default, so a bare `.len` counts them, and text is reached by graphemes.)

**Tankun's words.** "Mf, where's narrowings", "Can we shorten the other two? Not bytes", "Where's codepoints", "The fuck?
What unit is chars", "`.bytes`, `ucp`, `ugp`? Not bare `cp` for obvious reasons.", "Why no graphemes?", then, asked
"Should text's length come in all three, `.len.egc`, `.len.ucp` and `.len.bytes`, with each Seal version pinning one
Unicode version, a bare `.len` refused, and the rest working in code points?", the owner chose: "yea".

## D66. Seal's text defaults to graphemes: `.len`, `[pos:]`, `[offset:]` and `for each` all count what a person sees

2026-11-23.

**Chosen.**
- **A bare `.len` on text counts extended grapheme clusters,** what a person sees as one character, so `.len` and
  `.len.egc` are the same.
- **`[pos:]`, `[offset:]` and `for each` reach a text by graphemes,** each giving one grapheme as a `Text`, so they
  always agree with `.len`.
- **`.len.ucp` and `.len.bytes` stay as narrowings** for the rarer need, as `.nearest.even` is beside `.nearest`
  (Unio D178).
- **`.split(by:)` and `.split.no_empty(by:)`** are unchanged.

```
for each i in range[from: 1, to: name.len]
    show_msg(name[pos: i])          // never half an emoji
end
```

This changes D65, which refused a bare `.len` and reached text by code points.

**Weighed.**
- D65's way, every length naming its unit and text reached by code points: right for Unio, the language for learning
  things properly, but a surprise to a scripter who sees 👍🏽 counted as 2.
- Graphemes for `.len` alone. `.len` and `[pos:]` would count different things, and a loop over a name would cut an
  emoji in half.

**Why this won.** Seal is meant to be easier to write, so it counts what people see, as Swift's `String.count` does,
and everything about text agrees with that count. The cost is speed: reaching the 500th grapheme means walking the
text, negligible for the short texts games use, and the VM can remember the boundaries it has found.

**Tankun's words.** "Actually, wait. Since it's Seal, and not Unio (learn master). Should we default to egc?", then,
asked "Should Seal's text default to graphemes for `.len`, `[pos:]`, `[offset:]` and `for each`, with `.len.ucp` and
`.len.bytes` as narrowings?", the owner chose: "yea".

## D67. At the top level, a name is used only after it's made, nothing pauses, and there's no `return`, `fail` or `?`

2026-11-23.

**Chosen.** A script's top level runs once, top to bottom, when it's loaded (D4), and three things are refused there,
at load time:
1. **Reaching a top-level name before the line that makes it,** directly or through a procedure the top level calls,
   since loading hasn't made it yet. The host's calls come after loading, when every top-level name exists.
2. **Pausing,** through a door or a procedure that can pause (D49, D52): the host waits for loading to finish (D48).
3. **`return`, `fail` and `?`,** which hand something to a caller, and the top level has none. A failure there is
   handled on the spot, with `??` or `otherwise`.

```
show_msg(greeting())                          // refused: greeting reads title, not made yet
title = "Goblin Cave"
level = load_level("cave") ?? default_level   // fine: handled here
```

**Weighed.**
- Letting the top level pause, with loading coming back paused. Every host would have to handle a half-loaded script.
- Leaving order to the running script, failing when a missing name is reached. Load time can see it, so it's caught
  there, as Seal catches everything it can (D17).

**Why this won.** It follows from what the top level is: code that runs once, at load, with nobody calling it and the
host waiting for it. It belonged with D4; Seal's building session found the gap.

**Tankun's words.** "?", "?", "Oopsies. I meant yes", after being asked "Should those three be refused at the top
level?".

## D68. Unio's `return` rules and its D9: every way gives a value, nothing follows a leaving line or an `if` that can leave

2026-11-23.

**Chosen.** Seal takes, in its own syntax:
- **Unio's D57:** if any `return` in a procedure gives a value, every way through must end in one; nothing may follow
  `return`, `break` or `fail` in the same block; and a bare `return` as a procedure's last line is refused.
- **Unio's D149:** a `while` counts as able to end, whatever its condition, so a procedure looping with `while true`
  still needs a `return` after the loop.
- **Unio's D9:** when any way through an `if` leaves, by `return`, `break` or a failure, nothing may follow its `end` in
  the same block; code that runs afterwards goes in the ways that don't leave.

```
proc on_hit[amount]
    if not alive
        return
    else
        hp = hp - amount
    end
end
```

Since Seal works out a procedure's result (D6), "a procedure that gives a value" means one with any `return` that gives
a value, written `-> Type` or not.

**Weighed.**
- Guard clauses, as in Lua, Roblox scripts and most languages: `if not alive` … `return` … `end`, then the rest. A
  habit Roblox scripters bring, and the body sits one level shallower; but a guard clause reads as two things in a row
  when it's one or the other.
- Leaving D9 out of Seal, as the design claude first did, judging it too strict for a quick scripting language.

**Why this won.** Tankun has chosen D9's rule each time it came up: in Plainly v1 (its D50), in Cyborg (its D430) and in
Unio, and its reasons, paths that read as alternatives at no cost at run time, don't depend on who the language is
for. `elif` keeps long chains flat.

**Tankun's words.** "Hm, why no `if` rule?", then, asked "Should Seal take Unio's `return` rules (D57, D149) and its D9,
so that nothing follows an `if` that can leave?", the owner chose: "incl".

(Changed by D145: `return` is written `ret`.)

## D69. A `for each` refuses calls that can change what it goes through, and pausing over a top-level name

2026-11-23.

**Chosen.** Extending Unio's D173, which refuses changing what a `for each` goes through inside its body:
- **A call that can change it is refused inside the loop.** Seal works out which procedures can change which
  top-level names, from their bodies, as it does for failures and pauses (D44, D52).
- **Pausing inside a loop going through a top-level name is refused,** since another task could change it meanwhile
  (D51). The fix is to copy it into a name of its own first, which costs almost nothing with copy-on-write (D15).

```
enemies_now = enemies
for each e in enemies_now
    hurt(e)
    wait(seconds: 1)
end
```

**Weighed.**
- Only D173's direct change refused. A change hidden inside a call, or made by another task during a pause, would
  slip past it.
- Every loop silently going through a snapshot. D173 refused that for Unio: a reader may expect the loop to see the
  change, and nothing would say it won't.

**Why this won.** A loop never goes through something that can change under it, and where a snapshot is wanted, the
copy line says so. Seal's building session found the gaps.

**Tankun's words.** "Bro, the comments are stacking onto another line", then, asked "Should a `for each` refuse calls
that can change what it goes through, and refuse pausing while going through a top-level name, with copying first as
the fix?", the owner chose: "??".

## D70. A value-giving call can't stand alone, nor can a line that only works out a value

2026-11-23.

**Chosen.** As in Unio (Unio D120, D161):
- **A call that gives a value can't stand alone,** its value dropped. To drop one on purpose, give it a name marked
  `unused` (D3): `unused roll = roll_dice()`.
- **A line that only works out a value is refused,** as `score + 1` alone, almost always a typo for
  `score = score + 1`.
- **A call that gives nothing stands alone,** as `show_msg("hi")`.

**Weighed.**
- Dropping values silently, as most languages do. A dropped value is usually a bug, and Seal already has a way to drop
  one on purpose.

**Why this won.** It's Unio's rule, and it fits D2's: nothing made is quietly ignored, and `unused` says when it's on
purpose. Seal's building session stopped on it as "not designed yet".

**Tankun's words.** Asked "Should a value-giving call standing alone, and a line that only works out a value, be
refused, with `unused` as the way to drop a value on purpose?", the owner chose: "??".

## D71. One spelling means one thing wherever it's seen: no shadowing

2026-11-23.

**Chosen.** A name can't be made, as a name, a parameter, a `for each` name or a `case` value, where its spelling
already means something: a top-level name, another name in use, a procedure, a door or a built-in. It's D56's "while a
name exists, it can't be made again" applied everywhere, with no exceptions.

```
results = [3, 12, 7]
proc best[results]        // refused: results is a top-level name
roll = roll()             // refused: roll is a procedure
show_msg = "hi"           // refused: show_msg is a door
```

**Weighed.**
- Shadowing, as most languages allow, where an inner name hides an outer one of the same spelling. A classic source of
  "why didn't my change stick?" bugs, and easier to hit in Seal, whose names have no `$` (D7).
- Unio's split, where a `$` name can share a procedure's spelling (Unio D127). Seal has no `$` to tell them apart.

**Why this won.** A reader never has to work out which of two things a spelling means, and the cost is picking another
word now and then. Seal's building session asked, after test d038 relied on a parameter sharing a top-level name.

**Tankun's words.** Asked "Should a name be refused wherever its spelling already means something there, with no
shadowing at all?", the owner chose: "??".

## D72. Records inside records, and a type holding itself where a value can end

2026-11-23.

**Chosen.**
- **A record can hold a record,** as a field of a record type. It's one bigger value, copied as a whole (D15) and
  changeable deep down through a `mut` name (D62).
- **A type can hold itself where a value can end:** through a `one_of` case, as `node[left: Tree, right: Tree]` beside
  `leaf`, or through a `List`, a `Dict` or a `Maybe`, all of which can be empty.
- **A type holding itself with no way to end is refused,** as a `record Node` with a field `next: Node`; the fix wraps
  it, as `next: Maybe<Node>`.
- **No box is needed,** unlike Cyborg (Cyborg D453), since Seal's VM keeps such values on its own heap; and since no
  reference can be kept (D15), they're always trees, never cycles.

```
record Dialogue
    line: Text
    choices: List<Dialogue>
end

one_of Tree
    leaf
    node[left: Tree, right: Tree]
end
```

This lets D57's set-aside benchmark, binary-trees, join.

**Weighed.**
- Flat records only, with branching faked by numbered IDs into one big list. A missing ID is found only while running,
  where Seal could check the real thing at load time.

**Why this won.** Games are full of things made of parts and things that branch: stats inside an enemy, dialogue trees,
behaviour trees, menus, skill trees and bags inside bags.

**Tankun's words.** "What for?", then, asked "Should records be allowed inside records, and a type allowed to hold
itself only where a value can end, through a `one_of` case, a list, a `Dict` or a `Maybe`?", the owner chose: "??".

## D73. A list moves freely into a limit at least as big, and fails with `full` into a smaller one

2026-11-23.

**Chosen.**
- **A list's `len.max` is part of its type** (Unio D167).
- **Moving a list into a name whose limit is at least as big, or has none, is allowed:** it always fits.
- **Moving it into a smaller limit, or from no limit into a limited name, can fail with `full`** (Unio D168), handled
  with `??` or `otherwise` (Unio D23), as `mut small: List<Text>[len.max: 5] = big_bag ?? []`. Like a `Dict` lookup
  (D32), it's a failure that isn't a call.
- **The same key twice in one `Dict` literal is refused,** since one of the two would silently vanish.
- **A list literal longer than its `len.max` is refused,** the written form of `full`.

```
mut roomy: List<Text>[len.max: 10] = small_bag
mut small: List<Text>[len.max: 5] = big_bag ?? []
```

**Weighed.**
- Refusing every move between different limits, as the design claude first proposed. Seal already has the failure
  for "it might not fit".

**Why this won.** A move that always fits needs nothing, and one that might not says what happens when it doesn't,
with the failure Seal already has for a full list. Tankun pointed out it could be handled.

**Tankun's words.** "?", "Don't you handle num 3?", "Wait, does Seal have full err handling yet?", "correct?", then,
asked "Should a list move into any limit at least as big freely, and into a smaller limit with `full` as a failure
handled with `??` or `otherwise`, while a repeated `Dict` key and an over-long list literal are refused?", the owner
chose: "??".

## D74. `record` stays the word for a record

2026-11-24.

**Chosen.** D27 stands: a record's type is declared with `record`, and each value made from it is a record.

```
record Student
    name: Text
    class: Text
    number: Whole
    year: Whole
end

fern = Student[name: "Fern Wattana", class: "M.3/2",
    number: 17, year: 2026]
```

A record is one stored entry with named parts, as in English a student's school record or a patient's file: the
`record Student` line is the blank form, and each `Student[…]` one filled-in form.

**Weighed.**
- `blueprint`, since the declaration is a template, as Tankun felt. Unreal Engine's Blueprints already mean visual
  scripting in game making, where NginSeal is aimed, and it's long for a word typed often.
- `type`, the design session's alternative. `Whole` is a type too, as Tankun pointed out, so it doesn't say what kind
  of type, and `one_of` makes types as well.
- `struct`, Rust's and C's word, which Tankun guessed it was.

**Why this won.** `record` says what each value is, a group of named fields, in the word business languages have used
for it since COBOL, and nothing else in game making uses it.

**Tankun's words.** "Okay, so why is it called a record? Seems more like a blueprint", "Honestly? Ahhh, I feel
blueprint, man. But idk if I should change it", "`type`? You profound fuck, `Whole` is also a type", "Okay, okay.
Explain to me how English record works", "Bro thinks I know more Thai than English.", "Show me a student record, not
real", then, asked "Should Seal keep `record`?", the owner chose: "Ahhhh, keep that shi"

## D75. Every text fills in its braces, with `\{` for a brace as it is; `fmt` goes

2026-11-24.

**Chosen.** Text fills in what's in its braces wherever it's written, replacing D12's `fmt("…")`, as Unio's D200 does:

```
show_msg("Hi {player.name}, {lives} lives left")
greeting = "Round {round}!"
show_msg("Type \{help} for commands")
```

- **A brace to show as it is is written `\{`,** as D63 already has it, so the last line shows `Type {help} for
  commands`.
- **Braces keep what D12 and D28 allow:** a name, followed by its fields and facts, as in `{player.name}` and
  `{bag.len}`; a name, field or fact that doesn't exist is refused at load time.
- **`fmt` goes,** from the built-ins too.

**Weighed.**
- `fmt("…")` (D12). Text not meant to fill needs no `\`, but there are two kinds of text, and `show_msg("{tries}")`
  showing `{tries}` is a trap, which Unio's D200 removed for the same reason.

**Why this won.** One kind of text, filled the same way in a call or a name, matching Unio's text, which Tankun wanted
Seal's formatting to follow.

**Tankun's words.** "Mf, you know. Let me design some Seal instead Ngin rn. First of all, I'll make its formatting
follow Unio, and maybe add named `end`s, because I'm not used to bare", "yea`" (meaning text formatting), "`{player.name}`
Let me guess that's a struct? Just trying to learn programming rn, haha. Yes, I don't fucking know how to program
<skull emoji>", "What's it fir?", then, after D74, asked "Should every Seal text fill its braces, with `\{` for a brace
as it is, replacing `fmt(...)`?", the owner chose: "yea"

## D76. Blocks close with `end` and what they close, as Unio's do

2026-11-24.

**Chosen.** A block closes with `end` followed by what it closes, replacing D20's plain `end`, in Unio's forms (Unio
D8) and the same pattern for Seal's own blocks:

```
proc heal[hp: Whole] -> Whole
    if hp < 10
        return hp + 5
    else
        return hp
    end if
end proc heal
```

| Block | Closer |
|---|---|
| `if`, with its `elif` and `else` | `end if` |
| `while` | `end while` |
| `for each` | `end for` |
| `match` | `end match` |
| a call's `otherwise` | `end otherwise` |
| `proc heal[…]` | `end proc heal` |
| `record Enemy` | `end record Enemy` |
| `one_of Event` | `end one_of Event` |
| `fam.proc spawn` | `end fam.proc spawn` |
| `comment old_scoring` | `end comment old_scoring` |

A closer at the wrong depth or naming another block is refused, and the language server types the closer when a block
is opened. D20's rules on depth and on naming the block a missing closer belongs to stand.

**Weighed.**
- A plain `end` (D20), as Lua, Ruby and Luau write it: shorter, and an editor shows which block each one closes.

**Why this won.** Tankun is used to Unio's closers and writes both languages, and with the language server typing the
closer, a longer one costs nothing to write while staying readable where there's no editor: chats, screenshots and
messages.

**Tankun's words.** "Mf, you know. Let me design some Seal instead Ngin rn. First of all, I'll make its formatting
follow Unio, and maybe add named `end`s, because I'm not used to bare" (quoted whole in D75), "One word: IDE", "And
btw, that is illegal Seal?", "IDEs could fucking auto insert end", then, asked "Should Seal close blocks with Unio's
named `end`s, replacing D20's plain `end`?", the owner chose: "yea"

(Replaced by D102: bare `end` again, with an optional, checked `\\` note.)

## D77. Text is joined only with braces; `&` goes

2026-11-24.

**Chosen.** Seal has no operator for joining text, replacing D29's `&`, as Unio's D201 does. Text is joined by filling
it in (D75):

```
show_msg("A {kind} appears")
show_msg("Score: {score}")
```

- **A `Whole` and a `Bool` in braces become text by themselves,** as they did with D29's `&`.
- **`&` and `+` on text are refused,** each with the braces form as the fix; their wording comes with a later batch.
- D29's test becomes `d077_braces_join`.

**Weighed.**
- Keeping `&`, which turns a `Whole` or a `Bool` into text by itself (D29). With braces filling everywhere (D75), it's
  a second way to build the same text, and braces already hold everything it could join, fields and facts included.

**Why this won.** One way to build text, the one that looks like what it shows, matching Unio.

**Tankun's words.** Asked "Should Seal drop `&`, so text is joined only with braces, as in Unio?", the owner chose:
"yea"

## D78. Seal recommends Unio's colours and font, and forces neither

2026-11-24.

**Chosen.**
- **Seal's docs show code in Unio's colours and font:** D194's colours, with D197's rule for narrowings, and Atkinson
  Hyperlegible Mono with no ligatures (Unio D198).
- **Seal's editor extension offers Unio's colours as a theme** and suggests it once, when it's installed, without
  switching to it. The editor's own theme stays the default.
- **The language server only says what kind each piece of code is** (D7), which any theme colours; with Unio's theme
  picked, those kinds get Unio's colours.
- **A host shows Seal's messages however it likes:** Seal's library colours nothing.

**Weighed.**
- Unio's colours and font as the fixed choice, as Unio does for its own command and docs (Unio D193). Seal runs inside
  other people's programs and editors, which choose their own look.

**Why this won.** Seal and Unio look alike wherever Seal shows its own code, and nobody embedding Seal or writing it in
their own editor has a look forced on them.

**Tankun's words.** Asked "Should Seal recommend Unio's colours and font, used in its docs and offered as an optional
editor theme, without forcing either?", the owner chose: "yea"

(Changed by D216: under Solarized Dark and Solarized Light, `.wax` files take Unio's colours by default.)

## D79. `?? crash` works on a `Maybe`; `?? ignore` on one is refused

2026-11-24.

**Chosen.**
- **`?? crash` on a `Maybe`** stops the script with a failed check when it's `none`, as `?? crash` does for a failure
  (D54): `id = nearest_enemy() ?? crash` says there must be one.
- **`?? ignore` on a `Maybe` is refused,** with `??` and a value as the fix, since the name would be left with nothing
  in it, which is the `nil` D38 rules out. `?? ignore` stays for calls that can fail and give back no value, as
  `save(game) ?? ignore`.

The wordings come with a later batch.

**Weighed.**
- Refusing both on a `Maybe`, leaving `??` with a value and `match`. `?? crash` says plainly "this can't be missing
  here", which a learner otherwise writes as a `match` with a stop in one case.

**Why this won.** Each keeps its meaning from failures, and a name never holds nothing.

**Tankun's words.** "Wait, what the fuck happens if you make a List wit no mut?", "Wait, wait. No value? Like fucking
NULL?", "What would `ignore` do?", then, asked "Should `?? crash` work on a `Maybe` and `?? ignore` be refused?", the
owner chose: "yea"

## D80. `instead` is the last line of its case

2026-11-24.

**Chosen.** Once `instead` runs, the call has its value and the script carries on after `end otherwise`, so a line
after `instead` in the same case is refused, as a line after `return` or `break` is (Unio D57). Anything else the case
does goes before it:

```
level = load_level(name) otherwise
    case not_found
        show_msg("Starting at 1")
        instead 1
end otherwise
```

The wording comes with a later batch.

**Weighed.**
- Allowing lines after it, run before carrying on. `instead` would then mean "remember this value" rather than "use
  this value now", and the order of the lines would no longer be the order things happen.

**Why this won.** A line that can never run is a mistake, and Seal already refuses it after every other way of leaving
a block.

**Tankun's words.** Asked "Should `instead` have to be the last line of its case?", the owner chose: "yea"

(Changed by D144: `instead` is written `use`.)

## D81. A procedure's header writes its types

2026-11-24.

**Chosen.** Every parameter writes its type, and a procedure that gives back a value writes `-> Type`, replacing D5's
and D6's types worked out from the body:

```
proc greet[name: Text] -> Text
    return "Hello, {name}"
end proc greet

proc on_hit[amount: Whole]
    hp = hp - amount
end proc on_hit
```

- **A parameter with no type is refused,** and so is a procedure that gives back a value without `-> Type`.
- **The body is checked against the header,** so a mistake is reported where it is, and the host's calls are checked
  against the header at load time (D48).
- **Names made inside a body, and at the top level, still take their type from their value** (D2, D30).
- **`! [failures]` stays optional,** worked out from the body (D44); whether to require it is its own question.

**Weighed.**
- Types worked out from the procedure's own body (D5, D6). Shorter headers, but a mistake in the body can change a
  procedure's type, and what the host is calling isn't written anywhere.

**Why this won.** A procedure is what the host calls (D4), so its header is Seal's interface, and an interface is
written down. It's the split Tankun sketched for Keel: names inferred, procedures typed.

**Tankun's words.** has code, then, asked "Should Seal procedures write their parameters' types and their result
type, replacing D5's and D6's inference for procedures?", the owner chose: "yea"

## D82. A written type may leave out the parts its value shows

2026-11-24.

**Chosen.** D30's rule, written only where the value can't say it, applies to each part of a type, not only the whole:

```
board: Array[len: 64] = [all: 0]          // Whole, from the 0
names: List[len.max: 3] = ["A", "B"]      // Text, from the items
```

- **What the value doesn't show must be written:** `bag: List[len.max: 10] = []` is refused, since `[]` shows no item
  type, with the full type as the fix.
- **Writing the full type stays allowed,** as `Array<Whole>[len: 64]` (D30).

**Weighed.**
- The full type whenever any of it is written (D30 as it stood). A length that only the writer knows would bring the
  item type with it, though the value already says it.

**Why this won.** It's D30's own reason taken one step further: write what only you know, and let the value say the
rest.

**Tankun's words.** The idea came with Tankun's sketch for D81 (`board: List = [all: 0] // <Whole> infer`). Asked
"Should a written type be able to leave out its item type when the value shows it, as `board: Array[len: 64] = [all:
0]`?", the owner chose: "yea"

## D83. A name can't be `all`

2026-11-24.

**Chosen.** `all = 5` is refused, as is a parameter, a `for each` name or a `case` value named `all`, so `[all: value]`
always means a list or array whose every item starts as `value` (D22, Unio D169), never a `Dict` keyed by a name. Its
wording comes with a later batch.

**Weighed.**
- Reading `[all: …]` as the list form unless a name `all` is in reach, as the building session stops on now. The same
  text would then mean a list in one script and a `Dict` in another.

**Why this won.** It's the case Unio settled the same morning for `range` (Unio D207): a word with a meaning of its own
in brackets can't also be a name.

**Tankun's words.** Asked "Should `all` be refused as a name in Seal?", the owner chose: "yea"

## D84. A procedure that can fail writes `! [ … ]` in its header

2026-11-24.

**Chosen.** A procedure that can fail lists its failures with `! [ … ]` on its first line, after `-> Type` if it has
one, replacing D44's failures worked out from the body:

```
proc load_level[name: Text] -> Level ! [not_found, broken]
```

- **The list must match the body exactly:** every `fail`, and every failure passed up with `?`. A missing or extra
  failure is refused, with the right list as the fix, so it can be copied.
- **A procedure that can't fail writes no `!`.**
- `fail name` stays as D44 has it.

**Weighed.**
- Failures worked out from the body, written only if wanted (D44). Shorter headers, but a change deep in a body, such
  as a new `?`, could quietly add a failure every caller then has to deal with.

**Why this won.** D81's reason: the header is what the host calls, and a host gets each failure back as an error
(D48), so what can come back is written there. It's also how Unio writes it.

**Tankun's words.** Asked "Should a procedure that can fail write `! [ … ]` in its header, replacing D44's worked-out
failures?", the owner chose: "yea"

## D85. A host's types are used without declaring them, as doors are

2026-11-24.

**Chosen.** A host opens its own records and `one_of`s for a script, made with `#[derive(Seal)]` (D48), the way it
opens doors (D11). A script uses them by name with nothing declared:

```
// Vec2 is the host's: no record Vec2 here
player_pos = Vec2[x: 40.0, y: 80.0]
```

- **A script declaring a type with a host type's name is refused,** since one spelling means one thing (D71).
- **The language server shows a host type's fields and cases,** as it shows a door's parameters.
- A host type's names follow Seal's spelling, checked when the host opens it, as for doors (D24).

**Weighed.**
- The script declaring a matching copy, checked against the host's when it loads, as the building session built
  meanwhile, since no decision covered it. Every script for a host, such as every NginSeal game, would start by
  repeating the host's types, and a slip in the copy would read as an error in the host.

**Why this won.** Everything a script gets from its host arrives the same way, opened by the host and used by name.

**Tankun's words.** "What the fuck? Why would you decl in Seal", then, asked "So, should host types be usable without
declaring them, the way doors are?", the owner chose: "yea"

## D86. D68's rule covers `match`, and an unread `at` name is marked `unused`

2026-11-24.

**Chosen.**
- **When any case of a `match` leaves,** by `return`, `break` or `fail`, nothing may follow its `end match` in the same
  block, as D68 has it for `if` (Unio D9). The rest goes in the cases that don't leave.
- **A `for each`'s `at` name that's never read is marked `unused`,** as `for each count at key unused item in stock`,
  as D61 has it for the `for each` name itself.

**Weighed.**
- Leaving `match` out of D68. A line after it would run on only some of its ways, which is what D68 is there to show.
- Allowing an unread `at` name. It's a name made and never read, which D2 refuses everywhere else.

**Why this won.** Each follows a rule already decided, for the same reason.

**Tankun's words.** Asked "Should both work that way?", the owner chose: "yea"

## D87. Labelled arguments and a case's values go in their declared order, unless `labels.any_order`

2026-11-24.

**Chosen.**
- **A call writes its arguments in the order the procedure declares them,** leaving out any with a default (D42).
  Another order is refused, with the reordered call as the fix, which the language server can apply.
- **`labels.any_order [ … ]`,** written by the procedure's maker in place of `labels`, lets its labelled arguments go
  in any order. It's a narrowing: an any-order kind of `labels` line. This is Cyborg's rule (its standard, 5.4).
- **A case takes out its values in their declared order,** skipping any it doesn't read (D61).

```
proc heal[hp: Whole, amount: Whole, times: Whole] -> Whole
    labels.any_order [amount as by, times as times]
    return hp + amount * times
end proc heal

hp = heal(hp, times: 2, by: 10)    // allowed, only for heal
```

**Weighed.**
- Any order everywhere, as Python and Kotlin allow named arguments. The names keep it unambiguous, but calls to one
  procedure would read differently from place to place.
- Declared order only, as the design session first proposed. Tankun pointed to Cyborg, which lets a maker opt out.
- A case's values in any order, as the design session first proposed, comparing them to labels at a call, which it
  wrongly said already went in any order: neither Seal nor Unio had decided label order.

**Why this won.** One way by default, so every call reads alike, and freedom where the maker says order doesn't
matter.

**Tankun's words.** "Wait, labels at a call are ordered?", "Cyborg just defaults to ordered, and allow maker to
unorder", "Is it really a narrowing?", then, asked "Should Seal take Cyborg's rule, with labels in declared order
unless the maker writes `labels.any_order`, and a case's values in declared order?", the owner chose: "yea. Should we
add optional `Whole, hp, amount, times`?"

## D88. Parameters sharing a type can be grouped, with ` : ` before the group's type

2026-11-24.

**Chosen.** Parameters next to each other that share a type can list their names and write the type once after them,
as Go does, with a space on each side of that `:`, since it covers the whole group:

```
proc heal[hp, amount, times : Whole]
proc hit[hp, amount : Whole, by: Text]
proc greet[name: Text]
```

- **Each group takes the type after it,** so a parameter of another type is one more group at the end, with nothing
  rewritten.
- **A group's `:` without the spaces, and a single name's `:` with them, are refused,** with the respaced header as
  the fix, as spacing always is (D63). It's spacing's one exception: a different spacing for a different meaning, as a
  negating `-` has no space after it (Unio D27).
- **Writing each type stays allowed,** as `[hp: Whole, amount: Whole]` (D21, D81).

**Weighed.**
- Each parameter writing its own type only, as Unio's D126 chose. Long headers once D81 made types required.
- The type once in front, as `[Whole hp, amount, times]`, Unio's D61, which D126 replaced: a parameter of another type
  means rewriting the header into the other form.
- The group's type with the usual `: `, as `[hp, amount, times: Whole]`. As Tankun pointed out, a group's type isn't
  the same thing as one name's, and that reads as the type of `times` alone.

**Why this won.** Shorter headers where types repeat, a header that grows by adding a group, and spacing that shows at a
glance which `:` covers a group.

**Tankun's words.** "yea. Should we add optional `Whole, hp, amount, times`?" (quoted whole in D87), "Who the fuck
said they could mix", has code, "Why no space? It's not the same thing", then, asked "Should Seal let parameters share
a type as a group, `[hp, amount, times : Whole]`, with a space on both sides of the group's `:`?", the owner chose:
"yea"

(Replaced by D229: parameters aren't grouped; each gives its own type.)

## D89. Splitting by empty text is refused while loading wherever it can be seen

2026-11-24.

**Chosen.**
- **`split(by: "")` is refused while loading,** and so is any separator the checker can see is empty, with `for each`
  over the text as the fix, since that gives its letters (D66).
- **A separator that only turns out empty while running is a failed check,** as dividing by zero is (D18, D54, Unio
  D46): nothing is guessed for it.

Its wording comes with a later batch.

**Weighed.**
- Giving each letter, as JavaScript does. A silent answer to what's most likely a mistake.
- `by:` taking only text written in the call, so every case is caught while loading. A special rule for one argument.
- A type for text that can't be empty, so the checker proves it. Machinery Seal isn't built for: it's neither CyborgPL
  nor Lua, as Tankun put it.

**Why this won.** Refusing at load time wherever it's possible, and stopping where it isn't, is how Seal treats every
other mistake.

**Tankun's words.** "Why not comptime?", "What the fuck", "What the fuck?", then, asked what they meant by load time,
Tankun answered: "Like, bro. We aren't fucking Cyborg**PL**, and we're not fucking Lua either.
What I'm saying is fucking refusing at compile time is possible, do it"

## D90. A `Dict` key partway along a change is refused

2026-11-24.

**Chosen.** A change can't go through a `Dict` key on its way, since a missing key is a failure (D32) and a change has
nowhere to deal with it: `??` and `otherwise` belong to calls. The value is taken out, changed and put back:

```
shops[key: "north"].stock.add("Key")      // refused

mut north = shops[key: "north"] ?? crash
north.stock.add("Key")
shops[key: "north"] = north
```

- **A key at the very end of a change stays allowed,** as `shops[key: "north"] = north`, which sets or adds it (D32).
- The refusal's fix is the three lines; its wording comes with a later batch.

**Weighed.**
- Allowing it, with a missing key a failed check that stops the script. A lookup that's expected to fail sometimes
  would then stop scripts silently, nowhere in sight.

**Why this won.** Every way a lookup can fail stays visible on the line where it's dealt with.

**Tankun's words.** "?" (to the question), then, asked "Should a lookup in the middle of a change like that be
refused?", the owner chose: "??" (yes)

## D91. Comments: a space before `//`, comments inside brackets, `///` on any declaration, `comment` a keyword

2026-11-24.

**Chosen.**
- **A `//` after code has one space before it,** as `x = 1 // hi`; `x = 1// hi` is refused, with the spaced line as
  the fix.
- **A comment line inside an open bracket is allowed,** indented like the line after it, as any comment line is (Unio
  D145, through D63).
- **`///` documents any declaration:** a procedure, a family, a record, a `one_of`, a field, a case or a top-level
  name. The language server shows it on hover.
- **`comment` is a keyword,** as in Unio's keyword table, so it can't be a name.

Two of the building session's questions were already answered: a comment line's indentation follows Unio D145
through D63, and a block comment ends at its own `end comment name` (D76).

**Weighed.** Nothing else was weighed: each follows what Unio does, or what Seal's spacing rules already say.

**Why this won.** Comments follow the same rules as everything else on a line.

**Tankun's words.** Asked "Do all four work that way?", the owner chose: "yea"

## D92. In text, `\` goes only before `"`, `\` or `{`, and a tab character is refused

2026-11-24.

**Chosen.**
- **A `\` before any character but `"`, `\` or `{` is refused while loading,** as `"Line 1\nLine 2"`, with a `why:`
  saying `\n` isn't a new line in Seal, so a habit from another language doesn't turn into a stray `n`.
- **A tab character inside text is refused,** as tabs are everywhere else in a script (D63), since it can't be told
  from spaces.

How a new line or a tab is written inside text isn't decided, in Seal or Unio. The wordings come with a later batch.

**Weighed.**
- Showing the character after `\` as it is, so `\n` prints `n`, as Unio D30's rule reads on its own. A silent
  surprise for anyone used to C, Python or JavaScript.

**Why this won.** A script that can't mean what it looks like it means is refused, with the reason given, rather than
run.

**Tankun's words.** Asked "Should `\` before anything but `"`, `\` or `{`, and a tab inside text, both be refused?",
the owner chose: "yea"

## D93. Seven refusals: empty braces, built-in names, nested declarations, `_` in types, leading zeros, other letters, blank lines in brackets, empty `one_of`s

2026-11-24.

**Chosen.** Each is refused while loading, with its wording in a later batch:
- **Empty braces in text,** as `"{}"`, with `"\{}"` as the fix to show them.
- **A procedure named after a built-in or a door,** since one spelling means one thing (D71).
- **A `record`, `one_of`, `proc` or `fam` inside a block:** they're declared at a script's top level only.
- **A `_` in a type's name,** since types are `CamelCase` (D24), and **a number with a leading zero,** as `007`.
- **Letters beyond plain English in a name,** as `café`, for now, as Unio's names are (Unio D99).
- **A blank line inside an open bracket,** so a statement spread over lines stays in one piece (D8).
- **A `one_of` with no cases,** since no value of it could exist.

**Weighed.** Nothing else was weighed: each follows a rule Seal or Unio already has, and the building session had
stopped on each as not designed yet.

**Why this won.** What Seal can't mean, it refuses with a fix.

**Tankun's words.** Asked "Should all seven be refused?", the owner chose: "yea"

## D94. `places:` in braces, as Unio has it

2026-11-24.

**Chosen.** A `Float` in braces can take `places:` after a comma, exactly as Unio's D175 has it, with D176's rule for
values rounding to zero and D178's ties going away from zero:

```
show_msg("Speed: {speed, places: 2}")       // Speed: 0.30
```

It always shows that many digits, shows no `~`, since the text is exactly the rounding asked for, and `places:` on
anything but a `Float` is refused.

**Weighed.** Nothing else was weighed: Seal takes Unio's floats (D16, D22), and this was the part left open.

**Why this won.** A game shows a speed, a timer or a percentage without seventeen digits.

**Tankun's words.** Asked "Should Seal take Unio's `places:` in braces as it is?", the owner chose: "yea"

## D95. `==` and `!=` compare records, lists, `Dict`s and `one_of`s by their contents

2026-11-24.

**Chosen.** Since every name owns its value and nothing is shared (D15), two bigger values are equal when their contents
are:
- **records:** every field equal;
- **lists and arrays:** the same length, with equal items in the same order;
- **`Dict`s:** the same keys, each with an equal value; the order keys were added in doesn't count;
- **`one_of`s:** the same case, with equal values.

```
if player.pos == spawn.pos
if hand == ["A", "K"]
```

**Weighed.**
- Refusing `==` on them, comparing field by field by hand. Long, and easy to get wrong when a field is added later.
- Counting a `Dict`'s order. The order shows when going through it (D33), but it isn't part of what the dictionary
  holds.

**Why this won.** With no references, "the same contents" is the only thing "equal" can mean.

**Tankun's words.** Asked "Should `==` and `!=` work on records, lists, `Dict`s and `one_of`s, comparing their
contents?", the owner chose: "yea"

## D96. `<` and `>` on text are refused, for now

2026-11-24.

**Chosen.** `<`, `>`, and the other orderings, on two texts are refused while loading. How text is put in order is
decided when sorting is, as something that says how it orders.

**Weighed.**
- Ordering by character codes, as Lua and Python do. `"Zebra" < "apple"`, and `"é"` after `"z"`.
- Alphabetical order by Unicode's rules. It differs between languages, and needs large tables and a locale, much to
  carry in an embedded language.

**Why this won.** An operator would quietly pick one of several orders, none of them right everywhere.

**Tankun's words.** Asked "Should `<` and `>` on text stay refused for now?", the owner chose: "yea. When the fuck is
handler"

## D97. Handlers, as Unio's, with family members written without a keyword

2026-11-24.

**Chosen.** Seal has Unio's handlers (Unio D41 to D44), and inside any family, members are written without a keyword,
since the family's first line says what they are:

```
fam.proc spawn
    spawn[kind: Text]
        show_msg("A {kind} appears")
    end spawn
    spawn.boss[kind: Text]
        show_msg("The boss {kind} appears!")
    end spawn.boss
end fam.proc spawn

fam.handler level_failed
    start_over
        case not_found
            instead 1
        case broken
            instead 1
    end start_over
end fam.handler level_failed

level = load_level(name) otherwise level_failed.start_over
```

- **A procedure member is written by its full name,** as `spawn.boss`, since it's called on its own anywhere; a
  narrowed procedure is declared only inside its word's family (D43, Unio D41). This replaces D43's `proc` inside a
  family.
- **A handler member is written by its short name,** as `start_over`, since a handler is only ever used after
  `otherwise`, by its full name `level_failed.start_over`.
- **A member's closer is `end` and its name,** as `end spawn.boss` and `end start_over` (D76).
- **From Unio:** a handler is used as if its cases were written at the call and must cover every failure left there
  (Unio D40, D42); one that can `return` or `break` is marked `*` where it's used, as `level_failed.*give_up` (Unio
  D42); `include` brings a handler's cases into an `otherwise` block (Unio D43); and a handler can take parameters
  (Unio D44).

**Weighed.**
- Every member in full with its keyword, as `handler level_failed.start_over`, as Unio has it and the design session
  argued for. Tankun: "Do you really have to write `handler` again?"; the family's first line already says it.
- Handler members as `.start_over`, a short name with a dot, or as `handler start_over`, both proposed and taken back
  by the design session, which changed its answer several times when Tankun only asked whether it was sure. Cyborg's
  design session, asked by Tankun for an outside read, pointed out Cyborg's rule: full names, no repeated keyword
  (Cyborg D46, D47).
- The same naming in both families. Tankun, through Cyborg's design session: a short procedure member, as
  `boss[kind: Text]`, looks like another procedure, while a handler is never used on its own, so the two kinds of
  member are used differently and needn't match.
- Keeping `proc` inside procedure families, so every procedure starts with `proc`. A narrowed procedure only ever
  exists inside its family, as Tankun pointed out ("It's obviously a proc, though"), so there's no alone version for it
  to match.

**Why this won.** No word is repeated that the family's first line already says, each member is written the way it's
used, and handlers arrive as Unio designed them.

**Tankun's words.** "yea. When the fuck is handler" (quoted whole in D96), "Do you really have to write `handler`
again?", "What the fuck is readable on its own do?", has code, "Would the err only show one line?", "Why `.`
there?'[==]", "How?", "You sure?", "You sure?", "You sure?", "`start_at[level: Whole]`
How to reach into a list exactly like that, in Seal", "Ask Cyborg Design Claude about how fucked you are", "?", "So,
what's the idea, and why", "What about proc fams?", "Should we remove `proc` inside proc fam/", "Can you make `.boss`
outside of fam?", "It's obviously a proc, though. Since it's inside that, yk", then, asked "Should family members have
no keyword, with procedures by full name, handlers by short name, and the rest from Unio's handlers?", the owner
chose: "yea. What about `?!` replacing `otherwise` for non-block ver?"

(Changed by D98: on one line a handler follows `??`, and `otherwise` is only a block.)

(Changed by D110: handlers live in a `group.handler`, declared and reached with `::`.)

## D98. On one line, a handler follows `??`; `otherwise` is only a block

2026-11-24.

**Chosen.** `??` deals with a failure on one line with a value, `ignore`, `crash`, or now a handler, and `otherwise`
only ever opens a block of cases:

```
level = load_level(name) ?? 1
level = load_level(name) ?? level_failed.start_over
level = load_level(name) ?? level_failed.*give_up
level = load_level(name) otherwise
    include level_failed.start_over
end otherwise
```

Seal always knows a handler from a value, since one spelling means one thing (D71). This replaces D97's, and Unio
D42's, `otherwise level_failed.start_over` on one line.

**Weighed.**
- `otherwise` and the handler's name on one line, as Unio has it. A word doing two jobs, a one-line form and a block.
- `?!`, a new symbol for a handler on one line, as Tankun first asked and the design session then recommended: a third
  failure mark to learn beside `?` and `??`.
- `!!`, which Kotlin uses for the opposite, crashing when there's nothing there.

**Why this won.** `??` already means "deal with it on one line", and already takes things that aren't values.

**Tankun's words.** "yea. What about `?!` replacing `otherwise` for non-block ver?" (quoted whole in D97), has code,
"or just `??`?", then, asked "Should `??` take a handler on one line, with `otherwise` only for the block?", the owner
chose: "yea"

(Changed by D110: a handler is reached with `::`, as `?? level_failed::start_over` or `?? ::start_over`.)

## D99. A `range` is a `List<Whole>`

2026-11-24.

**Chosen.** `range[…]` gives a `List<Whole>`, so it can go anywhere a list can: stored in a name, passed to a
procedure, read with `.len` or `[pos: …]`, or gone through with `for each`.

```
rounds = range[from: 1, to: 3]        // [1, 2, 3]
for each i in range[from: 0, before: bag.len]
```

- **Going through a range with `for each` builds no list:** Seal counts as it goes. A script can't tell, so it's not a
  rule, only speed.
- **A range kept in a name is a real list,** and counts against the script's memory cap like any other (D14).
- A short, fixed run reads better written out, as `[1, 2, 3]`; a range is for long runs, steps, and runs that depend on
  values.

**Weighed.**
- A range only inside `for each`, as the building session stops on now. Storing or passing one would be refused for no
  reason a learner could see.
- A `Range` type of its own, as in Python and Rust. Another type, with its own answers to what `.add`, `[pos: …]` and
  passing it as a list do.

**Why this won.** Nothing new to learn: a range is a list you didn't have to write out.

**Tankun's words.** "why?", "Why not just make it a list?", "Why not just write it normally?", then, asked "Should a
`range` just be a `List<Whole>`, usable anywhere a list is?", the owner chose: "yea"

(Changed by D172: counting is written `for i from 1 to 3`; a `range` written straight into `for_each` is refused.)

(Replaced by D238: Wax has no `range`.)

## D100. Every value shows as it's written in Seal

2026-11-24.

**Chosen.** A list, array, record, `Dict` or `one_of` in braces, or through `be.Text`, shows exactly as it would be
written in a script, as a `Float` already does with its `~` (Unio D155):

```
show_msg("{bag}")          // ["Gem", "Key"]
show_msg("{orc}")          // Enemy[name: "Orc", hp: 50]
show_msg("{stock}")        // ["sword": 1, "potion": 3]
show_msg("{event}")        // Event.hurt[amount: 5]
show_msg("{speeds}")       // [~0.1, 0.5]
```

- **Text inside shows its quotes,** so items can't run together.
- **A host's types show the same way,** by their Seal names.
- Text for a player, as "Gem, Key", is built by the script itself.

**Weighed.**
- Refusing them in braces, as the building session stops on now. Checking what a value holds while making a game is
  the most common reason to show one.
- A format of their own, as Python's or Rust's debug printing. Something new to learn, which can't be pasted back.

**Why this won.** One rule for every value: what's shown is how it's written.

**Tankun's words.** "Just like how floats say `~`?", then, asked "Should lists, records, `Dict`s and `one_of`s show in
braces exactly as they'd be written in Seal?", the owner chose: "??" (yes)

## D101. `be.Bool` reads `"true"` or `"false"`; other new conversions are refused

2026-11-24.

**Chosen.**
- **`be.Bool(text)` gives `true` for `"true"` and `false` for `"false"`,** as a `Bool` shows (Unio D153), and fails
  with `not_a_bool` on any other text, handled as `be.Whole`'s failure is: `music_on = be.Bool(line) ?? true`.
- **Every other conversion not already decided is refused,** as text into a list or a record, or a `Whole` into a
  `Bool`.

**Weighed.**
- Reading `"yes"`, `"1"` and the like as `true`. A guess about what the text meant.
- Reading any value back from the text D100 shows. Possible later as one feature for every type, if a game needs it.

**Why this won.** A save file can hold a setting as `true` or `false`, and nothing is guessed.

**Tankun's words.** Asked "Should Seal add `be.Bool` from text, and refuse every other new conversion?", the owner
chose: "??" (yes)

## D102. Bare `end` again, with an optional, checked `\\` note naming the block

2026-11-25.

**Chosen.** Every block closes with a bare `end`, replacing D76's named closers, as D20 had it. After `\\`, an `end`
can carry a note naming its block, which the language server writes when it closes a block:

```
proc on_hit[amount: Whole]
    for each enemy in enemies
        if amount > enemy.hp
            show_msg("{enemy.name} falls")
        else
            show_msg("{enemy.name} is hit")
        end \\ if
    end \\ for
end \\ proc on_hit
```

- **The note is optional,** and coloured like a comment (D78), so closers stay quiet and `end` is always the real one.
- **The note is checked:** naming any block but the one the `end` closes is refused, so it can't go stale.
- **It names what the block is, with its name when it has one:** `\\ if`, `\\ while`, `\\ for`, `\\ match`,
  `\\ otherwise`, `\\ proc heal`, `\\ record Enemy`, `\\ one_of Event`, `\\ fam.proc spawn`, a family member's own
  name as `\\ spawn.boss`, and `\\ comment old_scoring`.
- `\\` outside text marks only this note; inside text it's still an escaped backslash (D92).

**Weighed.**
- Named closers, required (D76). Every block's closer written out, coloured like code, as loud as the code.
- The name after `end` with no mark, optional, as `end proc on_hit`, as the design session first proposed, and argued
  for over several turns before coming back to Tankun's version. Coloured like code, and not marked as optional.
- The note after `//`. `//` would then be a free comment everywhere but after `end`, where it would be checked, so an
  ordinary comment there, as `end // done with enemies`, would be refused.

**Why this won.** Short closers by default, a full note when wanted that can never lie, and the note looks like what it
is: something for the reader.

**Tankun's words.** "Show `end` vs `end details`", has code, "But the comment is checked, though", "Why `//`?", "Why did
you drop `\\`?", then, as their answer, quoting their first message back, has code.

(Changed by D208: the language server writes the note only with the "Block notes" setting on, off by default.)

## D103. A type's setting can be a top-level name made from a plain number

2026-11-25.

**Chosen.** A type's setting, such as `len.max:` or `len:`, takes a whole number written there, or a name made at the
script's top level from a whole number written there, with no `mut`:

```
max_items = 10
bag: List<Text>[len.max: max_items] = []
slots: Array<Text>[len: max_items] = [all: ""]
```

A `mut` name, a name made from a calculation or a call, and a name made inside a procedure are refused, since their
value isn't known while loading. The wording comes with a later batch.

**Weighed.**
- Only a number written there, as the building session stops on now. A limit used in several places would be written
  several times, and changed in several.

**Why this won.** A name made once from a number and never changed is known while loading as surely as the number,
and one name for a limit changes in one place.

**Tankun's words.** Asked "should a type's setting accept a top-level, non-`mut` name made from a plain number, as in
`len.max: max_items`?", the owner chose: "yea"

## D104. A default is any value written out plainly, never a calculation or a call

2026-11-25.

**Chosen.** A `defaults` line (D42) can give any type of value, written out plainly, or a name made from one at the top
level with no `mut`, as D103 has it for a type's setting:

```
proc spawn[kind: Text, color: Color, loot: List<Text>]
    labels [color as color, loot as loot]
    defaults [color: Color.red, loot: []]
end
```

A calculation or a call, as `defaults [loot: make_loot()]`, is refused, with its wording in a later batch.

**Weighed.**
- Only numbers, `Bool`s and text, as the building session stops on now. A `one_of` case or an empty list is as plain a
  value as a number.
- Calculations and calls too. When they'd run, and whether a default could differ between calls, would need rules of
  their own.

**Why this won.** A default is the same every time, and anything that can be written out plainly is.

**Tankun's words.** Asked "Should a default be any value written out plainly, but never a calculation or a call?",
the owner chose: "yea"

## D105. `at pos` and `at offset` are refused when going through a `Dict`

2026-11-25.

**Chosen.** Going through a `Dict`, `at key` gives each key (D33), and `at pos` and `at offset` are refused, with `at
key` as the fix. A count for showing is kept with a `mut` name.

**Weighed.**
- Allowing them, since a `Dict` keeps the order its keys were added in (D32). A `Dict` is never reached by position,
  as `stock[pos: 2]`, so a position from the loop could be used for nothing.

**Why this won.** How something is gone through matches how it's reached.

**Tankun's words.** Asked "Should `at pos` and `at offset` be refused on a `Dict`?", the owner chose: "yea"

## D106. A statement's later lines are indented one level deeper than its first

2026-11-25.

**Chosen.** When a statement carries on inside an open bracket (D8), its later lines are indented one level, 4 spaces,
deeper than its first line, checked like all indentation, with the corrected line as the fix:

```
spawn_enemy(kind: "goblin", x: 10, y: 20,
    health: 30, speed: 2)
```

**Weighed.**
- Lining later lines up under the open bracket, as the standard's own example had it. Renaming what's before the
  bracket means moving every later line to keep it lined up.
- Leaving it unchecked, as now. Scripts would each look their own way.

**Why this won.** One rule, the same 4 spaces as a block's body, as Rust's and Python's standard formatters do.

**Tankun's words.** Asked "Should a statement's later lines be indented one level deeper than its first?", the owner
chose: "yea"

(Changed by D269 and D270: a closing bracket lines up with the line that opened it, and each bracket inside another is one
level deeper.)

## D107. Ranged numbers, and `abs`, `min`, `max` and `clamp`

2026-11-25.

**Chosen.**
- **A `Whole` or a `Float` can carry `min:` and `max:` as type settings,** as `gold: Whole[min: 0]`. They're hard
  limits: storing a value outside them stops the script with a failed check, and one Seal can see while loading is
  refused.
- **`min.clamp:` and `max.clamp:` pull a value back to the edge instead,** each time one is stored, as
  `hp: Whole[min.clamp: 0, max.clamp: 100]`, after which `hp = hp - 150` leaves `hp` at 0. Each edge chooses for
  itself, and either can be left off. Being type settings, they're numbers or top-level names made from one (D103).
- **`clamp(x, low:, high:)`** does the same to one value, for edges only known while running, as
  `hp = clamp(hp + heal, low: 0, high: max_hp)` when `max_hp` grows with level.
- **`abs(x)`, `min(a, b)` and `max(a, b)`** work on two `Whole`s or two `Float`s, never mixed (Unio D162). `abs` of the
  smallest `Whole` stops with the overflow check, as `-` does (Unio D142).

The wordings come with a later batch.

**Weighed.**
- `clamp` alone, as the design session first proposed. A limit fixed in the script would be repeated at every change,
  and nothing would catch a value going where it never should.
- `clamp(x, min:, max:)`, matching the ranged types, as the design session next proposed. Tankun: `len.max` already
  means going past is bad, and a clamp makes going past fine.
- `clamp(x, from:, to:)`, `range`'s labels, as first proposed. They read as moving from one to the other.
- `.loose` for a limit that pulls back, as Tankun first put it. It could read as not checked at all.
- `hp.clamp(…)` as a method. It reads as changing `hp`, the way `bag.add(…)` changes `bag`, while clamping usually
  happens to a value on its way somewhere.

**Why this won.** A hard limit and a pulled-back one are different promises, so they're written differently, and a
limit fixed in the script is written once, in the type.

**Tankun's words.** "yea. Maybe more types too? Since, I swear, they have some big ass money. `InfWhole`, `Deci`, and
stuff", "What's `clamp` for?", "What about `hp[min: 1, max: 100]`, not a realistic case, because these unlike clamps,
overflow is bad", "I meant those aswell", "Idk about that, I mean `len.max` is also treated as bad", "Or just
`max.loose`? Or something", "Why is it called `clamp`?", "Wait, why do we have `clamp()` still?", "Why not
`hp.clamp`?", "Does `from` and `to` make sensE?", "Why, again", "Why low & high", then, asked "Should Seal have ranged
types with `min:`/`max:` and `min.clamp:`/`max.clamp:`, `clamp(x, low:, high:)`, and `abs`, `min` and `max`?", the
owner chose: "yea"

## D108. `**` raises to a power

2026-11-25.

**Chosen.** `a ** b` raises `a` to the power `b`, binding tighter than `*` and `/`, as in maths, so `2 * x ** 2` is
`2 * (x ** 2)`. It's spaced as every operator is (D63).
- **`Whole ** Whole`** gives a `Whole`, stopping with the overflow check when it's too big; a negative power of a
  `Whole` is refused, since `2 ** -1` isn't whole.
- **`Float ** Float`** gives a `Float`, correctly rounded and checked as every float operation is (D18, D50).
- **The two don't mix,** as everywhere (Unio D162): `be.Float(n) ** 0.5`.

Its wordings come with a later batch.

**Weighed.**
- `^`, as school maths, calculators, Lua and Luau write it, which the design session recommended for Seal's users
  coming from Lua. In C, JavaScript, Python and Rust, `^` is something else (XOR).
- `pow(a, b)`, a procedure, as in C.

**Why this won.** Tankun's choice: `**` explains itself, and with Seal's spacing it's always written `x ** 2`.

**Tankun's words.** "Why not just `**`? We're not gonna allow `x**`, so it wouldn't look like a stroke", "It's self
explainatory, though?", then, asked "Should Seal write powers with `^`?", the owner chose: "No, use `**`"

## D109. `sin`, `cos`, `tan`, `asin`, `acos` and `atan2`, in radians, with `.degrees` versions, and `pi`

2026-11-25.

**Chosen.**
- **`sin`, `cos` and `tan` take a `Float` angle in radians;** `asin` and `acos` give one for a value from -1 to 1,
  stopping with a failed check outside it; `atan2(y:, x:)` gives the angle of the point `x`, `y`.
- **Each has a `.degrees` version,** a narrowing, taking or giving degrees, a full turn being 360:
  `sin.degrees(90.0)` is `1.0`, and `atan2.degrees(y: 1.0, x: 0.0)` is `90.0`.
- **`pi` is a built-in `Float`,** the one nearest π.
- **Each is correctly rounded and the same on every machine** (D50), checked against Ralph's floats.

```
dx = cos(angle) * speed
aim = atan2.degrees(y: target_y - y, x: target_x - x)
```

The wordings come with a later batch.

**Weighed.**
- Degrees as the plain form, with `.radians` versions. Friendlier at first, but every formula copied from a tutorial
  or another engine assumes radians and would quietly break.
- A label for the unit, as `sin(radians: a)` (D55). The first argument has no label by convention.

**Why this won.** Radians are what the maths and every other library use, and degrees, the human convention, are a
kind of the same operation.

**Tankun's words.** "So, default is radians?", "Wait a fucking minute, don't you have a script for that? Quote", then,
asked "Should Seal have `sin`, `cos`, `tan`, `asin`, `acos` and `atan2` in radians, `.degrees` versions of each, and
`pi`?", the owner chose: "yea"

(Changed by D113: the angle built-ins take `angle` units, and the `.degrees` versions go.)

## D110. Handlers live in a `group.handler`, reached with `::`, and a group can say which procedures it handles

2026-11-25.

**Chosen.** Following Cyborg D488, a member picked out of a named set is reached with `::`, while `.` keeps narrowings,
fields and `one_of` cases. Handlers, which are members of a set and not kinds of a word, move out of families:

```
group.handler level_failed
    handles [load_level, load_save]
    ::start_over
        case not_found
            instead 1
        case broken
            instead 1
    end
end

level = load_level("cave") ?? ::start_over
level = load_save("slot1") ?? level_failed::start_over
```

- **`group.handler name … end`** declares a handler group, "a handler kind of group", replacing D97's `fam.handler`.
  `fam` keeps one meaning: a word and its kinds, joined by `.`. Other named sets, if Seal gets them, would be
  `group.` too.
- **Members are declared as `::name`,** the mark they're reached with.
- **`handles [ … ]`,** an optional first line, lists the procedures the group is for. Right after a call to one of
  them, `::start_over` reaches into the groups that handle it, with `?? ::*give_up` for one that can jump, and
  `include ::start_over` in an `otherwise` block. If two such groups both have that member, the short form is refused
  there.
- **The full form, `level_failed::start_over`, works anywhere,** including for a group with no `handles` line.

The wordings come with a later batch.

**Weighed.**
- `level_failed.start_over`, as D97 and Unio have it. Tankun: a narrowing goes into the word to make a different kind
  of it, while a handler group's member goes to the right, a different thing, which Cyborg D488 settled.
- No group in front, as `?? start_over`. Two groups could each have one, and it would read like a fallback value.
- A group named after its procedure, as `load_level::start_over`, as the design session proposed. One spelling would
  mean two things, which nothing else in Seal does (D71).
- `handlers level_failed`, as the design session proposed. `group.handler` mirrors `fam.proc` and extends to other
  named sets.
- `kit`, `set`, `space`, `bundle` or `pack` in place of `group`. `group` is plain English and collides with nothing
  planned.

**Why this won.** Each mark means one thing: `.` goes into a word, `::` reaches into a named set, and a call's own
procedure says which set a short `::` name means.

**Tankun's words.** "Before that. I think the diff between `fam.proc` and `fam.handler` is weird. Well, look.
proc fam could make `println.stored`, while handler fam could make `level_failed.start_over`.
it can't really make a more specific `start_over`, rather just reaching into `level_failed` like a path, or some shit",
"Cyborg has this too, and since its fam model is what I want it to be. You should msg Cyborg dclaude about this, and
that I will be dealing with it there for a bit", "Why not just no mark>", "Then, you should probably shorten it to
`level::start_over`", "Or have a way to tie handler groups to proc? So, you could say shit like `::start_over` because
of the left", "Ohhh, Idk about name being like that. Since, we usually don't do that, right?", "Can we write
::start_over inside too? just feel like it", "Woah, `fam`? Maybe we should use another name? Or would we just make
`fam` very diverse", "What about `group.`?", "Any other names for group?", then, asked "Should handler groups be
`group.handler level_failed`, with `handles [ … ]`, members declared as `::start_over`, and `::start_over` usable after
a handled procedure's call?", the owner chose: "yea"

(Changed by D179: the short form and a member's declaration are written `_::start_over`; a bare `::` is refused.)

## D111. Units, as Cyborg's, as an optional layer

2026-11-25.

**Chosen.** Seal takes Cyborg's units, replacing D55's "no units", with three differences:
- **Nothing is ever required to carry a unit,** unlike Cyborg's sizes (Cyborg D101). Plain `Whole`s and `Float`s work
  as before, and a host or script that never uses units pays nothing for them. A door can still say its unit through a
  label, as `wait(seconds: 2)`.
- **Where something does take a unit, a plain number is refused,** with the unit added as the fix: if a host's `wait`
  takes a time, `wait(2)` is refused and `wait(2 time::secs)` passes.
- **Inside its group, a unit has its short name,** as `time::secs` and `time::ms`, since the group already says what
  it measures. Unit groups are reached with `::` (D110, Cyborg D488).

```
wait(2 time::secs)
wait(500 time::ms)
x = x + speed * dt         // pixels per second times seconds: pixels
```

Everything else follows Cyborg's decisions: a unit as part of a number's type, units of one measure combining and
converting by themselves, derived units, angles, points and spans, prefixes and showing a unit, and Cyborg's open
questions stay open for Seal too. Seal's own list of units, likely time, angles and screen units, and how the angle
built-ins (D109) take them, come next.

**Weighed.**
- No units, with labels saying them (D55). A label pins one unit, and nothing catches a bare number carried to the
  wrong place.
- Cyborg's units in full, sizes included. As Tankun pointed out, nobody has to learn all of them, and a scripting
  language shouldn't require them anywhere.
- Waiting until NginSeal showed which unit bugs people hit, as the design session first recommended.

**Why this won.** Units catch the classic game bugs before a script runs: seconds against milliseconds, degrees
against radians, and movement that forgot the frame time. Optional, they cost only the people who use them, and the
refusals teach the rule where it matters. Tankun called it a bigger pitch than speed and safety, with the learning
curve as the trade-off.

**Tankun's words.** "What the fuck would happen if we add full Cyborg units (and bro, as the rule says, I swear
there's a rule. Don't read their fucking docs, and just ask the main/design session of it)", "You don't have to learn
all of full units, though", "How does our `wait` name?", has code, "So, you could do `wait(2)`?", "What does units even
give?", "Wait a fucking minute, that's a big pitch, even bigger than speed & safety, I think. So, summing up all of
that? Ohhhhhhh", "So, maybe the learning curve is very much the tradeoff?", then, asked "Should Seal take Cyborg's
units as an optional layer, with short unit names inside their groups, replacing D55?", the owner chose: "yea. Btw, if
Seal ever has a JIT or learning host. It would be NginJIT, NginLearn"

(Changed by D112: a unit is written bare after its number, as `2 secs`.)

(Changed by D120: units of one group convert by themselves when exact, and `per` writes a rate anywhere, where Cyborg does otherwise.)

## D112. A unit is written bare after its number; its group only settles a clash

2026-11-25.

**Chosen.** A unit is written right after its number with no group, replacing D111's `time::secs`:

```
wait(2 secs)
wait(500 ms)
turn(90 degs)
```

- **The group is written only to settle a clash,** as `health::points` beside `score::points`, when two groups have a
  unit of the same name. Seal's own units never clash.
- **A unit only ever stands right after a number or in a type,** as `Float[unit: secs]`, never where a name goes, so a
  name can still be `secs`, as a label like `by:` takes no word away.
- **Handlers keep their `::`** (D110): a handler stands after `??`, where a value can too, so `?? ::start_over` needs
  its mark, while nothing but a unit can follow a number.

**Weighed.**
- The group every time, as `2 time::secs` (D111). Tankun: "I would fucking like units if it didn't need to summon the
  entire fucking location".
- No units, with labels only, as `wait(sec: 2)`, which Tankun asked about. A label checks the call, not a value carried
  there, and D111 already lets a host use labels.

**Why this won.** As short as Tankun's own first sketch, `wait(2 secs)`, with nothing left unclear.

**Tankun's words.** ""the host or the game"?", "What if required?", "So, required?", "or just no units, and just
labels? `wait(sec: )`", "I would fucking like units if it didn't need to summon the entire fucking location", "Then,
what about handler?", then, asked "Should units be written bare after their number, as `2 secs`, with `group::` only
to settle a clash?", the owner chose: "yea"

## D113. Seal's unit groups: `time`, `angle` and `distance`

2026-11-25.

**Chosen.**

| Group | Units |
|---|---|
| `time` | `ms`, `secs`, `mins`, `frames` |
| `angle` | `degs`, `rads`, `turns` |
| `distance` | `px`, `tiles` |

- **A group is named after what its units measure,** so units in one group convert into each other and refuse other
  groups.
- **A unit's name is the short form people already write,** as "500ms" and "16px", and `secs`, `mins`, `degs` and
  `rads` rather than cryptic symbols.
- **`frames` and `tiles` have no fixed size,** so they convert only through a rate, as `16.0 px per tiles`, or a
  frame's measured time in `secs per frames`, which can change while running.
- **The angle built-ins take an angle,** as `sin(90 degs)` and `sin(1.5 rads)`, replacing D109's `.degrees` versions.
  A plain `Float` still means radians, for formulas from elsewhere. `asin`, `acos` and `atan2` give `rads`.
- Other units, as money, metres or a game's own currencies, a script or host declares as a group of its own.

**Weighed.**
- `screen` for `px` and `tiles`, as the design session first named it. It names a place, not a measure, and tiles
  belong to the game world.
- `dist`, as Tankun asked. A group is only written to settle a clash (D112), so a short name saves nothing, and `time`
  and `angle` are full words.
- Frame and tile sizes set by the host, fixed while a script runs. A real frame's length varies, and a game can change
  its tile size.

**Why this won.** Time, angles and distances are what games measure, and the names are what people already type.

**Tankun's words.** "Why those names?", "No, i meant the group name", "What about` dist`?", then, asked "Should Seal
start with `time`, `angle` and `distance` as its built-in unit groups, with `frames` and `tiles` converting only
through rates, and the angle built-ins taking angle units in place of `.degrees`?", the owner chose: "yea"

(Changed by D134: `asin`, `acos` and `atan2` give `rads` only when given values with units.)

## D114. `lerp(a, to: b, by: t)`

2026-11-25.

**Chosen.** `lerp(a, to: b, by: t)` gives the `Float` part of the way from `a` to `b`: `a` when `t` is `0.0`, `b` when
it's `1.0`, and past either end when `t` is outside 0 to 1, as in every engine, with `clamp` for when that isn't
wanted.

```
x = lerp(x, to: target_x, by: ~0.1)       // 10% closer each frame
```

- **`a` and `b` are `Float`s of one unit group, or both plain,** and the result has their unit (D111); `t` is a plain
  `Float`.
- **It's correctly rounded** and the same on every machine (D50).
- The name is short for "linear interpolation", the word Unity, Godot, Roblox and most game tutorials use.

**Weighed.**
- A plainer name, as `blend` or GLSL's `mix`. `lerp` is the word people search for.

**Why this won.** After `clamp`, it's the maths call games use most: smooth cameras, fades and sliding bars.

**Tankun's words.** "`0.1` what" (the design session's first example wrote `0.1` without its `~`), then, asked "Should
Seal have `lerp(a, to: b, by: t)`?", the owner chose: "yea"

## D115. `HugeWhole`, a whole number of any size

2026-11-25.

**Chosen.** `HugeWhole` holds a whole number of any size, exactly, limited only by the script's memory cap (D14):

```
mut cookies: HugeWhole = 0
cookies = cookies + clicks          // clicks: a Whole
best = be.Whole(cookies) ?? 0
```

- **It works as `Whole` does:** `+`, `-`, `*`, `**`, `div`, `rem`, comparisons, braces, units and ranged types. It
  never overflows.
- **A `Whole` becomes a `HugeWhole` by itself,** since every `Whole` fits exactly, under the rule Seal already follows
  where nothing can be lost (D73, D75, D111).
- **A `HugeWhole` becomes a `Whole` only through `be.Whole`,** failing with `too_big` when it doesn't fit.
- **A `HugeWhole` and a `Float` don't mix quietly,** as `Whole` and `Float` don't (Unio D162).
- **A number written too big for a `Whole`** is a `HugeWhole` where one is wanted, and refused elsewhere.
- It's slower than `Whole`, as every number with no size limit is, so `Whole` stays the default.

**Weighed.**
- `InfWhole`, Tankun's first name. It can't hold infinity, and "inf" means infinity for floats, which Seal refuses
  (Unio D177).
- `BigWhole`, as JavaScript's `BigInt`. Tankun: "Though, Whole is already big".
- `Whole.unlimited` or `Whole.big`, a narrowing. Long, or reading like another rounding of `be.Whole`, as
  `be.Whole.floor` is, once converting is written.
- Converting `Whole` to `HugeWhole` by hand, as the design session first wrote it.

**Why this won.** Idle and clicker games outgrow a `Whole`'s nine quintillion, and `HugeWhole` says it's the same kind
of number, only far larger.

**Tankun's words.** "Though, Whole is already big", "That's long as fuck", "`HugeWhole`?", "Converting clicks?",
"Doesn't Seal already auto convert for obv?", then, asked "Should Seal have `HugeWhole`, a whole number with no size
limit, with a `Whole` turning into one by itself and the other way written out?", the owner chose: "yea"

## D116. `Decimal`, as IEEE decimal128, and `HugeDecimal`, exact at any size

2026-11-25.

**Chosen.** Two decimal types, mirroring `Whole` and `HugeWhole`:

| | Fixed size | No size limit |
|---|---|---|
| Whole numbers | `Whole` | `HugeWhole` (D115) |
| Decimals | `Decimal` | `HugeDecimal` |

- **`Decimal` is IEEE 754's decimal128:** it counts in tens, so `0.1` is exactly 0.1, and it holds 34 significant
  digits. Past them it rounds, to the nearest with ties to even, and a rounded value shows `~`, as a `Float` does
  (Unio D155); `/` rounds the same way, so `10.0 / 3` gives `~3.333…`. It's checked as a `Float` is (D18).
- **`HugeDecimal` is exact at any size:** `+`, `-` and `*` never round, and `/` gives the exact answer or stops, as
  `/` on a `Whole` does (Unio D70).
- **Where it always fits, a number becomes the bigger type by itself:** a `Whole` into either, a `HugeWhole` into a
  `HugeDecimal`, and a `Decimal` into a `HugeDecimal`, as D115 has it. Every other way is written with `be.` and can
  fail. A `Float` mixes quietly with none of them.
- **A number written with a point is a `Decimal` or `HugeDecimal` where one is wanted,** exactly as written.

```
mut gold: Decimal = 0.0
price: Decimal = 4.99
gold = gold + price * 3          // 14.97, exactly
```

**Weighed.**
- One decimal type with no size limit, as the design session recommended. Exact always, but slower for the everyday
  case, and IEEE's decimal128 is a standard.
- `Deci` for the name, as Tankun first said. "Deci" is the metric prefix for a tenth, which would read oddly beside
  units (D111).

**Why this won.** Money and anything counted in tenths and hundredths is exact, with a fast standard type for the
everyday and an unlimited one for idle games' huge sums, in the same pattern as whole numbers.

**Tankun's words.** "What is it in IEEE?", "IEEE decimal128, and `HugeDecimal`?" (in answer to a single unlimited
`Decimal`), then, asked "Should Seal have `Decimal` as IEEE decimal128 and `HugeDecimal` as an exact decimal of any
size?", the owner chose: "yea, what about rational?"

(Changed by D124: a `Decimal` never shows `~`.)

## D117. No rational type, for now

2026-11-25.

**Chosen.** Seal has no exact fraction type, as `1/3` kept as a top and a bottom number. It can come if a real game
needs one.

**Weighed.**
- A rational type, as Lisp, Julia and Python's `Fraction` have. Thirds stay exact through any number of steps, which
  rhythm games' triplets, exact odds and fair splits can use. But its numbers grow with every step of a long sum, so a
  long-running game can slow down without anyone seeing why, and players are shown decimals anyway.

**Why this won.** Whole numbers counted in small ticks, as 480 to a beat, and `Decimal` cover the cases games meet,
with the four number types already decided (D115, D116).

**Tankun's words.** "WHat would it be for?", then, asked "Should Seal leave out a rational type for now?", the owner
chose: "yea"

## D118. `{newln}` and `{tab}` give a line break and a tab in text

2026-11-25.

**Chosen.** `newln` and `tab` are built-in names that braces fill in with a line break and a tab character:

```
show_msg("Game over{newln}Score: {score}")
help = "Keys:{newln}{tab}WASD to move"
```

They're built-ins, so no name can be `newln` or `tab` (D71). Staying on a line stays the host's narrowing, as the test
host's `show_msg.same_line`, since it's an instruction to a door, not a character in the text.

**Weighed.**
- `{new_line}`, as the design session first named it. `newln` is short, and reads like `println`.
- `{sameln}` in place of `.same_line`, as Tankun asked, now that text is filled in everywhere (D75). It would be the one
  brace that isn't a character: an instruction inside a text that could be stored, put mid-text, or reach a door whose
  host shows text its own way (D11).
- Text running over several lines, its line breaks counting. The following lines' indentation would be in the text
  too.
- `\n` and `\t`, which D92 refuses: codes to remember, where Unio D30 has a plain word replace them.

**Why this won.** Braces already fill in text, and a word says what it gives.

**Tankun's words.** has code, "`.same_line` is what I mean. It's just that `same_line` was before eveyrthing became
fmr", then, asked "Should `{newln}` and `{tab}` give a line break and a tab inside text, with `.same_line` staying the
host's narrowing?", the owner chose: "yea"

## D119. A number written beside a `Decimal` or `HugeWhole` takes that type

2026-11-25.

**Chosen.** Where D115 and D116 say a written number takes the type "where one is wanted", the other side of an
operator counts: in `gold + 0.5`, `price * 1.1` and `gold > 0.5`, with `gold` a `Decimal`, each `0.5` and `1.1` is a
`Decimal`, exactly as written, and a whole number too big for a `Whole` beside a `HugeWhole` is a `HugeWhole`.

**Weighed.**
- Only names, fields and parameters wanting a type. `gold + 0.5` would then be a `Decimal` and a `Float`, which never
  mix, and every money sum would need `be.Decimal(…)` around plain numbers.

**Why this won.** It's what "wanted" was always meant to cover.

**Tankun's words.** Asked "Should a number written next to a `Decimal` or `HugeWhole` take that type from it?", Tankun
answered: "Sherlock, what the fuck is it supposed to be?", then: "No, I fucking mean your fucking question", meaning
the answer was plainly yes.

## D120. Units convert by themselves when exact, and `per` writes a rate anywhere

2026-11-25.

**Chosen.** Where D111 said to follow Cyborg, Seal's own rules replace it on two points, after Cyborg's design session
showed that Cyborg works otherwise:
- **Units of one group combine and convert by themselves when the result is exact.** `2 secs + 500 ms` is `2500 ms`,
  in the finer unit, so a `Whole` stays exact; a value goes where another unit of its group is wanted when it converts
  exactly, as `2500 ms` where `secs` in a `Float` are wanted, giving `2.5`. A conversion that can't be exact is refused,
  with the fix saying how to round. This is Seal's rule wherever nothing can be lost (D73, D115).
- **`per` writes a rate right where it's used,** in a value or a type, as `120.0 px per secs` or `16 px per tiles`,
  with nothing declared. Multiplying and dividing work the units out, so `speed * dt`, with `dt` in `secs`, gives
  `px`, and a result is refused where its units don't fit.

```
wait(2 secs + 500 ms)        // waits 2.5 seconds
speed = 120.0 px per secs
x = x + speed * dt           // px
```

**Weighed.**
- Cyborg's way: `2 seconds + 500 ms` refused until one is converted with `as` (Cyborg D100, D255), and every derived
  unit declared with a name before use (Cyborg D242). The design session had described D111 to Tankun as converting
  by itself, which was its own assumption, not Cyborg's rule.

**Why this won.** For a script, writing the units as you think them, and letting Seal check and convert, is the point
of having them.

Whether Seal has Cyborg's points and spans is decided separately.

**Tankun's words.** "What", then, shown the three rules again, as converting by itself, `per` anywhere, and no points
and spans for now, and asked "Should Seal's units work this way?", the owner chose: "yes, but no to 3"

## D121. A unit is a span unless it's marked a point with `.point`

2026-11-25.

**Chosen.** Seal has points and spans, lighter than Cyborg's: a value with a unit is an amount, a span, unless its
unit is narrowed with `.point`, "a point kind of" that unit, counted from a fixed place:

```
x: Float[unit: px.point] = 100.0     // a place on screen
step = 5.0 px                        // an amount
x = x + step                         // place + amount = place
gap = enemy_x - x                    // place - place = amount
started: Float[unit: secs.point] = now()
```

- **A point plus or minus a span is a point; a point minus a point is a span; two points added are refused,** the
  classic slip of adding one position to another.
- **Code that never writes `.point` never meets it:** `3 secs` and `5 px` are spans, as people think of them.
- With a group written, it's `distance::px.point` (Cyborg D488: `.` goes into the unit, `::` reaches into the group).

**Weighed.**
- No points and spans, as the design session proposed for now. Tankun chose to have them.
- Cyborg's way, where every value of a split family says `.point` or `.span` (Cyborg D249, D254). Heavy for a script.
- `.at`, `.place`, `.pos` or `.moment` for the name. Each fits space or time but not both, or clashes with `at` in
  `for each … at pos`; "a point on the map" and "a point in time" both read right.

**Why this won.** It catches adding two places together, and costs nothing to anyone who doesn't use it.

**Tankun's words.** "yes, but no to 3" (quoted in D120), "Is it narrowing?", "Why `point` name?", then, asked "Should
units be spans by default, with points marked `.point` and following those three rules?", the owner chose: "yea"

(A slip in the example: `x: Float[unit: px.point] = 100.0` puts a plain number where a unit goes, which D111
refuses. It should read `= 100.0 px.point`, as the building session pointed out.)

## D122. `in` measures a value in a unit, giving its plain number

2026-11-25.

**Chosen.** `value in unit` measures a value in one of its group's units and gives the plain number, with no unit:

```
total = 2 secs + 500 ms
total in secs            // 2.5
total in ms              // 2500
show_msg("{total in secs} seconds")
```

- **This is measuring,** the docs' name for it: the amount doesn't change, only the number it's read as. A
  conversion, `be.`, changes what kind of value something is, and can round or fail.
- **Only a unit of the value's own group measures it:** `total in px` is refused.
- **The result is a `Whole` when the count is whole, and a `Float` otherwise,** as `total in mins` is `~0.0416…`.

**Weighed.**
- A fact, `total.secs`, as the design session first proposed. Tankun: a fact such as `xs.len` just says what a value
  has, while this picks a unit and translates into it, which is an operation.
- `as`, as Cyborg converts units (Cyborg D255). In Seal `as` already renames, in `labels [amount as by]`.
- Dividing by one unit, `total / 1 secs`, which D120 already allows: cryptic for a script.
- "Translation" for the name. Seal already has the Unio translator (D19).

**Why this won.** "Total in seconds" is how it's said aloud.

**Tankun's words.** "Is it a narrowing? Or conversion?", "So, it's a meth?", "Why fact name", "Why `.`?", "Is it
really?  Idk, man", "What does `total.secs` do", "What is `mins`", "Feels more like a conversion? Or a translation
(because conversion might mean from computer type to another). Why? `xs.len` just says the length. This? It fucking
says the unit, and also can become another unit.", "So, first of all, what should we call it? Translation?", "Diff
between conversion?", "yex" (to measuring), then, asked "should measuring be written `total in secs`, giving the plain
number?", the owner chose: "yea"

(Changed by D148: measuring is written `to`, as `total to secs`.)

## D123. A script declares its own units with `group.unit`

2026-11-25.

**Chosen.** A unit group is a named set (D110), declared as Cyborg declares its unit families (Cyborg D109), in Seal's
form:

```
group.unit money
    ::cents base
    ::dollars = 100 cents
end

price = 3 dollars + 50 cents      // 350 cents
show_msg("{price in dollars}")    // 3.5
```

- **Members are written `::name`,** as a handler group's are (D110), and reached as `money::cents` only to settle a
  clash (D112).
- **Exactly one member is marked `base`,** Cyborg's mark; each other is defined as so many of an earlier member, so
  conversions between them are exact. An inexact ratio is written with `~`.
- `.point` works on these units as on Seal's own (D121).

**Weighed.**
- The base as the member with no `=`, as the design session first wrote it. Cyborg's `base` shows it at a glance.
- Cyborg's `fam.unit` and members in full, as `money::cents`. Seal keeps `fam` for a word and its kinds (D110).

**Why this won.** Cyborg's design, in the shape Seal gives every named set.

**Tankun's words.** "You saw Cyborg's already, right?", then, asked "Should a script declare its own units with
`group.unit`, members as `::name`, the base marked `base`, and the others defined from it?", the owner chose: "yea"

(Changed by D179: members are declared `_::cents base`.)

## D124. A `Decimal` never shows `~`

2026-11-25.

**Chosen.** A `Decimal` shows exactly the digits it holds, with no `~`, replacing D116's `~` on a rounded `Decimal`.
`~` keeps its one meaning (Unio D155): what's shown isn't exactly what's stored, which a `Float` can be and a
`Decimal`, counting in tens, never is. A `Decimal` still rounds past 34 digits and on `/`, as D116 says; the result is
exactly what it shows, as `7 div.floor 2` is exactly `3`.

**Weighed.**
- A `~` on any `Decimal` that came from a rounded calculation, as D116 had it. The value would carry a hidden mark
  through every later sum, raising whether `~3.33… * 0` shows `~0` and whether the mark counts in `==`, as the
  building session asked.

**Why this won.** A `~` there would warn about a difference that isn't there.

**Tankun's words.** "Why?", then, asked "Should a `Decimal` never show `~`, since it always shows exactly what it
holds?", the owner chose: "yea"

## D125. A `Decimal` keeps its trailing zeros when shown

2026-11-25.

**Chosen.** A `Decimal` is shown with the decimal places IEEE 754 decimal128 keeps for it, so places carry through a
sum: `1.50 + 1.50` shows `3.00`, and `4.99 + 0.01` shows `5.00`. `==` and the other comparisons compare amounts, so
`3.00 == 3.0` is true, and `places:` (D94) still shows a fixed number of digits when that's wanted.

**Weighed.**
- The shortest form, `3.0`, as a `Float` shows. Money would lose its cents, needing `places: 2` at every price shown.

**Why this won.** It's what decimal128 does by design, as Python's `Decimal` does, and it's what money wants.

**Tankun's words.** Asked "Should a `Decimal` keep its trailing zeros when shown, as IEEE decimal128 does?", the owner
chose: "yea"

## D126. Converting between the number types

2026-11-25.

**Chosen.** Every conversion that isn't automatic (D115, D116) is written with `be.`:

```
be.Whole(huge)               // HugeWhole → Whole: fails too_big
be.Whole.floor(price)        // Decimal → Whole: says how to round
be.Decimal(big_decimal)      // HugeDecimal → Decimal: 34 digits
be.Float(price)              // a decimal → the nearest Float
be.Decimal.shown(speed)      // Float → Decimal: 0.1
be.Decimal.nearest(speed)    // Float → Decimal: 0.1000…0555…
be.HugeWhole("1000000000000000000000")
```

- **Into a `Whole` or `HugeWhole` from a `Decimal` or `HugeDecimal`,** the rounding is said with `.floor`, `.trunc`,
  `.ceil`, `.nearest` or `.nearest.even`, as from a `Float` (D178 through D22), and a result that doesn't fit fails
  with `too_big`, as `be.Whole` on a `HugeWhole` does.
- **Into a `Decimal` from a `HugeDecimal`,** to the nearest 34 digits, ties to even.
- **Into a `Float` from a decimal,** to the nearest `Float`, shown with `~` when inexact (Unio D155).
- **Into a `Decimal` from a `Float`, the program says which:** `be.Decimal.shown` takes the number the `Float` shows,
  so `~0.1` gives exactly `0.1`; `be.Decimal.nearest` takes the nearest `Decimal` to the value the `Float` holds. A
  bare `be.Decimal` on a `Float` is refused, as a bare `be.Whole` is (D178).
- **From text,** `be.HugeWhole`, `be.Decimal` and `be.HugeDecimal` read a number as `be.Whole` does, failing with
  `not_a_number`. D101's refusal of new conversions came before these types.

The wordings come with a later batch.

**Weighed.**
- A bare `be.Decimal` on a `Float`, taking the number it shows, as the design session first wrote it. Tankun asked why
  it was bare: there are two sensible answers, which is D178's reason for making the program say.

**Why this won.** Each conversion either can't lose anything, or says how it rounds or fails.

**Tankun's words.** "Why is it `be.Decimal(speed)` bare?", "Have you made this mistake before, and is recorded?",
then, asked "should `Float` into `Decimal` be written `be.Decimal.shown` or `be.Decimal.nearest`, with a bare
`be.Decimal` on a `Float` refused, and the rest of the conversions as listed?", the owner chose: "yea"

## D127. Which operations `HugeWhole`, `Decimal` and `HugeDecimal` take

2026-11-25.

**Chosen.**

| | `HugeWhole` | `Decimal` | `HugeDecimal` |
|---|---|---|---|
| `+`, `-`, `*`, comparisons | yes | yes | yes, exact |
| `/` | exact or stops, as on a `Whole` (Unio D70) | rounds to 34 digits (D116) | exact or stops (D116) |
| `div.floor`, `div.trunc`, `rem` | as on a `Whole` | a whole-valued `Decimal` and what's left over | the same, exact |
| `**` | whole powers, as on a `Whole` | whole powers, rounding past 34 digits | whole powers, exact |
| `abs`, `min`, `max`, `clamp` | yes | yes | yes |
| `sqrt` | no | correctly rounded | the exact root, or stops |
| `lerp` | no | yes | no |
| `sin` and the other angle built-ins | no | no | no |

- **`div` and `rem` on decimals** split money exactly: 10.00 three ways is `3.33` each, with `0.01` left over.
- **`sqrt` on a `HugeDecimal` gives the exact root or stops,** as `/` does: √2.25 is `1.5`, and √2 stops. Where Seal
  sees it while loading, as `sqrt` of a written `2.0`, it's refused then. Converting to a `Decimal` first gives a
  rounded root.
- Angles stay on `Float`.

**Weighed.**
- No `sqrt` on a `HugeDecimal`, as the design session first proposed. `/` already answers the same problem with
  exact-or-stop, which is Seal's usual way where no exact answer of the type exists (Unio D70, D185; D18).

**Why this won.** Each type keeps its promise: a `Decimal` rounds at 34 digits, and a huge one is exact or stops.

**Tankun's words.** "Why `.nearest` and `.shown`? First", "Why no squirting on Huge D", "Do we usually do that?",
then, asked "Should the new number types take the operations in the table, with `sqrt` on a `HugeDecimal` exact or
stopping?", the owner chose: "yea"

## D128. A ranged number is its type plus a check, wherever a value lands

2026-11-25.

**Chosen.** `Whole[min: 0]` is a `Whole` with a check, not a type of its own: a plain `Whole` goes into it freely and is
checked, or pulled back with `.clamp`, as it lands, and a ranged `Whole` goes anywhere a `Whole` does with nothing to do.
A value lands wherever it's stored: a name, a field, a list item, a parameter and a procedure's `return`:

```
proc set_volume[v: Whole[min: 0, max: 100]]
set_volume(150)            // refused while loading
set_volume(level + 60)     // checked when it runs
```

So a parameter typed `Whole[min.clamp: 0, max.clamp: 100]` pulls an argument of `150` back to `100`, and a `return`
outside a ranged result type stops the script.

**Weighed.**
- A separate type, needing conversion each way. Every plain number going into a ranged name would need `be.`.
- Checking names only. A parameter or a result would let a value past its limit unseen.

**Why this won.** The limit holds wherever the type is written, with nothing more to write.

**Tankun's words.** Asked "Should a ranged number be its type plus a check, applied everywhere a value lands,
parameters and `return`s included?", the owner chose: "yea"

## D129. `fail` in a handler is a jump; `handles` names anything that can fail; `newln` only in braces

2026-11-25.

**Chosen.**
- **A `fail` inside a handler's case counts as a jump,** needing the `*` where the handler is used, since it leaves
  the procedure as `return` and `break` do (Unio D42, which left it open).
- **`handles [ … ]` can name any procedure that can fail:** the script's own, a narrowed one as `spawn.boss`, a door
  of the host's, or a built-in as `be.Whole`.
- **`newln` and `tab` exist only inside braces** (D118). The text holding just a line break is `"{newln}"`, as in
  `save_text.split(by: "{newln}")`; they're not values of their own outside text.

**Weighed.**
- `newln` and `tab` as plain `Text` values too, usable outside braces, as the design session first proposed. Two ways
  to write the same thing, where `"{newln}"` already works.
- A text running over several lines, as Tankun asked about. Refused, as D118 weighed: the next lines' indentation
  would be in the text.

**Why this won.** Each follows what's already decided: a jump is anything leaving the procedure, a failing procedure is
a failing procedure wherever it comes from, and braces are how text gets a line break.

**Tankun's words.** "Should it be `{newln}` outside too?", has code, then, asked "Should all three work that way?", the
owner chose: "yea"

## D130. A handler's arguments, and a fallback after `??`, are worked out only when the call fails

2026-11-25.

**Chosen.** What deals with a failure is worked out only when there's a failure to deal with:

```
a = load_level("cave") ?? default_level()
b = load_level("cave") ?? ::start_at(roll_dice())
```

- **A fallback after `??`,** as `default_level()`, runs only when the call fails.
- **A handler's arguments,** as `roll_dice()`, are worked out only when the call fails, right before the handler's
  cases run. This is how Seal reads Unio D44's "at the call, before the cases run".
- When the call succeeds, neither runs, so nothing they do happens: no message shown, no dice rolled, no door called.

**Weighed.**
- Working the arguments out before the call, as D44's words could also be read. A dice roll or a message would happen
  on every successful call, for a handler that's never used, and could change the game.

**Why this won.** A fallback is there for when things go wrong, so it shouldn't do anything when nothing went wrong.

**Tankun's words.** Asked "Should a handler's arguments, and any fallback after `??`, be worked out only when the call
fails?", the owner chose: "yea"

## D131. A handler's cases may go unused at a call; an `otherwise` block's own cases may not

2026-11-25.

**Chosen.** A handler is shared across calls, so a case for a failure one call can't give is there for the others:

```
group.handler level_failed
    handles [load_level, load_save]
    ::start_over
        case not_found
            instead 1
        case broken
            instead 1
    end
end

level = load_level("cave") ?? ::start_over
slot = load_save("slot1") ?? ::start_over
```

With `load_level` failing with `not_found` or `broken`, and `load_save` only with `not_found`, both uses are allowed;
after `load_save`, `case broken` simply never runs.

- **A handler must still cover every failure the call can give** (Unio D40, D42), wherever it's used: after `??`, or
  brought into an `otherwise` block with `include` (Unio D43).
- **Its cases for failures the call can't give are allowed there,** and never run.
- **A case written straight into an `otherwise` block for a failure its call can't give is still refused,** as Unio
  D40 has it: it was written for that one call, so it's a mistake, or left over from a failure the procedure no longer
  has.
- `include` keeps its name (Unio D43, D97).

**Weighed.**
- Refusing a handler with cases the call can't give, as the building session built it, reading Unio D42's "as if its
  cases were written at the call" strictly. One handler would only fit calls that fail in exactly the same ways, and
  D110's own `handles [load_level, load_save]` would break as soon as the two failed differently.

**Why this won.** A handler is written once to be reused, and an unused case after one call is still in use after
another; a case written for one call has no such reason.

**Tankun's words.** "what", "What about `otherwise`?", "Is it `include` or `incl`", then, asked "allow a handler's
extra cases to go unused, and keep `otherwise`'s own cases strict?", the owner chose: "Yes, and don't change `incl`"

(Changed by D145: `include` is written `incl`.)

## D132. `**` follows maths order: chains from the right, and `-2 ** 2` is `-(2 ** 2)`

2026-11-25.

**Chosen.** `**` takes its order from maths, as D108 already said of `*` and `/`, so nothing about it needs brackets:

```
a = 2 ** 3 ** 2        // 2 ** (3 ** 2), 512
b = -2 ** 2            // -(2 ** 2), -4
c = (-2) ** 2          // 4
d = 2 ** -1            // the - negates the 1 (refused for a Whole, D108)
```

- **A chain of `**` groups from the right,** as maths writes powers.
- **`**` comes before a negating `-`,** so `-x ** 2` is `-(x ** 2)`, as maths reads −x². Seal's order, from first to
  last, is `**`, then a negating `-`, then `*` and `/`, as Unio D72 lists the rest.
- A `-` after `**` negates what follows it.

**Weighed.**
- Refusing a negating `-` right before `**`, with `(-2) ** 2` and `-(2 ** 2)` as fixes, as JavaScript refuses it and
  as the design session recommended, since tools disagree: Python, Lua, Luau and Ruby give -4, while the Mac's `bc`
  gives 4. Tankun: powers are maths' domain, so maths' reading is the one a formula means.
- A rule that brackets are required wherever a fixed list of languages and a calculator disagree, as the design
  session proposed on the way. Tankun asked how the design session knew where Seal's users come from; it didn't.
- In passing: Unio D72's "Why" said that where maths has an order "everyone already knows it". That was the design
  session's wording, not Tankun's, and it overclaims, as Tankun pointed out. The order holds because a formula copied
  from maths, a tutorial, Python or Lua then means the same in Seal.

**Why this won.** `**` only appears in maths formulas, and a formula is written by maths' rules, which the languages
Seal's scripts are most often copied from already follow.

**Tankun's words.** "Well, what's the rule", "Wait, `-2 ** 2` doesn't mean negative 2 pow 2?", "Wait, what? Who the
fuck said "everyone already knows it". That's like saying "When C++ has a feature, every programmer knows it"", "What
the fuck? JS refuses that? That's so fucking illegal", "That's insane, is it the same JS?", "So, should we use a new
rule for precedence?", "How do you know?", "No, I meant the people", "Or just fuck it, and use math's?", "`-2 ** 2`
gives -2 x 2 x 2. So -4?", "No, it's just that I don't fucking know power", "Like, it's math's domain", then, asked
"Should Seal follow maths order for `**`: chains from the right, and `-2 ** 2` as `-(2 ** 2)`, with no brackets
required?", the owner chose: "yea"

## D133. `atan2` of a point with no direction gives 0 rads

2026-11-25.

**Chosen.** `atan2(y: 0.0, x: 0.0)`, the angle from a place to the same place, gives `0 rads`, pointing right, as IEEE
754 and every common language and engine give. A zero that's negative, -0.0, gives 0 too, where IEEE 754 gives ±π,
since -0.0 acts as zero in every way (Unio D177, D183).

```
aim = atan2(y: target_y - y, x: target_x - x)     // 0 rads when the target is right here
```

**Weighed.**
- Refusing it while loading where Seal can see it, and stopping with a failed check otherwise, as D89 treats splitting
  by empty text, as the building session recommended. Two things in the same place happens in normal play, as a
  homing missile reaching its target or an enemy walking onto the player, so the game would crash at a moment that's
  nobody's mistake; splitting by empty text is almost always a mistake.

**Why this won.** Any angle is as right as any other there, nothing usually needs a direction at that moment, and code
from Python, Lua, JavaScript, Unity or Godot behaves the same in Seal.

**Tankun's words.** "why", then, asked "Should `atan2` give 0 rads when both arguments are zero, as IEEE 754 and every
engine do?", the owner chose: "yea"

(With D134, plain arguments give a plain `0.0`, and arguments with units give `0 rads`.)

## D134. `asin`, `acos` and `atan2` give `rads` only when given values with units

2026-11-25.

**Chosen.** The angle built-ins follow Seal's maths, where units come out of what went in (D120): a script that never
writes a unit never gets one.

```
a = atan2(y: 3.0, x: 1.0)          // a plain Float, in radians
b = a - 0.5                        // allowed
c = atan2(y: 3.0 px, x: 1.0 px)    // rads
d = asin(0.5)                      // a plain Float, in radians
```

- **`atan2` given two values with units gives `rads`,** and given two plain numbers gives a plain `Float`, which means
  radians (D113).
- **`asin` and `acos` always give a plain `Float`,** since they take a plain ratio, never a unit. A script using units
  that wants their answer as an angle multiplies it in, as `asin(x) * 1.0 rads`.
- This replaces D113's "`asin`, `acos` and `atan2` give `rads`".

**Weighed.**
- Always `rads`, as D113 says and the building session built. `asin(x) - 0.7` would be refused in a script that never
  wrote a unit, breaking D111's promise that a script that never uses units pays nothing for them.
- What other units libraries do, which the design session checked from memory: Python's Pint and C++'s Boost.Units
  give an angle from `atan2` of two lengths and stay plain on plain numbers.

**Why this won.** Units come out of what went in, everywhere in Seal, so they stay optional.

**Tankun's words.** "Do we usually do that?", then, asked "Should `asin`, `acos` and `atan2` give `rads` only when
given values with units, and a plain `Float` otherwise?", the owner chose: "Yea"


## D135. A `mut` name that's never changed is refused

2026-11-25.

**Chosen.** A name made with `mut` must be changed somewhere, or it's refused, with removing `mut` as the fix:

```
mut lives = 3
show_msg("{lives}")        // refused: `lives` is never changed, so `mut` goes
```

- **Any change counts:** `=`, a method that changes it, as `bag.add("Gem")`, or a change deep inside it, as
  `bodies[pos: 1].vx = 1.0` (D62).
- **It's refused, not warned about,** as a name that's never used is (D2).
- Its wording comes with a later batch.

**Weighed.**
- Leaving it allowed, as now. `mut` would promise only that a name might change, and a change that was meant but never
  written, as a counter never counted, would go unseen.
- A warning, as Rust and Swift give, and JavaScript's linters for a `let` that could be `const`. Seal refuses rather
  than warns everywhere.

**Why this won.** `mut` becomes a promise both ways: a name without it never changes, and a name with it really does,
so a reader can trust either word, and a forgotten change is caught as a forgotten use is.

**Tankun's words.** "Should `mut` be a must?", "No, I meant make `mut` means must change?", then, asked "Should a `mut`
name that's never changed be refused, with removing `mut` as the fix?", the owner chose: "yea"

## D136. A C API, in a crate of its own that holds Seal's only `unsafe` code

2026-11-25.

**Chosen.** Seal can be embedded from any language that can call C, not only from Rust:
- **A C API,** plain functions with C's calling convention, which C, C++, C#, Python, JavaScript runtimes and nearly
  every other language can call. This is how Lua, Luau and Wasmtime reach every engine.
- **It lives in a crate of its own, `seal-c`,** a thin layer over the `seal` library, adding a sixth part to D47's
  workspace. A Rust host, as NginSeal, never uses it.
- **`seal-c` holds Seal's only `unsafe` code,** which crossing into C needs, kept as small as it can be and tested
  hard, with each `unsafe` block saying why it's sound. Building rule 2 gains that one exception; the `seal` library
  and every other part still forbid `unsafe`.
- **A host through C gets what a Rust host gets** (D48): doors it makes and names, limits per script, and errors,
  never crashes, with nothing a script does able to harm the host (Building rule 1).
- The API's shape and names are the building session's to propose. It's built after the current work.

Routes on top of it, as a Unity package, a Godot extension or a WebAssembly build for web games, come later, each
decided on its own.

**Weighed.**
- Rust only, as D1 and D48 have it. Most engines are C++ (Godot, Unreal) or C# (Unity), and couldn't embed Seal.
- `unsafe` inside the `seal` library, where the C functions would be easiest to write. The sandbox's walls would rest
  on hand-checked code everywhere, not just in one small layer.
- WebAssembly first. It reaches the web, but an engine would still need a WebAssembly runtime to run Seal at all.

**Why this won.** The C API is the one door every engine can use, and keeping its `unsafe` in one small crate leaves
the library's guarantees as they are.

**Tankun's words.** "Let's design compatibility?", "embed", then, asked "Should Seal get a C API, in its own crate
holding the only `unsafe` code, so non-Rust engines can embed it?", the owner chose: "yea"

## D137. Seal makes no compatibility promise

2026-11-25.

**Chosen.** Any new version of Seal may change anything: what a script means, what's refused, and how a host's code,
in Rust or through the C API (D136), calls Seal. Scripts and hosts are updated to match. Nothing is planned to change
this later. Seal's versions need no dotted numbers; the `seal` crate's version has dots only because Cargo requires
them.

**Weighed.**
- Never breaking a working script or host after the first public release, as Luau promises, which the design session
  recommended, with editions added later if a fix needed one.
- Editions, as Rust has: each script says which edition of the rules it's written in, and Seal keeps understanding
  every one. Mistakes could be fixed without breaking anyone, but Seal would carry every edition forever.
- Semantic versioning, breaking only in a major version, as Rust crates and C libraries promise.
- No promise for now, looked at again before the first public release, as the design session then proposed.

**Why this won.** Tankun's choice: Seal stays free to fix whatever turns out wrong, as it's done every day so far, at
the cost Lua pays, where each breaking release has to be caught up with.

**Tankun's words.** "So, we would break every time? I mean, I don't plan to have dots", "Editions?", "Fuck stability,
actually", "Nope" (to looking at it again before the first public release), then, asked "do you mean Seal never makes
a compatibility promise, so any version may break scripts and hosts, with no plan to look at it again?", the owner
chose: "yea. Btw, when we do the Seal oracle (which is definitely not soon, if ever). It would proven, to match the
spec, entirely (except the 3rd parties we rely on, like SPARK Platinum, or Rocq)"

## D138. A Seal oracle, if there's ever one, is proven to match the standard entirely

2026-11-25.

**Chosen.** Not soon, if ever. If Seal gets an oracle of its own, a reference implementation that decides what every
script means, as Ralph does for Unio, it's proven to match Seal's standard entirely, every part of it, with nothing
trusted except the third-party tools it's built on, such as Rocq, or SPARK at its Platinum level (proofs that the code
does exactly what its specification says).

- **The standard is turned into a formal specification,** written in the prover's own language, and the oracle is
  proven against that. Whether the formal specification says what the standard says is the one step no proof can
  check, so it's reviewed by the design session, as Ralph's theorems' statements are (Unio Building rule 14).
- **Until then, D19 stands:** what Seal shares with Unio is checked against Ralph.

**Weighed.** Nothing yet; it was stated, not proposed.

**Why this won.** Tankun's choice: an oracle exists to be trusted, so all of it is proven, not only its key parts, as
Ralph's are.

**Tankun's words.** Unasked, in the answer quoted whole in D137: "yea. Btw, when we do the Seal oracle (which is
definitely not soon, if ever). It would proven, to match the spec, entirely (except the 3rd parties we rely on, like
SPARK Platinum, or Rocq)"

## D139. Fresh loading of tiny scripts stays a goal, met by a rework done later

2026-11-25.

**Chosen.** The patrolling-scripts row that loads each tiny script from a text of its own, read, checked and compiled
from scratch, keeps D57's goal 1: faster than Luau. Today Seal takes 8.6 µs to Luau's 5.1, after a round of fixes.
- **The rework that meets it is done, but later,** not in the current work: names stored as numbers, and each script's
  tree in one block of memory, across the reader, checker and compiler, as rustc and Zig do.
- **Until then, that row is the one D57 goal allowed to stay unmet,** and it's reported as such; small fixes to loading
  carry on meanwhile.

**Weighed.**
- Measuring the row for reference only, with no target, as the design session recommended, since D57's patrolling
  benchmark as a whole is met (51% of Luau's time) and about a third of Seal's loading is type checking, which Luau
  doesn't do.
- Counting it as met within twice Luau's time, as the building session recommended.
- The rework now, before anything else.

**Why this won.** Tankun's choice: Seal is meant to be fast, so the goal stands, and the rework waits until the
current work is done.

**Tankun's words.** Asked "Should that row be measured for reference only, with no target, and the rework left until
NginSeal shows a need?", the owner chose: "No, fuck it, We'll do it, but later"

(Changed by D140: the rework is done now, as part of the current work.)

## D140. The loading rework is done now, as part of the current work

2026-11-25.

**Chosen.** The rework D139 put off, names stored as numbers and each script's tree in one block of memory across the
reader, checker and compiler, is done now, as part of the current work, so the row loading each tiny script from a
text of its own meets D57's goal 1 like every other. This replaces D139's "later"; no row is allowed to stay unmet.

**Weighed.**
- The rework later, as D139 had it. The building session had said it would start the rework unless told otherwise,
  so keeping it for later meant messaging it now, ahead of the batch the other answers are waiting in.

**Why this won.** Tankun's choice: let the building session carry on and finish it.

**Tankun's words.** "Fuck it, then. Let it finish", then, asked "do you mean let it do the rework now, as part of the
current work, so D139 changes from "later" to "now" and nothing needs sending?", the owner chose: "yea, I'll go shower
soon anyways"

## D141. Scripts can be compiled ahead of time to bytecode files, always verified when loaded

2026-11-25.

**Chosen.** Beside loading from text (D46), a script can be compiled ahead of time, when a game is built, into a
bytecode file that a host loads:
- **The `seal` command compiles it,** as `seal build`, reading, checking and compiling once, so the script's mistakes
  show up when the game is built. The command's exact spelling is the building session's.
- **Loading a bytecode file always verifies it first,** as WebAssembly does: the file carries its types, and one pass
  checks that every instruction gets the types it expects and stays inside the script, so a tampered file, or one from
  another Seal version, is refused like a bad script and can never harm the host (Building rule 1). Since Seal makes
  no compatibility promise (D137), a file from another version is refused and rebuilt.
- **A script means the same either way,** from text or from a file.
- **Loading from text stays,** for mods and quick scripts.
- The file format, the verifier and the optimizations it makes affordable are the building session's to propose. It's
  built after the current work.

**Weighed.**
- Loading only from text, as D46 has it, which never weighed this. Every load reads, checks and compiles again.
- Bytecode files loaded without verifying, trusted because the host built them. The VM trusts its bytecode completely
  (D46), so one tampered file would run unchecked instructions; loading Lua bytecode is a classic way out of Lua's
  sandbox, which is why Roblox doesn't allow it.

**Why this won.** A shipped game's scripts load almost at once, optimizations too slow for load time become
affordable, and verifying keeps the sandbox whole for a fraction of what reading and checking text costs.

**Tankun's words.** Asked "Should Seal be able to compile scripts ahead of time to bytecode files, always verified when
loaded?", the owner chose: "yea"

(Corrected by D169: without a signature, a file changed on purpose that stays a valid program can pass; signing catches it.)

(Changed by D170: the verifier checks that everything is in range, not each value's type; the VM's run-time checks and signing do the rest.)

(Changed by D183: compiled files end in `.waxc`.)

## D142. LuaJIT's interpreter joins Luau's as a bar Seal must beat

2026-11-25.

**Chosen.** D57's goal 1 gets a second bar: Seal is faster than Luau's interpreter **and** LuaJIT's interpreter,
`luajit -joff`, with its JIT off, on every benchmark, judged Normal against Normal under D58's rules, with every check
on (D57, goal 7) and no `unsafe` (Building rule 2). LuaJIT with its JIT on is measured for reference only, with no
target, as full V8 is (D57, goal 3). It's part of the current work, as every D57 goal is.

A first, quick run by the design session on Tankun's Mac (2026-11-25, answers not checked, other sessions busy), using
Seal's own Normal Luau programs, best of 7, against Seal's last full run:

| Benchmark | Luau interpreter | `luajit -joff` | Seal |
|---|---|---|---|
| `fib(32)` | 69.7 ms | 33.6 ms | 48.8 ms |
| n-body, 100,000 steps | 69.3 ms | 71.1 ms | 67.0 ms |
| spectral-norm, 200 | 27.1 ms | 44.1 ms | 20.4 ms |
| fannkuch-redux, 9 | 210.2 ms | 143.4 ms | 123.0 ms |
| binary-trees, 14 | 137.0 ms | 129.6 ms | 113.7 ms |

So calls, `fib`, are where the work is: LuaJIT's interpreter is hand-written assembly for each kind of CPU. Word count
and text building weren't run.

**Weighed.**
- Luau alone, as D57 has it. Seal already beats LuaJIT's interpreter on four of these five, and it's the strongest
  interpreter bar there is.
- LuaJIT with its JIT on. It turns hot code into machine code, which Seal doesn't do on purpose (D46), so it's a
  reference, not a bar.

**Why this won.** "Faster than the fastest Lua interpreter" is the claim worth making, and Seal's static types give it
an edge every dynamic interpreter lacks.

**Tankun's words.** "Is it faster than Luau? The LuaJ interp", then, asked "Should D57's goal 1 add LuaJIT's
interpreter (`luajit -joff`) as a second bar, with Seal faster than both on every benchmark?", the owner chose: "yea"

(Changed by D150: loading each script from a text of its own is judged against Luau alone, with LuaJIT's shown for reference.)

## D143. D68's rule stays off `otherwise` blocks: lines may follow one whose cases can leave

2026-11-25.

**Chosen.** When a case of an `otherwise` block leaves, by `return`, `break` or `fail`, lines may still follow the
block's `end`, as they follow a call passed up with `?`:

```
level = load_level(name) otherwise
    case not_found
        return 1
    case broken
        instead 0
end
show_msg("level {level}")    // runs when loading worked, or after `broken`
```

D68's rule (Unio D9), that nothing follows a block one of whose ways leaves, keeps covering `if` and `match` (D86).

**Weighed.**
- Covering `otherwise` too, as `if` and `match` are covered. A line after the block would have nowhere else to go: an
  `otherwise` block's cases only handle failures, and success carries on past its `end`, so any block with a leaving
  case would become unusable.

**Why this won.** `if` and `match` choose between ways, each written out in full; `otherwise` repairs a failed call so
the line carries on, and a case that leaves is a visible exception to that, as `?` is.

**Tankun's words.** *too long* (a message quoting the design session, with song lyrics the microphone picked up,
then asking whether this is the same as `if`), "So, is it the same thing? And why the fuck is there a big blob on
my last msg", "Why?", then, asked "Should D68's rule stay off `otherwise` blocks, so lines can follow one whose cases
can leave, as they follow `?`?", the owner chose: "yea"

## D144. `instead` is written `use`

2026-11-25.

**Chosen.** In an `otherwise` block or a handler, a case that gives a value in place of the failed call's result
writes `use`, replacing Unio D40's `instead`:

```
level = load_level(name) otherwise
    case not_found
        return 1
    case broken
        use 0
end
```

`use 0` puts 0 where the failed call's result would have gone, and the line carries on; `return` leaves the whole
procedure. Everything else about it stays: it's the last line of its case (D80), and a case ends in `use`, `return`,
`break` or failing on purpose (Unio D40). `use` is a keyword, so it can't be a name. The Unio translator (D19) writes
it as `instead`.

**Weighed.**
- `instead`, as Unio has it, and as the design session recommended keeping: it says exactly what happens, a value in
  place of the failed one.
- An abbreviation of `instead`. None exists: `inst` reads as instance, and `ins` as insert, from the Ins key, HTML's
  `<ins>` and diffs.
- `use`'s meaning in Rust, PHP and Cyborg, bringing in a module. Inside a `case` it can only mean one thing, and Seal
  has no imports, as Tankun pointed out. If Seal ever lets a script use another (chapter 2, Not decided), that will
  need another word.

**Why this won.** It's shorter in a line written in every case, reads naturally ("if it's not found, use 0"), and
being inside an `otherwise` case already says that it replaces the failed result.

**Tankun's words.** "What about `ins` for `instead`? Since `inst` means instance", "Man, any abbrevs for `instead`",
"Well, this `use` is in a case. So, idk about the confusion, and Seal doesn't even like paths that much", "What's the
diff between those two? ret and use", "Ah, so `use` just replaces the failed result?", then, asked "Should `instead`
become `use`?", the owner chose: "yea"

(Replaced by D157: `instead` again.)

## D145. `return` is written `ret`, and `include` `incl`

2026-11-25.

**Chosen.** Two keywords take their common short forms:

```
proc pick[name: Text] -> Whole
    level = load_level(name) otherwise
        case not_found
            ret 1
        case broken
            use 0
    end
    ret level + 10
end

slot = load_save("slot1") otherwise
    incl ::start_over
end
```

- **`ret`** replaces `return` everywhere, and **`incl`** replaces `include`, with every rule about them unchanged
  (D68, D86, D143, Unio D43, D57). This replaces D131's "`include` keeps its name".
- **A keyword is shortened only where a common short form already exists,** as `proc`, `mut` and `elif` are: `ret` is
  assembly's, and "incl." is everyday writing's. A word with none, as `otherwise`, `case` or `while`, stays whole.
- The docs teach each once, as "`ret` is short for return", as Unio's D2 does. The Unio translator (D19) writes
  `return` and `include`.

**Weighed.**
- `return` and `include` in full, as nearly every language spells `return`. A beginner reads `return` without being
  taught it.
- Shortening `instead` too, which Tankun wanted but found no short form for: `inst` reads as instance and `ins` as
  insert. D144 gave it a shorter word, `use`, instead.

**Why this won.** Seal's keywords are short where people already know a short form, and every one of these is written
often.

**Tankun's words.** "Show me Seal using `ret` instead of `return`", "Wait, doesn't `match` use `instead`?", "Kinda want
`incl` and `ret`, no `instead` abbrev, though (idk what to say)", "Let me see that synt", a question about the `ret` in a pasted example, "Wait, where are
the `!` stuff? It has `otherwise`", then, asked "Should `return` become `ret` and `include` become `incl`, shortening a
keyword only where a common short form already exists?", the owner chose: "yea"

(Replaced by D157: `return` and `include` again.)

## D146. `for each` is written `for_each`

2026-11-25.

**Chosen.** A keyword made of several words is one keyword, so its words are joined with `_`, as `one_of`, `at_least`
and `at_most` already are (D36). `for each`, the one written with a space, becomes `for_each`:

```
for_each enemy in enemies
    enemy.hp = enemy.hp - 1
end
for_each count at key item in stock
    show_msg("{item}: {count}")
end
```

Nothing else about the loop changes. The Unio translator (D19) writes `for each`.

**Weighed.**
- Spaces for every keyword of several words, as `one of`, `at least` and `at most`, which the design session briefly
  recommended, since names use `_` and a joined keyword looks like a name. Tankun: a space makes it read as two
  keywords side by side, as `let mut` is `let` changed by `mut`, while `one_of` and `for_each` are each one thing.
  Code colouring tells keywords from names anyway (D78).
- `for each` as it was, from Unio D171, the one multi-word keyword written differently from the rest.

**Why this won.** One rule, and the right one: words that make up a single keyword are written as one.

**Tankun's words.** "Should it be `for_each` or `for each`?", "`one_of`", "Here's the thing. Why not `one of`? The `of`
is not really another thing, it's the same shit", "What? Why?", "It's not the same fucking thing, though. It's not
like `let mut`", "Bro, what is going onnn", "It's one keyword, right? It doesn't modify like `let mut`?", "Wait, `in`
has two meanings?", then, asked "Should `for each` become `for_each`?", the owner chose: "yea"

(Changed by D172: `for` is a keyword again, the counting loop.)

## D147. `_` is the current value of what's being changed, in place of `+=`

2026-11-25.

**Chosen.** On the right of an `=` that changes a name, `_` stands for the current value of what's on the left:

```
score = _ + 10
hp = clamp(_ + heal, low: 0, high: max_hp)
enemies[pos: i].hp = _ - 1
bodies[pos: i].vx = _ * 0.99
```

- **It works with anything** on the right, maths, calls, facts or `**`, so Seal has no `+=`, `-=` and their kin: one
  way to do it.
- **The left side is worked out once,** with its positions and keys, and `_` reads that.
- **It can appear more than once,** as `x = _ * _`.
- **It's refused where nothing is being changed:** on an `=` that makes a new name, and anywhere else. The name must be
  `mut`, as any change needs (D2).
- `_` alone is never a name (D24), and Seal has no other `_`, since throwaways are `unused` (D3).

**Weighed.**
- `+=`, `-=`, `*=` and `/=`, as most languages have them. Only four operations, while `_` covers every one, calls
  included.
- `__`, as Tankun asked about. It means special names in Python and names reserved for the compiler in C and C++, and
  it's hard to tell from `_` at a glance.
- Writing the left side out again, as now. A long path, as `bodies[pos: i].vx`, is written twice and can drift.

**Why this won.** One small mark replaces a family of operators, says "the thing on the left" wherever it's needed, and
takes no word from the language.

**Tankun's words.** has code (asking what a loop changing `enemy.hp` does), has code (proposing
`enemies[pos: i].hp = _ - 1`, `_` saying the left side shortly), "So, then `__`?", then, asked "Should Seal write `_` for the current value of what's being
changed, as `hp = _ - 1`, in place of `+=`-style shorthands?", the owner chose: "yea"

(Changed by D179: `_` is "the one assumed here", allowed in the places D179 lists, so this isn't Seal's only `_`.)

## D148. Measuring is written `to`, leaving `in` to `for_each`

2026-11-25.

**Chosen.** D122's measuring is written `to`, so `in` has one meaning, the loop's:

```
total = 2 secs + 500 ms
show_msg("{total to secs} seconds")    // 2.5
wait_ms = total to ms                  // 2500
for_each enemy in enemies
    …
end
```

Everything else about measuring stays as D122 has it. `to` is the word school maths uses for it, as in "convert 5 km
to metres". It stands bare between a value and a unit, where the `to:` label of `range` and `lerp` never stands, since
a label has its colon inside brackets.

**Weighed.**
- `in` for both, as D122 left it, which the design session first recommended keeping. Tankun: it's one word for two
  unrelated ideas, items inside a list and a unit to count in, which is what D71 exists to prevent.
- `as`, as Tankun asked about. It already renames in `labels [amount as by]`, the same problem again.
- `into`. It sounds like going into something.
- Changing the loop to `of`, as JavaScript's `for … of`. Loops are everywhere, every language people come from writes
  `in`, and "each enemy of the enemies" is weaker English than "each enemy in the enemies".

**Why this won.** Each word has one job, the loop keeps the word everyone types, and measuring gets the word classrooms
use for it. Where both meet, as `range[from: 1, to: total to secs]`, it reads oddly, but that's rare, and two lines
fix it.

**Tankun's words.** "Wait, `in` has two meanings?" (quoted in D146), "No, the in shit, shelrock", "But, it's really not
the `!=` and `!` situation. This one is the same word, used for two things. One is measuring, and the other is items
insdie", "Doesn't Rust use as for conversion?", "We're not borrowing Rust's, just to be clear here. We just found it
plain. But kinda sounds like go into, though.", "What about `as`?", "Fuck, I forgot about that. What if we changed
loop", "is `of` there accurate? In English", "Would it be vonfused with range to?", then, asked "Should measuring be
written `to`, as `total to secs`, leaving `in` only for `for_each`?", the owner chose: "yea"

## D149. Maths before `to` needs brackets

2026-11-25.

**Chosen.** When `to` measures the result of maths, the maths is bracketed; without brackets it's refused, with the
brackets as the fix:

```
total_ms = (a + b) to ms     // measures the sum
total_ms = a + b to ms       // refused
total_ms = total to ms       // a single value needs none
```

It's D72's rule, brackets wherever maths doesn't say which goes first (Unio D72): `to` is Seal's own word, with no
place in maths' order. The nearest thing maths and physics have, a unit after a sum, is written with brackets too, as
the SI style guides ask for `(12 + 3) m` rather than `12 + 3 m`.

**Weighed.**
- `to` applying to everything before it, `(a + b) to ms`, as English reads it. A reader would have to know an order
  for a word maths doesn't have.
- `to` applying only to the value right before it, `a + (b to ms)`. Then `a + b to ms` adds a plain number to a time,
  which units refuse anyway.

**Why this won.** Where no order is known, brackets say what's meant, as everywhere else in Seal.

**Tankun's words.** "Does maths say?", then, asked "Should `to` after maths without brackets be refused, with the
brackets as the fix?", the owner chose: "y"

## D150. Fresh loading is judged against Luau; LuaJIT's is shown for reference

2026-11-25.

**Chosen.** D142's LuaJIT bar covers running code, and loading from the same text, but not loading each script from a
text of its own: that row is judged against Luau's interpreter alone, which Seal beats, and LuaJIT's time is shown
beside it for reference, as full V8's is (D57, goal 3). Every other row keeps both bars.

The building session's last full run (2026-11-25, 17:06), Seal against `luajit -joff`, Normal against Normal: `fib`
95%, n-body 91%, word count 85%, loading from the same text 82%, binary-trees 76%, resuming 74%, fannkuch 70%,
spectral-norm 40%, text building 0.8%; loading from a text of its own 4.43 µs against 1.79 µs, and against Luau's
4.88 µs.

**Weighed.**
- Keeping LuaJIT's bar on that row and rebuilding Seal's front end as one pass that checks while it compiles, days of
  work by the building session's estimate. Seal's checks need whole procedures (failures, pauses, unused names and
  unchanged `mut`s are worked out from whole bodies), so it couldn't truly be one pass, and the language server would
  still need the tree, leaving two front ends to agree, which D47 rules out.
- Keeping the bar and leaving the row unmet for later.

**Why this won.** About 1.65 µs of Seal's 4.43 is checking, refusing bad scripts before they run, which LuaJIT never
does and goal 7 never drops. Shipped games load from D141's verified bytecode files, which the building session
expects at about 0.16 µs.

**Tankun's words.** "Days of work?", "What about the bytecode comp thingy?", "How close are we to LuaJIT interp now?",
then, asked "Should LuaJIT's interpreter be the bar for running code, with fresh loading judged against Luau and
LuaJIT's shown for reference?", the owner chose: "yea"

## D151. The C API gives every message in parts, as well as whole

2026-11-25.

**Chosen.** Through the C API (D136), each refusal, stop and failure comes both as its finished text, laid out as Seal
prints it (Unio D54), and in parts a host can lay out its own way: its kind, `what`, `why`, `fix` where it has one,
and its place, as the file's name and the line and column as numbers. A game's own script editor or mod tool can
underline the line, restyle the parts, or show them where it likes. The functions that read them are the building
session's to name, in its C API proposal (`crates/seal-c/PROPOSAL.md`).

**Weighed.**
- Text only for now, with parts later if a host asked, as the building session proposed and the design session first
  agreed: most hosts print a message to a log, where the finished text reads well.
- Text plus the place alone, as the design session then proposed, since the place is the part a host acts on and the
  rest are sentences it would show as text anyway.

**Why this won.** Tankun's choice: a host gets everything Seal knows about a message, in a form it can use, from the
start.

**Tankun's words.** "why not 1", "Q1", "Why", "nope" (to text plus the place), then, asked "Every part now, then?", the
owner chose: "yea"

## D152. A C door gets its values as an array of plain tagged values

2026-11-25.

**Chosen.** Through the C API (D136), every door takes the same shape: an array of tagged values, each a kind and, for
a number or a `Bool`, the value itself, so reading one is a single load with no call into Seal; text, lists, records
and the other big values come as handles Seal still owns, borrowed for the call. The result is written the same way.

```c
seal_status damage(void *game, const seal_arg *args, size_t count, seal_arg *result) {
    hurt(game, args[0].as.whole, args[1].as.whole);
    result->kind = SEAL_NOTHING;
    return SEAL_OK;
}
```

- **No type checks in a door:** Seal's checker proved every argument's type when the script loaded.
- **Nothing is made or freed per call** for numbers, as plain numbers already cross a Rust door as their bare bits.
- **The aim:** a door call through C costs about what one from Rust does. The names and the exact layout are the
  building session's.

**Weighed.**
- `seal_value` handles for every value, as the building session proposed: one way to write a door, but each read a
  call into Seal's library, and, done naively, an object made and freed for every number on every call.
- Doors typed as plain C functions, as `int64_t damage(int64_t id, int64_t amount)`. The fastest, but C can't call a
  function of any shape without libffi or C code generated for each door: two ways to write a door, and a generator.
- Luau's stack, where a C function reads each argument with a call, as `luaL_checkinteger(L, 1)`, checked while
  running since a script can pass anything.

**Why this won.** It's the fastest way that keeps one way to write a door, as Wasmtime's C API passes its values, and
Seal's static types let it skip the checks a dynamic language's API can't.

**Tankun's words.** "Is calling host optimized?", "Is that the most optimized way?", "How does that compare to Luau",
then, asked "Should a C door receive its values as an array of plain tagged values, with numbers inside and big values
as handles, aiming at Rust's door-call speed?", the owner chose: "yea"

## D153. `.sealc` files hold one script or a bundle of many, loaded by name

2026-11-25.

**Chosen.** D141's bytecode files are `.sealc`, "Seal, compiled", as Python's `.pyc` and Lua's `.luac`, and one file
holds either one compiled script or a bundle of many, with an index at its front:
- **`seal build goblin.seal`** writes `goblin.sealc`; given several scripts, `seal build` can write them as one
  bundle. The command's spelling is the building session's.
- **A host loads a script from a `.sealc` by name,** the same way from a single file or a bundle, and every script is
  verified as it's loaded (D141).
- **Both are built with D141,** after the current work.

**Weighed.**
- One file per script now and bundles later, as the building session proposed and the design session first agreed. A
  bundle is the same format with an index, so it costs little, and games on consoles and phones ship one file faster
  than hundreds.
- A separate extension for bundles, as `.sealbund`, which Tankun asked about: bundles seen at a glance, as Java's
  `.jar` beside `.class`. But it's one format, read by one loader and one verifier, so a second name would mark a
  difference nothing uses.

**Why this won.** One extension, one format and one way to load, with two ways to ship.

**Tankun's words.** "What about bundle", "What about `.sealbund`?", "Isn't that about the syntax?", then, asked "Should
a `.sealc` file hold either one script or a bundle of many, loaded by name, with both built now?", the owner chose:
"yea"

## D154. An optional on-disk cache of compiled scripts, switched on by the host

2026-11-25.

**Chosen.** A host can switch on a cache of compiled scripts, in a folder it chooses:
- **The first time a script loads from its text,** its compiled form is saved there as a `.sealc` (D153), keyed by a
  hash of the text, the Seal version and the host's doors.
- **Later loads of the same text** load the cached file instead of reading, checking and compiling again, verified as
  every `.sealc` is (D141). A stale, tampered or unreadable cache file is refused and the text is loaded as usual, so
  the cache never changes what a script means.
- **Seal never writes files on its own** (D11): the cache is off unless the host switches it on and names the folder.
- It's built with D141, after the current work. Its shape is the building session's.

**Weighed.**
- Only the in-memory sharing Seal has now, where scripts loaded from the same text share one compiled form within a
  run (149 ns a load). Each launch would read and check every script again.
- Leaving caching to each host. Every host would build its own, and few would verify what they load back.

**Why this won.** Mod loaders and games that load scripts from text get most of D141's speed with no build step, and
verifying keeps it as safe as loading text.

**Tankun's words.** "What about cache?", "`" (a stray key, after the question was first asked), then, asked "Should
Seal have an optional on-disk cache of compiled scripts, switched on by the host with a folder it chooses, using
D141's verified `.sealc` files?", the owner chose: "yea"

## D155. Seal's big number types must beat Python's, later

2026-11-25.

**Chosen.** D57 gets a goal for the number types D115 and D116 added, which so far were only timed: on a benchmark for
each, Seal is faster than Python, `HugeWhole` against Python's `int`, and `Decimal` and `HugeDecimal` against its
`decimal` module (`Decimal` set to decimal128's rules). The benchmarks are script-sized work, as money adding up,
interest compounding, an idle game's numbers growing and a factorial, judged Normal against Normal under D58's rules,
not numbers of millions of digits. It's for later, after the current work; the benchmarks are the building session's
to write, and fixed once written (D57).

A first, quick timing by the design session on Tankun's Mac (2026-11-25, not under D58's rules): 20,000 factorial,
divided by 10,000 factorial and written as text, took Seal about 233 ms and Python 3.14 about 88 ms, most of Seal's in
multiplying a huge number by a small `Whole` over and over, where Python has a fast path and changes the number in
place.

**Weighed.**
- No goals, as D115 and D116 had it: the new types timed only, so their cost is known.
- Million-digit benchmarks. They'd mostly measure libmpdec's most advanced multiplication against Seal's, which games
  never reach.

**Why this won.** Python's big numbers are the ones most people know, and the work games give them is where Seal's
compiled, typed scripts should win.

**Tankun's words.** "So, does it beat Python?", "It should beat all of Python big stuff?", then, asked "Should Seal
have a goal of beating Python on a benchmark for each new number type: `HugeWhole` against `int`, and `Decimal` and
`HugeDecimal` against `decimal`?", the owner chose: "yes, later"

## D156. Seal's licences are Unio's: Apache-2.0 WITH LLVM-exception, MIT-0 and CC BY 4.0

2026-11-25.

**Chosen.** Seal takes Unio's three licences (Unio D138), replacing D1's "no license yet":
- **The implementation,** meaning `crates/` (the `seal` library, `seal-c`, the `seal` command and the other tools),
  the fuzzer and the benchmark tools: Apache-2.0 WITH LLVM-exception (`LICENSE`).
- **Examples and demos,** meaning the test scripts in `tests/`, the benchmark programs in `bench/programs/` and every
  code sample in the Markdown files: MIT-0 (`LICENSE-MIT-0`), with no conditions, not even credit.
- **Prose,** the text of the Markdown files apart from their code samples: CC BY 4.0 (`LICENSE-CC-BY-4.0`).
- The README says which is which, and `REUSE.toml` maps each file to its licence for `reuse lint`.

**Weighed.**
- No licence, as D1 left it. Public, but nobody else could legally use, copy or embed Seal.
- MIT, as Lua has. Short and loved by game studios, but with no patent promise, and Tankun's other projects use
  Apache-2.0 WITH LLVM-exception.

**Why this won.** Studios can embed Seal in commercial games with a patent promise, a kid remixing an example owes
nothing, the prose keeps its protection against being passed off, and it's the same setup as Unio, Cyborg, CyborgPL and
Lyftar.

**Tankun's words.** "No license? This shit is illegal to use. Same licensing as Unio?", then, asked "Should Seal use
Unio's three licences: Apache-2.0 WITH LLVM-exception for the implementation, MIT-0 for examples, and CC BY 4.0 for
prose?", the owner chose: "yea"

## D157. `return`, `include` and `instead` come back

2026-11-26.

**Chosen.** D144's `use` and D145's `ret` and `incl` are taken back: Seal writes `return`, `include` and `instead`, as
Unio does.

```
proc pick[name: Text] -> Whole
    level = load_level(name) otherwise
        case not_found
            return 1
        case broken
            instead 0
    end
    return level + 10
end
```

Every rule about them stays as it was. D145's rule, that a keyword is shortened only where a common short form exists,
goes with it; `proc`, `mut` and `elif` stay as they are.

**Weighed.**
- Keeping `ret`, `incl` and `use`, as built the day before. Shorter, but `ret` stood out as odd even to Tankun on
  reading real code, `incl` looks clipped, and `use` loses what `instead` says: this value in place of the failed one.

**Why this won.** The full words read better, beginners need no teaching for `return`, and Seal and Unio stay alike.

**Tankun's words.** "i kinda wanna `return` & `include` & `instead`, they just read better. And even I see `ret` as
weird", then, asked "Should `return`, `include` and `instead` come back, replacing D144's `use` and D145's `ret` and
`incl`?", the owner chose: "yea"

## D158. `eq` and `not_eq` replace `==` and `!=`

2026-11-26.

**Chosen.** Seal compares with `eq` and `not_eq`, as Unio does (Unio D190), replacing D59's `==` and `!=`:

```
if p.name eq name
    return Maybe.some[value: p]
end
while hp not_eq 0 and lives > 0
    lives = _ - 1
end
```

Every rule about comparing stays as it was (D95, D96, D125, Unio D184). With `==` gone, `=` is Seal's only equals sign,
always making or changing a name.

**Weighed.**
- `==` and `!=`, as D59 kept them: shorter, and what most programmers type by reflex. The design session recommended
  switching before checking D59, then told Tankun it would reverse their earlier call, made because Seal is meant to be
  quicker to write.
- Lua's `~=`. `~` already means approximately in Seal (`~0.1`, Unio D155), so `a ~= b` would read as "roughly equal".
- Other languages' symbols for not equal, `<>`, `/=`, none of which two languages agree on.

**Why this won.** Seal already writes `at_least`, `at_most`, `and`, `or` and `not` as words, so comparing by word
completes the set; `=` and `==` can't be mixed up; and `!` keeps one job, the failure list.

**Tankun's words.** "Let me see `eq` & `not_eq` replace `==` & `!=`", "`~=` looks more like approx equal, lol", "yea"
(before the design session pointed out D59), then, asked "Should `eq` and `not_eq` replace `==` and `!=`, replacing
D59?", the owner chose: "yea"

## D159. D155's bar is Python's built-ins, with `gmpy2` as a reference row

2026-11-26.

**Chosen.** D155's goals are judged against Python's built-in big numbers, what every Python user has without
installing anything: `int` for `HugeWhole`, and the standard library's `decimal` (on libmpdec) for `Decimal` and
`HugeDecimal`. `gmpy2`, Python's binding to GMP, is measured beside them for reference only, with no target, as
LuaJIT's JIT is (D150); installing it is part of Tankun's OK.

**Weighed.**
- `gmpy2` as a bar. At big sizes it's GMP, which Seal won't catch; at script sizes each call still pays for Python's
  interpreter, so it's worth seeing.
- `mpmath`, mostly pure Python unless it runs on `gmpy2`, and `fractions`, pure Python: easy wins, not worth goals.

**Why this won.** The bar is what Python's users actually use, and the strongest option is shown honestly beside it.

**Tankun's words.** "Which Python math lib, though", then, asked "Should the prompt keep D155's built-ins as the bar,
and add `gmpy2` as a reference row only?", the owner chose: "yea, make good prompt now?"

## D160. No macros and no comptime; generic procedures are designed on their own

2026-11-26.

**Chosen.** Seal has no macros and no `comptime`-style code run while loading. What either would give is covered
another way:
- **Work done while loading** happens without syntax: mistakes refused where Seal can see them (D89), top-level number
  names as type settings (D103), constants folded by the compiler, and harder optimizing in `seal build` (D141).
- **Generic procedures**, a common reason for macros, as C's and Go's code generators faked them, get real generics,
  designed as their own question.

**Weighed.**
- Macros, as Rust, C and Lisp have them. A call to a procedure promises what goes in and comes out; a macro's use
  promises nothing until its definition, code that writes code, is read, and it can make names, rewrite what it wraps
  or invent syntax, against the reason behind D71. Code run while loading would also need a second sandbox, its own
  budget and caps (Building rule 1), and the language server would have to run it.
- Comptime, as Zig has it. The same sandbox cost, for work games rarely need; Lua and Luau have neither.

**Why this won.** What a script says is what it does, loading runs nothing a script wrote, and the real gap, generic
procedures, gets a real answer.

**Tankun's words.** "Should we have compile time stuff? Like macros or comptime?", "'That cuts against D71's "one
spelling means one thing"'
How?", "Wait, don't you have to write code first? For a macro to be real?", "What does that do?", "What? Both are sketchy?", "Wait, a macro would be one line?", "Don't macros also cover generics?", then, asked
"Should Seal stay without macros or a comptime feature, with generic procedures decided separately later?", the owner
chose: "yea, design generics now. Ask Cyborg"

## D161. Generic procedures write `<?Item>` after their name, and calls never write the type

2026-11-26.

**Chosen.** Following Cyborg (its D234, D239, D241), with Seal's capitals:

```
proc first<?Item>[items: List<?Item>] -> Maybe<?Item>
    for_each item in items
        return Maybe.some[value: item]
    end
    return Maybe.none
end

top = first([3, 12, 7])
```

- **Type parameters go in `< >` right after the procedure's name,** as `<` `>` always say types (`List<Whole>`).
- **Each is `?` and a capitalised name,** as `?Item` or `?Key`: capitalised since a type parameter is a type (D24), and
  marked with `?` wherever it's used, so it can't be mistaken for a real type or clash with one.
- **A call never writes the type.** It's worked out from the arguments, or from the type the result goes into, and
  refused where nothing says it.
- No ownership words, as Cyborg needs, since Seal's values are always copies (D15).

What a type parameter must be able to do, generic records and `one_of`s, and how generics are compiled are decided
separately.

**Weighed.**
- Plain capitalised names, as `<Item>` and `<T>`, as Luau, TypeScript, C#, Swift and Rust write them, which the design
  session recommended for Luau users' sake and for `?` keeping one job. Tankun: `?` marks a generic, and Seal marks
  special things where they're used, as `~`, `*`, `mut` and `unused` do.
- Cyborg's lowercase `?item`. Seal's types are capitalised (D24).
- `?` meaning two things, a type parameter before a name and passing a failure up after a call, as in Cyborg. They
  stand in different places, so neither is mistaken for the other.

**Why this won.** A reader sees at every use that a type is still to be filled in, and calls stay as short as ever.

**Tankun's words.** "Cyborg uses `?` too", "It marks a generic, though", then, asked "Should a Seal generic procedure
declare its type parameters as `?` plus a capitalised name in `< >` after its name, as `largest<?Item>`, with calls
never writing the type?", the owner chose: "yea"

(Changed by D219: a type parameter says what it takes, as `<?Item: any.type>`; a bare one is refused.)

## D162. They're called variables: mutable with `mut`, immutable without

2026-11-26.

**Chosen.** Seal's docs and messages call a named value a **variable**: a **mutable variable** when it's made with
`mut`, an **immutable variable** otherwise. "Name" stays for the spelling itself, as in "a name can't be a keyword".
The standard's chapter 3 is now "Variables and values", and its terms chapter says so.

- **"Immutable variable" reads as "an immutable kind of variable",** as Seal's narrowings read "a Y kind of X" (D41),
  not as a variable that can't vary.
- **"Mutable" teaches `mut` as it's learned:** `mut` is short for it.
- **No deeper words in teaching:** "binding", the precise term for a name tied to a value, is left for whoever asks
  how it works, as a `Float` is taught as a number with a point without IEEE 754.

**Weighed.**
- "Name", as the standard said: the plainest, but too general, Tankun pointed out.
- "Binding", the programming-language term: exact, but jargon for a first lesson.
- "Variable" with no qualifier. Every course, Scratch, Python and Roblox's docs say "variable", so learners know it;
  "mutable" and "immutable" add only what `mut` already marks.

**Why this won.** It's the word learners meet everywhere, made exact by the same "kind of" reading Seal uses
throughout.

**Tankun's words.** "What is val vs var", "No, accurate", "Why don't we say "immutable variable" and "mutable
variable"?", "So, what the fuck is the accurate word? Name is generic as fuck", "Wait what? Who the fuck owns
variable", "So, is binding the accurate pl word?", "If someone teaches, just say variable?", "I think "immutable
variable" and "mutable variable" is easier to teach, without dropping into a deep rabbit hole (like Float means IEEE
binary). immut var doesn't sound so confusing, because it doesn't say var is immutable, it just says an immut ver of
var?", then, asked "Should Seal's docs and messages call them variables, mutable when marked `mut` and immutable
otherwise?", the owner chose: "yea"

## D163. Records and `one_of`s can have methods

2026-11-26.

**Chosen.** A script's records and `one_of`s can have methods: procedures called with a dot on a value of the type,
as Seal's own types already are (`bag.add("Gem")`, Unio D77), so `goblin.is_alive()`. A method that changes its value
works only on a mutable variable, as `bag.add` does. Where and how methods are declared and called is decided
separately.

**Weighed.**
- Plain procedures only, as `is_alive(goblin)`, as Tankun asked about. Two types couldn't each have a `size`, since
  two procedures of one name clash (D71), and a generic would have no way to call "whatever `score` means for this
  type", which is what requirements on type parameters need.
- Classes, inheritance and shared references, which D27 left out by calling them records. Still out (D15).

**Why this won.** One name can mean the right thing on each type, generics can require behaviour, and a script's own
types work like Seal's.

**Tankun's words.** "kits? What the fuck? That's a lib", "Why `Enemy` as name?", "The fuck? Why does name matter?",
"What?", "Why the fuck does name matter?", "Wait what? We don't usually give a fuck about the name", "No, not that",
"Why does the name matter? We don't usually do names like that", "Where does it check? The name or inside?", "Wait what?
We don't usually give a fuck about the name? Look", "No, I meant the fucking name `Enemy` of `methods`", "Idk? Like,
that's not what I meant either. There was another case that we tried to checked name, but didn't pass into decided",
"That's not what I meant either", "that case", "Why no name?", a question asking what a pasted `methods` block does,
"What about just say the meth in record?", "Should it be `proc` or `method`?", "How does it get call", "Why don't they
just use normal proc?", then, after D162's questions, asked "should Seal have methods on records and `one_of`s at all,
so two types can share a method name and generics can require methods?", the owner chose: "yea"

## D164. Methods are `proc`s inside their record or `one_of`, called only with a dot

2026-11-26.

**Chosen.**

```
record Enemy
    name: Text
    hp: Whole

    proc is_alive[enemy: Enemy] -> Bool
        return enemy.hp > 0
    end
end

alive = goblin.is_alive()
```

- **A method is written inside its record's or `one_of`'s block,** after the fields or cases, so everything about a
  type is in one place and no block of methods needs a name of its own.
- **It's written with `proc`,** an ordinary procedure, its first parameter a value of the type, named as any
  parameter is; the record already says what it belongs to.
- **It's called only with a dot,** the value before the dot being its first parameter, so two types can each have a
  method of the same name without clashing (D71).

How a method that changes its value is written, and methods on types a script didn't declare, are decided separately.

**Weighed.**
- A separate `methods Enemy` block, as Cyborg has (its D481), which the design session proposed. `Enemy` would mean
  both the record and the block, the D110 slip of naming one thing after another.
- An unnamed `methods` block, each method belonging to its first parameter's type. A block with nothing to say.
- A `method` keyword. A method is a procedure, and one name per idea.
- Calling a method as a plain procedure too, as `is_alive(goblin)`. Two ways to call it, and same-named methods would
  clash.
- Losing methods on host types and Seal's own, which a separate block could in principle add: a rare need, and a host
  can give its own types theirs.

**Why this won.** A type's behaviour sits with its data, written with the procedures a reader already knows.

**Tankun's words.** Asked "Should methods be written as `proc`s inside their record or `one_of`, after its fields or
cases, and called only with a dot?", the owner chose: "yea"

(Changed by D233: a method is called with `|>`, as `goblin |> is_alive`, never with a dot.)

## D165. A method that changes its value marks its first parameter `mut`

2026-11-26.

**Chosen.**

```
record Enemy
    name: Text
    hp: Whole

    proc take_damage[mut enemy: Enemy, amount: Whole]
        enemy.hp = max(_ - amount, 0)
    end
end

mut goblin = Enemy[name: "Goblin", hp: 30]
goblin.take_damage(12)       // goblin.hp is now 18
```

- **A `mut` first parameter is a mutable variable standing for the caller's:** it starts as the value the method is
  called on, and when the method ends, its value goes back into that variable, as Hylo's and Swift's `inout`.
- **It works only on a mutable variable,** as `bag.add` does (Unio D77); calling it on an immutable one is refused.
- **D135 holds:** a `mut` first parameter the method never changes is refused.
- **While a variable is lent this way, nothing else touches it:** a method that also reaches the same top-level
  variable directly can't be called on it, refused as D69 refuses changing what a loop goes through.
- Only a method's first parameter, for now; `mut` parameters of ordinary procedures stay with Unio D130's open
  question of parameter words.

Lending a variable for the length of a call is part of the memory model Seal took from Hylo (Unio D130, D15): nothing
keeps a reference afterwards.

**Weighed.**
- A separate word, as Swift's `mutating func` or Rust's `&mut self`, or a mark at every call, as Cyborg's `%%`. Seal's
  `mut` already means "can change", and the variable it's called on is already marked `mut`.
- Methods that only read, with changes made by giving back a new value, as `goblin = goblin.take_damage(12)`. Longer
  at every call, and `bag.add` already changes its list in place.

**Why this won.** One word means "can change" everywhere, the header says what a method does to its value, and the
memory model stays whole.

**Tankun's words.** "?", "why?", "Is it a mut var?", "Wait, does that break our memory model?", then, asked "Should a
method that changes its value mark its first parameter `mut`, and only work on a mutable variable?", the owner chose:
"yea"

(Changed by D223: a method that changes its value also works on a field or a list item of a mutable variable.)

(Changed by D225: any procedure's parameters can be `mut`.)

## D166. Requirements on type parameters: built-ins starting with `Number`, and ones listing methods

2026-11-26.

**Chosen.** A type parameter can say what its type must be able to do, after `:`, and the body may then do it:
- **No requirement means any type,** as `first<?Item>` (D161): anything can be passed in, and inside, a value can only
  be stored, passed on, returned, compared with `eq` and `not_eq`, and shown in braces, since every type can.
- **`Number` is the first built-in requirement:** `Whole`, `Float`, `HugeWhole`, `Decimal` and `HugeDecimal`, allowing
  `+`, `-`, `*`, `/`, `<`, `>`, `at_least`, `at_most`, `abs`, `min` and `max`, as `largest<?Item: Number>`. One
  call's `?Item` is one type, so `Whole` and `Float` still don't mix (D16). Values with units aren't among them, since
  `secs` times `secs` isn't `secs`; generics over units are a question of their own. More built-ins come when a real
  need shows.
- **A script can write requirements that list methods** a type must have (D163), so one generic serves every type
  with, say, a `score()`, as `best<?Item: Scored>`.
- **Each call is checked:** a type that doesn't meet the requirement is refused at the call, before anything runs.

How a requirement is written and named, and how a type comes to meet one, are decided separately.

**Weighed.**
- A small built-in list only, as the design session first proposed while Seal had no methods. With methods (D163),
  a list would leave a script's own types out of generics that need behaviour.
- Cyborg's `type_set`, a closed list of types as a requirement (its D235). The built-ins cover what Seal's own types
  can do; a script's types are reached through methods.
- Writing "any type" out, as Cyborg's `any.type` (its D239). Seal leaves out what goes without saying (D2).

**Why this won.** A generic says what it needs, a script's own types can meet it, and a wrong type is caught at the
call.

**Tankun's words.** "What are these for, again?", "What are the built-in ones", "What does no `:` on gener mean?",
"Wait, what? Is it all or nah", then, asked "Should Seal have requirements that list the methods a type must have,
which a generic can ask for, alongside built-ins starting with `Number`?", the owner chose: "yea"

(Changed by D218: generics over units are written with a unit to be filled in, `?U`.)

(Changed by D219: no requirement is written `any.type`; a bare type parameter is refused.)

## D167. A type meets a requirement only by saying so: `meets [ … ]` as its first line

2026-11-26.

**Chosen.** A script's record or `one_of` meets a requirement (D166) only when it says so, with `meets [ … ]` as the
first line of its block:

```
record Player
    meets [Scored]
    name: Text
    kills: Whole

    proc score[p: Player] -> Whole
        return p.kills * 10
    end
end
```

- **Seal checks it at the type:** every method a listed requirement asks for must be there, or the type is refused,
  pointing at it rather than at some later call.
- **Nothing meets a requirement by accident,** as a `Song` whose `score()` means its sheet music.
- **The `[ ]` lists one or more,** as `meets [Scored, Named]`, in the shape of `handles [ … ]` (D110) and
  `labels [ … ]` (D42).

**Weighed.**
- Meeting one automatically, by having the methods, as Go does. Nothing to write, but types fit by accident, and a
  misspelt method shows up only at a distant call.
- `satisfies`, Cyborg's word (its `satisfies` lines, D235): exactly accurate, from logic, but more formal; Seal picks
  the plain word where both are accurate, as `mut` over `mutable`.
- `implements` (Java), `is`, which suggests inheritance, `fits`, about size, and `can`.

**Why this won.** The intent is written on the type, a mistake is caught where it's made, and the line reads as
English: "Player meets Scored".

**Tankun's words.** Asked "Should a type meet a requirement only by saying so, with a `[ … ]` line inside the record
or `one_of`?", the owner chose: "yea, but what syntax?", then "Is `satisfies` accurate?", then, asked "Should a type
state the requirements it meets with `meets [ … ]` as its first line?", the owner chose: "`meets`"

## D168. A requirement is declared with `requirement`, listing method headers, with `?Self` for the type meeting it

2026-11-26.

**Chosen.**

```
requirement Scored
    proc score[item: ?Self] -> Whole
end

record Player
    meets [Scored]
    name: Text
    kills: Whole

    proc score[p: Player] -> Whole
        return p.kills * 10
    end
end

proc best<?Item: Scored>[things: List<?Item>] -> Maybe<?Item>
```

- **`requirement Name … end`** lists the headers of the methods a type must have, with no bodies. Its name is
  capitalised, as a type's is, since it stands where types do.
- **`?Self`** stands for the type that meets it, marked as every type still to be filled in is (D161).
- **A type's method matches a listed one** when its name, the types it takes (with `?Self` as the type), their labels,
  its result and its failures are the same. Its parameters' names and its body are its own, and it may have other
  methods besides.
- **The requirement says the shape once; each type writes its own version,** its header included, as every
  procedure does (D81), so reading a type shows its methods without finding the requirement, and Seal compares the two.

**Weighed.**
- `need`, as the design session proposed for its length, pairing with `meets` as "meets a need".
- `requi`, as Tankun asked about, and `req`: clipped forms, the kind D157 took back, and `req` reads as "request".
- `interface` (Java, Go, Cyborg), `trait` (Rust) and `protocol` (Swift): each a new piece of jargon.
- The type taking its methods' headers from the requirement, rather than writing them again. A type's methods would
  no longer show what they take and give.

**Why this won.** It's the word the docs already use, and "Player meets requirement Scored" reads straight through.

**Tankun's words.** "what", "How do you say which types must?", "Ahhh. What about `requi`?", "requirement is longer
than return, though. Like, very long", "Wait, so a `need` says the exact `proc` the opt-in needs?", "Wait, then. Why
would you write it again?", then, asked "Should requirements be declared with `need`, as `need Scored … end`, listing
the methods a type needs?", the owner chose: "yea, but with `requirement` instead"

## D169. `.sealc` files can be signed with ML-DSA, and a host can require it

2026-11-26.

**Chosen.**
- **`seal build` can sign a `.sealc`** with the game developer's secret key, using ML-DSA (Dilithium), the
  post-quantum signature standard of 2024 (FIPS 204). The developer makes the key pair once; the secret key stays on
  their build machine and the public key ships in the game.
- **A host can require a valid signature from its own public key;** a file with none, or one that doesn't match, is
  refused, so any change to a signed file, even one that keeps it a valid program, is caught. The host chooses, as it
  does for the cache (D154); Seal never decides it alone.
- **A signature is checked once per file or bundle in a run,** since checking one costs tens of microseconds, more
  than loading a script; a bundle (D153) needs one check however many scripts it holds.
- **Seal never writes its own cryptography:** it uses a reviewed implementation, checked against Building rule 2,
  with Tankun's OK where it needs `unsafe`.
- Built after the current work; the parameter set and the API are the building session's to propose.

This also corrects D141, which said a tampered file is always refused. Without a signature, a damaged or out-of-date
file is always refused, but one changed on purpose that stays a valid program can pass, meaning something else; only
a signature catches that. No file, signed or not, can harm the host: the VM checks every value as it runs.

**Weighed.**
- Ed25519, which the design session recommended: tiny 64-byte signatures and over a decade of audited code, against
  ML-DSA's younger code. ML-DSA's 2.4 KB signatures are nothing for a game, as Tankun pointed out, its checking is as
  fast, and it stays safe against quantum computers.
- SLH-DSA (SPHINCS+): built only on hash functions, very conservative, but with 8 to 30 KB signatures and slower
  checking.
- ECDSA, RSA and Ed448: older or larger, with ECDSA's need for a good random number at every signature.
- AES-256, which Tankun asked about: encryption, hiding a file, not proving where it came from; its key would have to
  ship in the game.
- No signing, correcting D141 to what holds without it.

**Why this won.** A game that downloads scripts, as updates or live events, can prove they came from its developer,
and the scheme will last.

**Tankun's words.** "What about signing now?", "What's Ed25519?", "What's AES-256?", "Any alts?", "What's pos q is
better? Dih or SPINX", "What's the speed diff between Dih vs Ed", "Kilobytes, isn't that like not even a Mega?", then,
asked "Should `.sealc` files be signable, with the host able to require a valid signature from its own public key,
using Ed25519, checked once per file or bundle?", the owner chose: "No, use Dih"

(Changed by D174: ML-DSA comes from a SPARK implementation of Seal's own, and D169 is built once its checking side is ready.)

## D170. No type-following verifier: `.sealc` safety rests on range checks, the VM's checks and signing

2026-11-26.

**Chosen.** D141's verifier doesn't follow each value's type through a compiled script. Loading a `.sealc` checks this
exact Seal build, the doors, a checksum, every text, and every register, jump and table number being in range, so a
damaged or out-of-date file is always refused. Beyond that:
- **The host can't be harmed,** whatever the file holds: the VM checks every value, handle, step and byte as it runs,
  and stops a script that goes wrong with a message, which for a compiled script says the file may have been changed.
- **Trust comes from signing** (D169): a host that requires a signature refuses a file changed in any way.

This replaces D141's "one pass checks that every instruction gets the types it expects".

**Weighed.**
- The full type-following verifier, as D141 had it and the building session recommended building: a second type
  checker, about two days of work and slower loading for every `.sealc`, refusing a file that mixes up types while
  loading rather than while running. It can't catch a careful change that keeps the types right, which only signing
  catches, and a signed file needs no such check.

**Why this won.** The host is already safe and signing gives trust, so the second checker would buy only an earlier
error for a rare, harmless case, at the cost of loading speed.

**Tankun's words.** "Is checking optimized yet?", "why", then, asked "Should the type-following verifier be dropped,
with `.sealc` safety resting on the load-time range checks, the VM's run-time checks and D169's signing?", the owner
chose: "yea"

## D171. Loading a `.sealc` must beat LuaJIT loading its own compiled bytecode

2026-11-26.

**Chosen.** D57 gets a loading goal for compiled files: loading a script from a `.sealc` (D141, D153), checks included,
is faster than LuaJIT loading the same program from its own compiled bytecode (`luajit -b` files), judged Normal against
Normal under D58's rules, as a fixed row beside D57's. A signature check (D169) is timed in a row of its own, for
reference, since LuaJIT has none; it's paid once per file or bundle in a run.

A first hint, from the building session on 2026-11-26: a `.sealc` patrolling script loaded in about 2 to 3 µs, before
any tuning of its checks.

**Weighed.**
- The row for reference only, as the prompt had it.
- Luau's compiled bytecode as the bar. LuaJIT's compiled files are the ones the benchmarks already load (D142).

**Why this won.** A compiled script is meant to load fast, and LuaJIT's compiled files are the bar a game would
compare against.

**Tankun's words.** Asked "should loading a `.sealc` have a goal of being faster than LuaJIT loading its own compiled
bytecode (`luajit -b` files), judged like D57's rows?", the owner chose: "yea"

## D172. `for` counts: `for i from 1 to 3`, and `for_each` goes through items

2026-11-26.

**Chosen.** Counting is a loop of its own, `for`, using `range`'s words without brackets or colons:

```
for round from 1 to 3
    show_msg("Round {round}!")
end
for i from 0 before size
    show_msg("{i}")
end
for n from 10 to 0 step_by -2
    show_msg("{n}")
end
```

- **`to` includes the last number, `before` stops short of it, and `step_by` is optional,** counting by 1, negative to
  count down, as `range`'s labels are (Unio D170, D172). A step of 0, or one pointing away from the end, is refused
  where Seal can see it and stops with a failed check otherwise.
- **The counter is a new immutable variable for each pass,** ending with the loop; `break` leaves it.
- **`for_each` goes through items, `for` counts:** `range[…]` written straight into a `for_each` is refused, with the
  `for` line as the fix, so counting has one form. A range kept in a variable is a list (D99), gone through with
  `for_each`.
- **`for` with `in`,** as Python writes it, is refused, with `for_each` as the fix.
- `for` is a keyword again, after D146 left it a plain name.

**Weighed.**
- `for_each i in range[from: 0, before: size]`, as D99 had it. Tankun: `for_each` reads oddly when counting; a counter
  isn't an item.
- `for_each i from 0 before size`, as the design session first proposed: one loop keyword, but "each" stretched over
  numbers.
- `for i in range[…]`. `in` goes through a list's items, `for_each`'s job, so two ways to write the same loop.

**Why this won.** The first word says which loop it is, and "for round from 1 to 3" is how maths, BASIC and Lua say it.

**Tankun's words.** "`for_each i in range[from: 0, before: size]` reads weird", "I meant `for_each` in that situation",
"Why not just use `for` there?", "No `in range[]`?", then, asked "Should counting be its own loop, `for i from 1 to 3`
or `for i from 0 before size`, with an optional `step_by`, and `for_each` kept for going through items?", the owner
chose: "yea"

(Changed by D238: there's no `range` at all, and `for` keeps its own words.)

## D173. D171's bar stays LuaJIT's, reached by storing compiled scripts as flat blocks

2026-11-26.

**Chosen.** D171 keeps LuaJIT loading its own compiled bytecode as the bar for loading a `.sealc`. The building session
reaches it by storing a compiled script as a few flat blocks of memory rather than about 25 separate lists, each one
memory to ask for, which touches the compiler, the VM and every reader. If it truly can't get there in safe Rust, it
says so with numbers, and Tankun decides then, as D150 did for fresh loading.

On 2026-11-26 a `.sealc` patrolling script loaded in 0.92 µs, down from 2.1 µs, against LuaJIT's 0.28 µs, with about
0.6 µs of Seal's in rebuilding those lists.

**Weighed.**
- Judging D171 as "at least four times faster than loading from text", 0.92 against 4.7 µs, with LuaJIT for reference,
  as the building session and the design session recommended. The building session's estimate, two to three days, had
  run long before: D140's rework and `fib` against LuaJIT's interpreter each came in within hours.

**Why this won.** Seal is meant to be fast, and flat blocks may make running scripts quicker too.

**Tankun's words.** "2 to 3 days?", then, asked "Should D171 keep LuaJIT's compiled bytecode as the bar, with Seal Opus
Claude rebuilding compiled scripts as flat blocks to reach it?", the owner chose: "yea"

(Changed by D176: met within twice LuaJIT's time.)

## D174. Seal's ML-DSA is its own, written and proven in SPARK; D169 waits for it

2026-11-26.

**Chosen.** Seal doesn't use an existing ML-DSA crate. ML-DSA-44, the size D169 uses, is implemented in SPARK, with
its proofs, as a project of its own, started 2026-11-27 in a session of its own:
- **Checking first,** the only part games run, then signing and key making, for `seal build` and `seal keygen`.
- **Proven against a formal specification of FIPS 204,** aiming at SPARK's Platinum level, with that specification
  reviewed against FIPS 204's prose, the one step no proof covers (as D138 notes).
- **Optimized with what can be proven,** as Montgomery arithmetic and precomputed tables, without SIMD, aiming to be no
  slower than `fips204`.
- **Seal calls it across a small C boundary,** the `unsafe` that needs, in `seal-c`'s manner, to be settled with that
  project.

D169 is built once the checking side is ready; until then `.sealc` files aren't signed.

**Weighed.**
- `fips204`, as the building session and the design session recommended: pure Rust with no `unsafe` of its own,
  tested against NIST's and Wycheproof's vectors, but not independently reviewed, and pulling in `zeroize`'s and
  `getrandom`'s `unsafe`.
- RustCrypto's `ml-dsa` (never audited, more `unsafe`) and `libcrux-ml-dsa` (its maths proven, but version 0.0.12 with
  about 190 lines of `unsafe`).
- Writing it in Rust without proofs: home-made cryptography, the thing the field warns against, since it fails
  silently.

**Why this won.** Proven code is the one answer to "not yet reviewed", and compiled through GNAT it runs at C's speed.

**Tankun's words.** "How many LOC is that?", "What about make our own?", "Is that one reviewed?", "Why does that advice
exist universally in that field?", "Can it be impl in SPARK Platinum? Just asking", "So, here's the thing. SPARK Plat,
right? I have a free weekly reset card. So... Hm...", "Do what we need, yk? What ones does Seal need", "Why don't we
cover that too?", "It should be faster at final product than Rocq, right?", "We should optimize it?", "Or could we just
use that crate?", "If we impl it, what model(s)?", "Did Opus Claude do that already?", "No, i meant Opus Claude,
Seal", then, asked "should Seal use `fips204` for ML-DSA, allowing `zeroize`'s and `getrandom`'s small amounts of
`unsafe`, with a proven SPARK version left as an optional project?", the owner chose: "Nope, we're gonna impl the SPARK
tomorrow"

(Replaced by D175: Seal uses the `fips204` crate, and D169 is built now.)

## D175. Seal uses the `fips204` crate for ML-DSA, replacing D174's SPARK project

2026-11-26.

**Chosen.** D169's signing uses `fips204` (IntegrityChain), a pure-Rust ML-DSA with no `unsafe` of its own, tested
against NIST's ACVP vectors, Google's Wycheproof vectors and the CCTV tests, fuzzed and timing-measured, though not yet
independently audited:
- **Allowed by Tankun under Building rule 2:** the `unsafe` in its dependencies `zeroize` (wiping secret keys from
  memory) and `getrandom` and `rand_core` (randomness for making keys). Checking a signature, the part games run, uses
  none of them: `fips204`, `sha3` and `keccak` without its optional assembly are free of `unsafe`.
- **ML-DSA-44,** with `seal keygen` making keys, `seal build --sign` signing, and the host requiring a signature, as the
  building session proposed; its API and names are the building session's.
- D169 is built now, not after a SPARK project.

**Weighed.**
- D174's own ML-DSA in SPARK, proven, started with Tankun's weekly reset. That reset goes to NginSeal instead, the
  engine that puts Seal in real games; a proven ML-DSA can still replace `fips204` later, behind the same API.
- RustCrypto's `ml-dsa` and `libcrux-ml-dsa`, as D174 weighed: never audited, or version 0.0.12, each with more
  `unsafe`.

**Why this won.** Signing works now, with the part games run free of `unsafe`, and the reset buys the engine Seal
needs more.

**Tankun's words.** "Or should we fuck SPARK crypto, and just save that card for Ngin?", then, asked "Should the card go
to NginSeal, with D169's signing waiting until the SPARK checker is built on a later week?", the owner chose: "No, we
should just use Rust's crate"

(Corrected by D177: checking a signature does run a little `unsafe`, in `generic-array` and `block-buffer`, which D177 allows.)

## D176. D171 is met within twice LuaJIT's time, since Seal checks each file and LuaJIT doesn't

2026-11-26.

**Chosen.** Loading a `.sealc` meets D171 when it's within twice LuaJIT's time for loading its own compiled bytecode,
with LuaJIT's time shown beside it, replacing D173's bar of beating it.

Where D173's work ended, on 2026-11-26: a `.sealc` patrolling script loaded in 0.60 µs, from 2.1 µs that afternoon,
against LuaJIT's 0.28 to 0.32 µs, met within twice. The building session put the floor at about 0.4 µs in safe Rust
while every load reads and checks its file, which LuaJIT never does.

The building session may also reuse a verified compiled script when exactly the same bytes load again, as Seal already
reuses what it compiled for the same text, since a game loading one file per entity gains from it; the benchmark row
keeps files that differ, so it goes on measuring loading.

**Weighed.**
- LuaJIT's time as the bar, as D173 had it, left not met. The gap is the checking D141 and D170 rest on.
- Reusing identical files and counting that on the row. The row's files compile to identical bytes, so it would
  measure reuse, not loading.

**Why this won.** As D150 judged fresh loading: the time left is Seal checking what LuaJIT trusts, and half of
LuaJIT's speed with checks is the honest goal.

**Tankun's words.** Asked "Should D171 count as met when a `.sealc` loads within twice LuaJIT's bytecode time, with
LuaJIT's time shown beside it?", the owner chose: "yea"

## D177. `fips204`'s hashing crates are allowed too, and checking a signature does run a little `unsafe`

2026-11-26.

**Chosen.** Under Building rule 2, Seal may also depend on the crates `sha3` brings in through `digest`:
`generic-array` 0.14 (about 78 lines of `unsafe`, for arrays whose size is a type) and `block-buffer` 0.10 (4 lines),
both run on every hash and so on every signature check, and `cpufeatures` 0.2 and `libc`, built in on Apple's ARM
chips for `keccak` and likely unused without its assembly. They're the RustCrypto project's foundation crates, under
nearly every hash function in Rust.

This corrects D175, which said checking a signature uses no `unsafe`: the design session had looked at `fips204`,
`sha3` and `keccak`, not at what `sha3` brings in. The building session found it before committing D169. `fips204` is
used without its own random-number feature, so only `seal keygen` and `seal build --sign` draw randomness, through
`getrandom` in the `seal` command.

**Weighed.**
- Another SHA-3 without them. `fips204` is built on `sha3`; every pure-Rust ML-DSA goes through these crates except
  `libcrux`, which has more `unsafe` of its own.

**Why this won.** The `unsafe` is small, long used and in the most reviewed corner of Rust's cryptography.

**Tankun's words.** Asked "Should Seal also depend on `generic-array`, `block-buffer`, `cpufeatures` and `libc`, which
come in through `sha3`?", the owner chose: "yea"

## D178. Seal's first official interpreter is called Ngin1

2026-11-27.

**Chosen.** The implementation in this repository, the `seal` library and its tools, built since D1, is Seal's first
official interpreter, named **Ngin1**. The name joins Tankun's Ngin family: NginSeal, the 2D engine (its D1), NginJIT
and NginLearn (D111's words), and NginB, the native option still undecided. Seal, the language, keeps its own name;
Ngin1 is one implementation of it. The crates' and commands' names stay the building session's.

**Weighed.** Nothing; Tankun named it.

**Why this won.** Tankun's choice, in the family's style.

**Tankun's words.** Unasked: "Btw, the first official Seal interpreter is called Ngin1"

## D179. `_` is the one assumed from where it stands: the short handler form is `_::name`

2026-11-27.

**Chosen.** `_` means "the one Seal assumes here", and it's allowed only in the places a decision lists, each with one
fixed direction to look in. Anywhere else it's refused. The places so far:

| Where | What `_` assumes | Example |
|---|---|---|
| On the right of an `=` that changes a name | the left side's current value (D147) | `hp = _ - 1` |
| Before `::`, right after a call | the group that handles that call (D110) | `?? _::start_over` |
| Declaring a member inside a group | the group it's inside | `_::start_over` on its own line |

```
group.handler level_failed
    handles [load_level, load_save]
    _::start_over
        case not_found
            instead 1
        case broken
            instead 1
    end
end

a = load_level("forest") ?? _::start_over
b = load_save("slot1") ?? level_failed::start_over
c = load_level("cave") otherwise
    include _::start_over
end
```

- **Every `::` has something on its left,** a group's name or `_`. A bare `::start_over` is refused.
- **The two jobs never meet:** a value has no `::` members, so `_::` always means a group, and `_` on its own always a
  value.
- **The third row covers every group,** unit groups too: `_::cents base` (D123).
- **A handler that can jump keeps `*`,** as `?? _::*give_up` (Unio D42).
- **A new place for `_` needs a decision** naming its direction; there's no general "whatever is sensible" rule.

**Weighed.**
- `^` as the jump mark, so `*` would only multiply, as Tankun first asked. Cyborg's design session, asked by Tankun,
  said Cyborg took `*` only because Cyborg multiplies with `x`, so it was free there, and saw no reason for Seal to keep
  it. Tankun turned `^` down, so `*` keeps both jobs, in different places (Unio D60).
- `::start_over` with nothing on its left, as D110 had it, which the design session recommended, comparing C++'s
  `::name`. Tankun: a mark joining two things needs something on its left.
- Giving `_` a second meaning only before `::`, which the design session first warned against as two jobs for one
  symbol, when `_` already meant the left side (D147). Tankun's reading, "assumed", makes it one job.
- One loose rule, "`_` assumes from whatever direction is sensible". Each new use would be a guess for the reader.

**Why this won.** `_` keeps one meaning, the thing Seal fills in from where it stands, and every `::` reads the same way,
something on its left and a member on its right.

**Tankun's words.** "`*` is currently used for two things? We could swap the second use for `^`?", "Lua users also
read `*` as times?", "Why for the sake of matching Unio and Cyborg? Ask Unio design claude and Cyborg design claude",
"That's not how you use a dot", "Nope. Should it be `_::` instead?", "`_` just means assumed, then", "It could assume
from the sensible direction in separate situations?", then, asked "allowed only in those three places, each with the
direction in the table", the owner chose: "yea"

(Changed by D182: a handler that can jump is marked `^`, as `?? _::^give_up`.)

(Changed by D209: a fourth place, the type of a name being made, as `x: _ = 19`.)

## D180. A statement holding a slide ends with `;`

2026-11-27.

**Chosen.** Every statement that holds a slide ends with `;`, on one line or split over several:

```
hit = base |> doubled |> after_armor(minus: armor) |> with_crit(roll: roll) |> as_label;
heal = potion
    |> doubled
    |> clamp(low: 0, high: max_hp)
    |> as_label;
total = (points |> doubled |> doubled |> doubled) + 1;
show_msg(hit)
```

- **A split slide carries on until its `;`,** each carried line starting with `|>`. A line ending in `|>` stays refused
  (D8), so `|>` always starts the carried line.
- **A missing `;` is refused at the slide's last step,** with the `;` in the fix: the next line doesn't start with
  `|>`, so where it belongs is never in doubt.
- **A slide inside brackets counts too:** the statement holding it ends with `;`.
- **`;` does nothing else.** Every other statement ends at its line's end, and two statements still can't share a line
  (D8).

**Weighed.**
- Brackets around a split slide, as D8's rule already allowed and the design session first showed, as Python splits
  long chains. Tankun: they're grouping brackets, which here group nothing and only keep the line going.
- A line starting with `|>` carrying on the slide above, with no end mark, as Elixir, F# and Elm write it, which the
  design session recommended: nothing to forget, and the next line's first mark shows the end. Tankun: a slide reads
  as if it carries on, even into the next variable, and `;` reads better, seen side by side on one line and split.
- `;` on split slides only. Two rules for one thing.

**Why this won.** Tankun's choice: `|>` points onward, so a slide gets a mark that says it has ended, and a forgotten
one is caught exactly where it belongs.

**Tankun's words.** "Should we require slides to end with `;`? Since, it's just that it reads like it continues, even
to when you make another var", "Is that grouping?", "Why not just `;`?", "Show me two slide sessions", "show me one
line ver", "`;` reads better", then, asked "every statement holding a slide ends with `;`, on one line or split,
with carried lines starting with `|>`", the owner chose: "yea"

(Changed by D181: a comment on a line of its own may stand between a split slide's steps.)

(Widened by D233: any statement with two or more `|>` ends with `;`, method chains included.)

## D181. A split slide can hold whole-line comments between its steps

2026-11-27.

**Chosen.** A comment on a line of its own may stand between a split slide's steps, and the slide carries on past it to
the next line starting with `|>`:

```
heal = potion
    |> doubled
    // potions can't heal past full
    |> clamp(low: 0, high: max_hp)
    |> as_label;
```

- **A blank line inside a split slide stays refused,** so a slide reads as one block.
- **A comment after code on a step's line** is the open question about a comment after code inside a bracket; this
  doesn't settle it.

**Weighed.** Refusing the comment, as Seal Opus Claude's reading of D180 had it: the slide carried on only into a line
starting with `|>`, so a comment ended it early, without its `;`. A note on why a step is there is what a long slide
needs most, and a line of its own can't be mistaken for code.

**Why this won.** Long slides get room to explain themselves, and the slide's end is still only ever its `;`.

**Tankun's words.** Asked "allow whole-line comments between a split slide's steps, but not blank lines", the owner
chose: "yea, back to MC?"

## D182. A handler that can jump is marked `^`

2026-11-28.

**Chosen.** A handler that can `return`, `break` or `fail` is marked `^` where it's used, in place of D179's `*`:

```
level = load_level(name) ?? _::^give_up
level = load_level(name) ?? level_failed::^give_up
```

The mark is required on a handler that can jump and refused on one that can't, as before (Unio D42, D129). `*` now
only multiplies in Seal's code; `^` had no job there, since D108 turned it down for powers. Seal's messages still use
`^` to point under the source line.

**Weighed.**
- Keeping `*`, as Unio and Cyborg mark it, which Tankun first chose (D179). Cyborg's design session said Cyborg took
  `*` only because Cyborg multiplies with `x`, and saw no reason for Seal to keep it.
- How noticeable `^` is next to `*`: about the same, one small mark always in the same place after `::`, and the
  language server colours it.

**Why this won.** Each mark in Seal's code has one job: `*` multiplies, and `^` says a handler can jump out.

**Tankun's words.** has code (a C+ sketch, then asking to change the handler jump marker to `^` in Seal), "It's still
the same noticability, right?", then, asked "still:** Seal's jump mark becomes `^`", the owner chose: "yea"

## D183. Seal is renamed Wax

2026-11-28.

**Chosen.** The language is renamed **Wax**, as in sealing wax:
- **Its home is `wax-lang.com`,** once Tankun registers it, and its repository becomes `Soclets/Wax-lang`.
- **Scripts end in `.wax`,** in place of `.seal` (D25), and compiled files in `.waxc`, in place of `.sealc` (D141).
- **The engine becomes NginWax.** Ngin1 keeps its name, as Wax's first official interpreter (D178).
- **The crates' and the command's new names stay the building session's** (D178), suggested as `wax-lang` on
  crates.io, where `wax` is taken, and `wax` for the command.

Decisions before this one keep the name Seal, as written at the time.

**Weighed.**
- Keeping Seal, which the design session recommended once Wax's clashes were found: LingDong-'s wax, a small language
  that transpiles to many others (858 stars, last changed in March 2025); alibaba's Wax, Lua for iPhone apps (about
  1,800 stars, last changed in 2019); and the `wax` crate, a glob library with 3.6 million downloads. Seal's own
  clashes, as Microsoft SEAL, are mostly not languages. Tankun: `seal-lang.org` and `seallang.org` are taken, while
  `waxlang.org`, `waxlang.com`, `wax-lang.org`, `wax-lang.com` and `wax-lang.net` were all free.
- Hermit and Tin, which the design session listed beside Wax.

**Why this won.** A free home for the language, under a name that still means sealing, and clashes that are old,
small or not languages.

**Tankun's words.** "Lol, whatever. Later. If we rename Seal, what should the new name be?", "Wax. Go ahead check",
"No mfs own the domains, though", "wax-lang.com looks better, tbh", "Rename"

(Changed by D234: the engine is NginSeal again.)

(Changed by D279: the language is renamed Lohk.)

## D184. A pandemic simulator joins the benchmarks, measured against Luau's interpreter, with no goal yet

2026-11-29.

**Chosen.** An eighth benchmark, a small pandemic simulator, written plainly in Wax and in Luau, so that Wax is
measured on the kind of script it's for, where one program mixes everything the seven isolate (D57):
- **A town of 10,000 people,** generated from a seed so every language builds the same town. Each person is a record
  with their health, their immune system's strength, their age, where they live on a grid, and their state, a
  `one_of`: healthy, infected with days sick, recovered with immunity wearing off, or dead.
- **The germ is a record the host hands over through a door,** with how catching it is, the days before symptoms,
  how deadly it is, and how long immunity lasts. The benchmark runs three fixed germs: a mild flu that spreads wide, a
  deadly plague that burns out, and a cold that keeps coming back as immunity fades.
- **Each of 200 days,** people move on the grid; the infected may pass the germ to people in nearby cells, with odds
  from the germ's catchiness and the other person's immune system; the sick get better or worse by their health; and
  immunity fades.
- **The answer checked before timing (D58)** is each day's count of healthy, infected, recovered and dead, which must
  match in every language. D50 makes the same seed give the same epidemic on every machine.
- **No goal yet.** D57's goals don't cover it. It's measured against Luau's interpreter, Normal against Normal, and
  shown for reference, until Tankun decides otherwise.

**Weighed.**
- A game tick, with about 1,000 entities wandering, chasing and fleeing, item lookups by name, grid collision and
  events through doors, which the design session proposed first. The pandemic simulator covers the same ingredients
  with a clearer story and heavier work, one person at a time.

**Why this won.** One realistic script that exercises records, `match`, lists of lists, a door, random numbers and
small float maths together, as a game's scripts do.

**Tankun's words.** "Wanna try a bigger game for Luau vs Wax?", "What about a pandemic simulator? Want me to explain
the idea?", "NPCs have different health (generated), and other stuff (like their immune sys), and spreading
mechanics. You could choose your own germ stats?", and, after the design session recommended this as D184, "So, it's
basically a mini plague inc?"; asked "Pretty much the same idea: pick a germ, watch it spread.", the owner chose:
"yea, this one deserves a prompt, right? To Seal Opus Claude, instead of a peer msg"

## D185. Wax's native ahead-of-time compiler, when there is one, is called NginWine

2026-11-29.

**Chosen.** A separate implementation that compiles Wax scripts to native code ahead of time, if it's built, is
named **NginWine**. It takes the place D178 kept for NginB, "the native option still undecided", in Tankun's Ngin
family beside Ngin1, Wax's first official interpreter (D178), and NginWax, the 2D engine (D183). The name is for the
implementation only: whether to build it, and how it keeps the sandbox, D50's same bits and Ngin1's behaviour, is a
separate decision, left for after the second speed pass.

Fine wines are sealed with red wax before they're cellared, set ahead of time and opened later, as an ahead-of-time
compiler sets a script before it runs; and a fine wine is a good one.

**Weighed.**
- NginAOT, which the design session recommended, pairing with NginJIT; Ngin2, NginNative, NginCast and NginSet, which
  it also listed; and keeping NginB.
- That Wine is already a well-known project, the layer that runs Windows programs on other systems, which NginWine's
  name might suggest.

**Why this won.** Tankun's choice: wax-sealed wine, set ahead of time, and fine in both senses.

**Tankun's words.** "Suggest other names", "NginWine probably. Because I heard they seal wine with red wax, so the
AOT is set ahead of time", "Ah nice meaning too, then. Because our lang is fine (as in good)"; asked "Shall I log
NginWine as D185?", the owner chose: "Y"

## D186. A name lets go of its value after its last read, and the limits count only the copies that happen

2026-11-29.

**Chosen.** A name that's never read again stops holding its value right after its last read, so a value then
changed through another name isn't copied on its account (D15):

```
person = town[pos: i]
town[pos: i].state = State.dead      // no copy: person is never read again
```

- **What a script computes doesn't change:** the same results, failures, messages and bits on every machine (D50).
- **The step budget and the memory cap count only the copies that really happen** (D14). A script near its limits can
  therefore get further than it did before this decision, never less far. Every machine still stops it at the same
  step, since the compiler decides where each name lets go, the same everywhere.
- **The building session keeps an automatic check** that runs every test and every fuzzed script with early letting-go
  on and off, and fails if their results ever differ, as the comparison with Ralph does.

It answers the building session's proposal of 2026-11-29, which measured the pandemic simulator (D184) at 1.17 s
before and 1.07 s after, with the same answers.

**Weighed.**
- Counting steps and memory exactly as before, so a copy no name needs is still made. That keeps every script's
  stopping point where it was in earlier Ngin1 versions, but makes and charges a copy the script never asked for.

**Why this won.** D15 copies a value only when it's written while shared, and a name nobody reads again isn't sharing
it. Wax already skips such copies for `name = procedure(name)` and `mut copy = parameter`.

**Tankun's words.** "What?", "Any danger?", and, after the design session recommended it with a check that runs
everything both ways, "You mean test or check?"; asked "It's like the comparison with Ralph that already runs: two ways
of running the same script that must agree.", the owner chose: "Y"

## D187. `Whole` is renamed `Int`

2026-11-29.

**Chosen.** Wax's 64-bit signed whole-number type is called **`Int`**, in place of `Whole` (Unio D15, through D16).
Nothing else about it changes: it's Rust's `i64`, from -9223372036854775808 to 9223372036854775807, stopping with a
failed check on overflow.

```
lives: Int = 3
mut speed_x: Int = -2
```

- **Every `Whole` becomes `Int`:** in types, as `List<Int>`, `Int[min: 0]` and `Dict<key: Text, value: Int>`; in
  conversions, as `be.Int(typed)` and `be.Int.floor(distance)`; and in the `Number` requirement.
- **`be.Int`'s failure on text that isn't an integer is `not_an_int`,** in place of Unio D156's `not_a_whole`.
- **Where a number must not go below 0, a ranged number says so,** as `Int[min: 0]`, or `Int[min.clamp: 0]` for
  health (D107).
- **Decisions before this one keep the name `Whole`,** as written at the time.

**Weighed.**
- Keeping `Whole`. Unio D15 chose it as "the school-maths term, so the name teaches itself", but school maths' whole
  numbers are 0, 1, 2 and up, so the name taught the wrong thing about a type that holds negatives.
- Two types, `Whole` for 0 and up and `Int` with negatives, worked through with Tankun: a plain number taking the
  type its place needs, `Whole` reaching `Int`'s top so it becomes one by itself, `Whole - Whole` stopping below 0 as
  `/` stops on a remainder (Unio D70), and lengths and positions as `Whole`s. It fell when a counter, an `Int` by
  default, couldn't be a position without converting, and when the way out, `Whole` as an `Int` that's never
  negative, was the same machine number as an `Int` anyway.
- `Integer`, spelled out. Unio's README: "Learn concepts in full, type them shortly."

**Why this won.** "Integer" is the right maths word for whole numbers with negatives, and one type keeps it simple:
nothing to convert between, and ranged numbers say "never negative" where it matters.

**Tankun's words.** With a screenshot defining whole numbers as 0, 1, 2 and up, Tankun noticed that `Whole` holds
negatives. Then "Not really, `Int` changes the machine representation", "Or... Just one thing? `Int`? As i64?"; asked
"I recommend it: one type, `Int`, as `i64`, replacing `Whole`.", the owner chose: "Y"

## D188. `HugeWhole` is renamed `HugeInt`

2026-11-29.

**Chosen.** Wax's integer of any size is called **`HugeInt`**, in place of `HugeWhole` (D115), to match `Int` (D187).
Nothing else about it changes: it holds an integer of any size, negatives included, exactly, limited only by the
script's memory cap (D14). `be.HugeWhole` becomes `be.HugeInt`. Decisions before this one keep the name `HugeWhole`.

**Weighed.**
- Keeping `HugeWhole`, which has the same problem D187 fixed for `Whole`: it holds negatives, and whole numbers don't.

**Why this won.** The pair reads as what they are: an `Int`, and a huge one.

**Tankun's words.** On whether `HugeWhole` should become `HugeInt`: asked "It holds negatives too, so it has the same
naming problem `Whole` had. I recommend yes.", the owner chose: "`HugeInt`. shouldn't it be a prompt?"

## D189. A host writes a description of its doors to a file, which the language server reads

2026-11-30.

**Chosen.** Wax's library gives a host one call that writes a description of everything it opens to a script: its
doors, with their labels, types, units, narrowings and failures, and its own types (D48). The host runs it when it
builds, and the file sits beside the scripts, where the language server (D7) reads it. So an editor running apart from
the game knows the game's doors: it suggests them, shows them, colours them and checks calls to them, as the running
host does. The file is generated from the doors themselves, never written by hand. Its name, form and the call's name
are still to be settled.

**Weighed.**
- The editor asking the running game for its doors. It knows nothing whenever the game isn't running.
- A description written by hand. It drifts from the doors the game really opens.

**Why this won.** A Wax script is mostly calls to its host's doors, which exist only inside the game, so without them
an editor would mark every door call as unknown and could suggest none of them. A file made from the doors stays as
current as the game's last build, and works with the game closed, as Roblox's definitions file does for Luau and
TypeScript's `.d.ts` files do.

**Tankun's words.** "So, what's the idea?", then, asked "So the game writes a list of its doors into a file, and VS
Code reads that list. Then VS Code can suggest doors as you type, and it stops marking them as errors.", the owner
chose: "Y"

## D190. The doors' description is written in Wax, each door as a procedure's first line with no body

2026-11-30.

**Chosen.** The file D189's call writes reads as Wax. Each door is the first line of a procedure, with nothing below
it and no `end`, since its code is the host's own, not Wax:

```
proc play_sound[file: Text]
proc move[who: Character, by: Float[unit: px]] ! [blocked]
proc wait[time: Float[unit: secs]]
```

The host's types, unit groups and narrowings are written as Wax writes its own. A procedure line with no body is
allowed only in this file; in a script it's refused, as before. The language server shows a door's line from the file
on hover, as it stands.

**Weighed.**
- JSON, which programs read easily and people don't. Wax's library reads the file for the language server either
  way, so nothing needs it in JSON.

**Why this won.** Anyone who reads Wax can read the file, and it says what a door takes and what can fail in the same
words a script uses to call it.

**Tankun's words.** On each door written as a procedure's first line with no body, Tankun: "No body?", then, asked
"That line is everything VS Code needs to suggest the door and check how you call it.", the owner chose: "Y"

(Changed by D210: each door is a procedure description, its first line with its `labels` and `defaults` lines, with no body.)

(Changed by D213: every door closes with `end`.)

## D191. The doors' description ends in `.d.wax`

2026-11-30.

**Chosen.** The file D189's call writes ends in **`.d.wax`**, as in `game.d.wax`, with "d" for description. The host
chooses the part before it. It still ends in `.wax` (D25), so an editor colours it as Wax with nothing set up, and the
`.d` tells the language server it's a description, where D190's procedure lines with no body are allowed. A host
doesn't load a `.d.wax` file as a script.

**Weighed.**
- A new extension of its own, as `.waxd`. An editor wouldn't know it as Wax until told.

**Why this won.** It's the pattern TypeScript's `.d.ts` and Luau's `.d.luau` already use for the same job, so people
who know either recognise it.

**Tankun's words.** Asked "Go with `.d.wax`?", the owner chose: "Y"

## D192. A doors' description says which scripts it's for

2026-11-30.

**Chosen.** A `.d.wax` file (D191) starts with a line listing the scripts it describes the doors of, as paths counted
from the file's own folder, where `*` stands for any name:

```
scripts ["enemies/*.wax", "bosses/*.wax"]

proc move[who: Character, by: Float[unit: px]] ! [blocked]
proc attack[target: Character]
```

The host writes that line itself, from how it really chooses each script's doors (D48), so it says what the game does.
A script no description covers gets a note in the editor saying so, and its door calls aren't checked; a script two
descriptions cover is the host's mistake, and the editor says so.

**Weighed.**
- A description covering the scripts in its own folder and the folders inside it, the nearest winning, as
  `.editorconfig` is found. It needs nothing written down, but makes every game arrange its scripts by their doors.
- Each script naming its description in a line at its top: a line more in every script.
- A settings file of its own mapping scripts to descriptions: one more file to keep in step.
- Folders and files with no wildcard, a path ending in `/` covering a folder, so `*` keeps meaning only times. Tankun
  kept `*`.

**Why this won.** The host is what chooses each script's doors, so its description is where that choice is written,
and it stays as current as the doors themselves (D189).

**Tankun's words.** "Shou;dn't the dih say?", "What about another symbol that isn't `*`? Since... That means times",
"Nvm,", then, asked "Do you mean keep `*` as it was, or did you have more to say?", the owner chose: "keep"

(Changed by D214: a script no description covers is checked against `wax run`'s doors.)

## D193. The editor extension is "Wax" by Soclets, in VS Code's Marketplace and Open VSX

2026-11-30.

**Chosen.** Wax's editor extension (D78) is called **Wax**, published by **Soclets**, as Tankun's Fale and Jernal
extensions are, and put in both VS Code's own Marketplace and Open VSX, the store that editors built from VS Code
outside Microsoft use, such as Cursor and VSCodium.

**Weighed.**
- VS Code's Marketplace alone. Editors built from VS Code outside Microsoft can't install from it, and Open VSX is
  free, one more upload per release.

**Why this won.** Wax's scripts are written in whatever editor a modder has, and one name in both stores reaches
nearly every editor built from VS Code.

**Tankun's words.** On the extension's name and stores, asked "Go with "Wax" by Soclets, in both stores?", the owner
chose: "yea"

## D194. The editor's suggestions put what fits first, and hide nothing

2026-11-30.

**Chosen.** As a script is typed, the language server suggests what exists where the cursor is: the names in reach,
the procedures, the host's doors (D189) and the built-ins; after a `.`, the value's fields, methods (D164) and
narrowings (D13); after a type's name, its cases; and inside a call, its labels. Each suggestion is marked with its
kind, in that kind's colour (D7), so a method and a narrowing look different in the list as in the code.

**What fits goes first:** where the type that's wanted is known, as after `hp = ` with `hp` an `Int`, the suggestions
of that type come first, then everything else, in the same list. Nothing is left out.

**Weighed.**
- Only what fits. Tidier, but what's wanted next, such as a procedure that makes an `Int` from text, would be missing.
- Plain alphabetical order. Predictable, but what fits can sit under dozens that don't.

**Why this won.** The likely choice is at the top, and the rest is still one scroll away.

**Tankun's words.** "fields? There's also narrowings", then, asked "The order question still stands: whatever fits
goes first, with everything else below it. Go with that?", the owner chose: "Y"

## D195. Hovering over a name shows its kind and type, its first line, and its `///` note

2026-11-30.

**Chosen.** Hovering over a name in an editor shows:
1. **What it is and its type,** the type Wax worked out included, so `hp` in `hp = 10` shows `hp: Int`. It comes from
   the same checking that refuses scripts, so it's always what Wax really worked out.
2. **Its whole first line,** for a procedure, a door (D190), a record or a `one_of`.
3. **Its `///` note** (D91), if it has one.

A host's description (D189) carries its doors' and types' notes as `///` lines above them, written from the host's own
notes each time it builds, so hovering over a door shows what the game's makers wrote about it:

```
/// Moves a character, stopping at walls.
proc move[who: Character, by: Float[unit: px]] ! [blocked]
```

A `///` note is prose: where it sits is checked (D91), what it says can't be.

**Weighed.**
- The type only, as some editors show it. Most Wax names never have their type written, so the type is the most
  useful line, but a door's note is often what a modder needs most.

**Why this won.** Wax works out most types and gets most of its doors from the host, so hovering is where a reader
learns both.

**Tankun's words.** On hovering showing a name's kind and type, its first line and its `///` note, Tankun: "Is it
checked?", then, asked "For the game's notes in the description, the game writes them from its own code comments every
time it builds, so they're as current as the game's makers keep them.", the owner chose: "Y"

## D196. Refusals show as you type, and the editor keeps spacing from ever being wrong

2026-11-30.

**Chosen.**
- **Wax's refusals show in the editor as you type,** saved or not, underlined where they are, and a refusal's fix is
  one click away.
- **Spacing can't end up wrong:** spacing refusals never show on the line being typed; when the cursor leaves a line,
  by Enter or a click elsewhere, the editor puts that line's spacing right (D63, D91); and where it's certain as you
  type, as the indent after Enter or the space after `//`, it puts the spaces in at once.
- **A fix that changes what the code means,** as adding a unit or `?? 0`, still waits for a click.

**Weighed.**
- Fixing spacing on save, as Go's editors run `gofmt`. VS Code doesn't run on-save fixes for its automatic saves, so
  with Auto Save on they'd never happen.
- Nothing changing without a click: predictable, but a modder would click spacing errors away all day.

**Why this won.** Wax refuses wrong spacing so every script reads the same, not to make anyone fix spaces by hand; in
an editor, the editor can do it. Some spacing depends on what comes next, as `a-b` becomes `a - b` for a minus and stays
`-b` for a negative, so the guarantee comes when a line is left, not at each key.

**Tankun's words.** "Shouldn't it make it so that you can't be wrong on spacing?", then, asked "So the guarantee comes
from leaving the line, not from each key. The effect is the same: you can't end up with wrong spacing.", the owner
chose: "Y"

## D197. The editor extension suggests Auto Save once, when it's installed

2026-11-30.

**Chosen.** When the Wax extension is first installed and the editor's Auto Save is off, it suggests turning it on,
once, as it suggests Unio's colours (D78): one click turns it on, and "No" means it never asks again.

**Weighed.**
- Leaving Auto Save alone. A modder new to VS Code runs a script whose text is on screen but not in its file yet, and
  gets an answer that makes no sense, as Tankun did with Go's "found EOF".
- Turning it on without asking. The editor's settings are the modder's.

**Why this won.** The language server checks what's on screen, saved or not (D196), but running a script reads its
file, so the two only agree when the file is saved.

**Tankun's words.** "Wait, there's no autosave? Bro, yk how fucking confused I was when I finished writing Go, and then
it fucking said "found EOF"", then, asked "A modder new to VS Code would never hit "my code is there but the file is
empty".", the owner chose: "Y, also there should be no "tab to accept this suggestion", we rely on dropdown"

## D198. No inline suggestions to accept with Tab: the dropdown is the only way the editor suggests

2026-11-30.

**Chosen.** The Wax extension and language server suggest only through the dropdown (D194). They never put grey
suggested text in the line ahead of the cursor for Tab to accept. Other extensions a modder installs, such as an AI
helper, are theirs to turn on or off; the Wax extension doesn't add its own.

**Weighed.**
- Grey text ahead of the cursor, accepted with Tab, as VS Code's AI helpers and IntelliCode offer. It writes code the
  modder didn't choose from a list, and Tab can take it by accident when they meant to indent.

**Why this won.** In the dropdown, every suggestion is something that exists where the cursor is, chosen by the
modder; text that appears in the line by itself is neither.

**Tankun's words.** Tankun's own, given with D197's answer: asked "A modder new to VS Code would never hit "my code is
there but the file is empty".", the owner chose: "Y, also there should be no "tab to accept this suggestion", we rely on
dropdown"

## D199. The language server is also a library a host's own editor builds in, handed the doors directly

2026-11-30.

**Chosen.** Wax's language server (D7) is a Rust library as well as a program. A host with an editor of its own, as
Roblox Studio is for Luau, builds the library in and hands it its doors and types straight from memory, with no
`.d.wax` file (D189); every other editor, VS Code included, runs the program, which reads `.d.wax` files. Either way
the editor gets the language server's work: suggestions (D194), hover (D195), refusals and spacing (D196), and the
kinds of code for colouring (D7). The VS Code extension's own extras, its Run button and its suggestions of Auto Save
and Unio's colours (D78, D197), are VS Code's; a host's editor chooses its own, and its Run button can run a script
inside the game, doors and all.

This changes D47's "hosts depend on the library alone": a host with its own editor may depend on the language
server's library too, and the rest still depend on the library alone.

**Weighed.**
- A host's editor running the language server program, as VS Code does. It works, but the host would write its doors
  to a `.d.wax` file only to have them read back from it.

**Why this won.** A game with its own editor already has its doors in memory, so it hands them over, and the
`.d.wax` file is for the editors that can't be handed them.

**Tankun's words.** "Wait, what if the host provids their own IDE?", then, asked "My recommendation is that **the
language server is also a Rust library**, so a host can build it into its editor and hand it the doors directly.",
the owner chose: "Y"

## D200. VS Code's Run button runs a script with `wax run`, and says when it needs its game

2026-11-30.

**Chosen.** The Wax extension puts a ▶ button at the top of every `.wax` file. It saves the file and runs it with
`wax run` in VS Code's terminal, as Wax's tests and examples run. A script a `.d.wax` file covers (D192) uses a game's
doors, which exist only in the game, so for it the button says so plainly, as "goblin.wax uses doors from game.d.wax,
so run it from its game", in place of a refusal over an unknown door. A host's own editor chooses its own Run button
(D199).

**Weighed.**
- No Run button, with scripts run from the terminal by hand. A modder learning Wax would have to learn the terminal
  first.

**Why this won.** Trying a script is one click, saving included, and a script that can't run outside its game says
why, rather than failing in a way that looks like the script's fault.

**Tankun's words.** On a Run button, asked "Back to the **Run button in VS Code:** a ▶ at the top of every `.wax`
file runs it with `wax run` in the terminal, saving first.", the owner chose: "Y"

## D201. The editor goes to a name's definition, finds every use, and renames it everywhere

2026-11-30.

**Chosen.** The language server gives three ways round a script:
- **Go to definition:** a name leads to where it's made; a door leads to its line in its `.d.wax` file (D190).
- **Find every use** of a name.
- **Rename everywhere:** a name changed once changes at every use. The new name is checked as any name is, for Wax's
  spelling (D24) and for clashes (D71), and a rename that would be refused isn't made. A door, a host's type and a
  built-in aren't the script's to rename.

**Weighed.**
- Leaving renaming for later. In a language that lets two things share a name, a rename can change the wrong one;
  Wax refuses shadowing (D71), so each name means one thing and renaming it everywhere is safe.

**Why this won.** All three follow from the same knowledge of what each name means that suggestions and hover already
need (D194, D195), and with no shadowing none of them can pick the wrong thing.

**Tankun's words.** On jumping around the code, asked "Wax refuses shadowing (D71), so a name always means exactly one
thing, and renaming it everywhere is always safe.", the owner chose: "Y"

## D202. A debugger in Wax's library, speaking DAP, off unless the host turns it on

2026-11-30.

**Chosen.** Wax has a debugger, for pausing a running script at a line and looking at its values.
- **It speaks DAP,** the Debug Adapter Protocol, which is to debugging what LSP is to the language server (D7), so VS
  Code and most other editors can drive it.
- **It's part of Wax's library,** since a script runs inside its host: a host turns it on, and an editor connects to
  the running game and pauses its scripts there, doors and all.
- **It's off unless the host turns it on,** so a finished game never lets a player connect one.
- **`wax run` has it too,** and VS Code shows a Debug button beside the Run button (D200) for a script that needs no
  game.
- **A host with its own editor builds it in,** as it does the language server (D199).

**Weighed.**
- Leaving a debugger for a later version, as the design session first recommended. It's a large piece of work for
  Ngin1, which has to stop at exactly the right line and report every value.
- A debugger in `wax run` only. Most scripts use a game's doors and can't run outside it.

**Why this won.** Stopping a script and looking inside it replaces putting `show_msg` everywhere and running again,
and it has to happen inside the game, where the script runs.

**Tankun's words.** "What is debugger?", "we could do it now, like", "that one", then, asked "Wax's debugger speaks
DAP", the owner chose: "Y"

## D203. A breakpoint pauses only its own script

2026-11-30.

**Chosen.** When a script reaches a breakpoint (D202), only that script pauses; the game and its other scripts carry
on, as when a script waits on a door (D49). A paused script spends no steps, since its budget counts work, not time
(D14), so it can't run out while it's looked at. A host that wants the whole game frozen at a breakpoint does that on
its own side.

**Weighed.**
- Freezing the whole game. Easier to look at, but only the host can freeze its game, so it's the host's to offer.

**Why this won.** Wax scripts already pause one at a time, so a breakpoint is one more way to pause, and the rest of
the game behaves as it does without a debugger.

**Tankun's words.** On what stops at a breakpoint, asked "When one script hits a breakpoint, my recommendation is that
**only that script pauses, and the game and the other scripts keep going**.", the owner chose: "Y"

## D204. A paused script's `mut` names can be changed, checked as an `=` is

2026-11-30.

**Chosen.** While a script is paused (D203), the debugger can change the value of a `mut` name, and only a `mut` name,
since every other name is fixed in the script too. The new value must have the name's type, units included, and
passes the same checks an `=` in the script would (D17, D111). A change that would be refused isn't made, and the
debugger says why, in Wax's words. So the debugger never puts a script in a state Wax itself couldn't reach.

**Weighed.**
- Looking only, with no changes. Safer still, but trying "what if `hp` were 100" would mean editing the script and
  running it again.

**Why this won.** A checked change is exactly a line of Wax run at that moment, so it tests a real case without
opening a way round Wax's rules.

**Tankun's words.** On changing values while paused, asked "**Only `mut` names can be changed,** since anything
else is fixed in the script too.", the owner chose: "Y"

## D205. The debugger steps backwards as well as forwards, from its first version

2026-11-30.

**Chosen.** Wax's debugger (D202) can step back: to an earlier line, and back and forward through what a script has
done. It rests on D50: everything Wax works out itself comes out the same on every run, so the only things that need
recording are what comes in from outside, each door's result (D11) and anything else the host hands in. To go back,
Ngin1 re-runs the script quietly with that record, from the start or from a point it saved along the way, up to the
earlier line, and shows it there. Recording happens only while debugging; a game running without the debugger records
nothing and pays nothing. It's in the debugger's first version.

**Weighed.**
- Planning it for the debugger's second version, as the design session recommended, deciding now only that nothing
  should block it.

**Why this won.** Stepping past a bug no longer means starting over, and Wax gets it nearly for free: D50 already
promises that a run can be repeated exactly, which most scripting languages can't promise, so most of their debuggers
can't go back.

**Tankun's words.** "Fuck no, now?", then, asked "Put stepping back in the first version?", the owner chose: "Bro's
saying like it's big. It's a small job, bro"

(Changed by D217: in a running game, stepping back before the host's last call into the script is look-only.)

## D206. Every mark the editor shows is a refusal, and an unused name is marked once the cursor leaves its block

2026-11-30.

**Chosen.**
- **The language server marks only refusals,** as errors. It has no warnings, tips or style hints: what Wax would
  refuse is marked, and everything else is fine. In Unio's colours (D78) that's a red wavy underline, `#e56765` on dark
  backgrounds and `#d3302d` on light ones, the red Unio keeps for errors and nothing else (Unio D194).
- **A name not used yet, or a `mut` not changed yet (D135), isn't marked while the text cursor is inside the block the
  name is made in.** Once the cursor leaves that block, it's marked like any refusal if it's still unused:

```
proc heal[amount: Int]
    bonus = 5
    hp = hp + amount
end
```

  While the cursor is anywhere inside `heal`, `bonus` is unmarked; once it's outside, `bonus` is underlined. Running
  the script refuses it either way.

How this applies to a name made at a script's top level, whose block is the whole script, is still to be settled.
(Settled by D207: once the cursor leaves the name's line.)

**Weighed.**
- A yellow underline, a warning, while editing. In Unio's colours yellow means a procedure, and red alone means an
  error.
- Showing the name faded, as VS Code does for unused code, which makes a name look like a comment.
- Marking it at once. Every name is unused for the moment after it's written, so the editor would nag constantly.

**Why this won.** One colour means one thing: red is refused. Like spacing (D196), nothing is marked while it's still
being written, and nothing wrong is left unmarked once it's left.

**Tankun's words.** "The name is faded? What the fuck? It's not a comment", "Define the fucking colors", "So, what the
fuck are the recommended colors/", "Red what?", "Which cursor?", then, asked "So while you're typing anywhere inside
`heal`, `bonus` stays unmarked.", the owner chose: "Y"

## D207. An unused top-level name is marked once the cursor leaves its line

2026-11-30.

**Chosen.** A name made at a script's top level, outside any procedure, has the whole script as its block, so D206's
rule would never mark it while the script is open. Instead, it's marked once the text cursor leaves the line it's
made on, if it isn't used yet: a steady red underline, never blinking, which goes as soon as the name is used. Write
`bonus = 5`, press Enter, and `bonus` is underlined; type `show_msg("{bonus}")` on the next line, and the underline
goes. A top-level `mut` not changed yet (D135) is marked the same way.

**Weighed.**
- Marking it when the editor leaves the file, or ▶ is pressed. The mark would show only once nobody is looking at the
  file, and running refuses the name anyway, so it adds almost nothing.
- Marking it after a few seconds with no typing. It would mark a name while its writer stops to think.
- Marking it only by running. The quietest, and the latest to say.

**Why this won.** The mark is never wrong: while it's there, the name really is unused. It lasts only until the use
is written, usually on the next line, as Go's editors mark an unused name at once.

**Tankun's words.** "What does that mean?", "Any alts?", "Bro, number one would be basicallu useless?", "Flash red?
Or just stay solid?", then, asked "So it's a normal red underline that goes away as soon as the name is used.", the
owner chose: "Y"

## D208. Notes on types, and D102's notes on `end`, are editor settings, off by default

2026-11-30.

**Chosen.**
- **A name's type can be written as a checked `\\` note after the line that makes it,** as `potions = stock[key:
  "potion"] ?? 0 \\ Int`, as D102's note names a block. It's coloured like a comment (D78), changes nothing about the
  script, and is checked: a note that isn't the name's type is refused, so it can't go stale, and changing `10` to
  `10.0` under `\\ Int` is refused until the note follows. It's a note, not code: `hp: Int = 10` still declares a type
  and can change what Wax works out, as `empty: List<Int> = []` needs.
- **"Type notes" is an editor setting:** off; where not obvious, only where the value doesn't already show the type
  (`hp = 10` gets none, `potions = …` gets `\\ Int`); or every name.
- **"Block notes" is an editor setting too,** off or on, replacing D102's language server writing the note on every
  `end` it closes.
- **Both are off by default.** Hovering over a name or an `end` still offers to write its note, and every note in a
  file is checked whatever the settings, so scripts shared between people with different settings never hold a wrong
  one.

**Weighed.**
- Grey type text shown in the line but not in the file. The screen would differ from the file, as D198's grey text
  would.
- Type notes only on click, or written by themselves where not obvious, as the design session recommended in turn.
  Each is a choice the person writing should make, not Wax.
- Type notes ruled out as a second way to write a type beside `hp: Int = 10`. Wax already has two ways in places, as
  `hp = _ - 3` beside `hp = hp - 3`, and a note never changes what the script means, as the `: Int` can.

**Why this won.** A note is written by the editor, not typed, and shows a type to a reader with no editor, on GitHub,
in a chat or a screenshot, where hover can't; whether a file carries them is the writer's taste, so it's a setting, and
off by default keeps scripts as short as they're written, notes on `end` included.

**Tankun's words.** "Isn't it supposed to be `\\`?", "What the fuck?", "Fucking remove `_`", "Every", "Fuck no, it's
sarcastic, sherlock. It's fucking about having two ways", "Why>", "It's greyed?", "I don't understand the bad here,
what is it", "You don't type it, though", "Why?", "Mf is doing anything but making it a setting", "The default is
none? Just like `end \\`?", then, asked "Go with both off by default?", the owner chose: "Y. Feeling like making
ty_infer use `x: _ = 19`
And when it infers list: `x: List<_> = [1, 2]`"

## D209. Making a name needs a type or `_`, as `x: _ = 19`, and plain `x = …` only changes

2026-11-30.

**Chosen.**
- **Every name made with `=` writes its type, or `_` for the type Wax assumes from the value** (D179): `x: _ = 19`,
  `mut hp: _ = 10`, `unused saved: _ = save(game) ?? 0` (D3), and `empty: List<Int> = []` where the value can't say it.
- **`_` can stand for part of a type,** with the rest written: `bag: List<_> = ["sword"]`, as D82 already lets a
  written type leave out what the value shows.
- **Plain `x = value` only ever changes a name,** which must be `mut` (D2). Used where no name `x` exists, it's
  refused, with `x: _ = value` as the fix. Making a name that already exists is refused as before (D71).
- **Names made other ways are as they were:** parameters, which always write their types, and `for_each`'s names.

```
mut tries: _ = 0
tries = _ + 1
best: List<_> = [3, 12, 7]
```

This adds a fourth place to D179's table: the type of a name being made, where `_` assumes the value's type. Decisions
before this one keep writing `x = 19` as they were written.

**Weighed.**
- Plain `x = 19` making a name, as D2 chose, "as light as Python". A name's type left out says nothing, yet means
  "work it out", and `x = 19` reads the same whether it makes a name or changes one.
- Unio's `let` in front of every new name (Unio D13), which D2 turned down as heavier than Wax wants.
- The design session's case against it: a third meaning for `_`, and weight on the most common line. D179 already
  makes `_` one idea, the one Wax assumes from where it stands, and the type assumed from the value is that idea.

**Why this won.** A line that makes a name always says so, and says what Wax will assume, the way `hp = _ - 1` says
what it changes: nothing written never quietly means something. A missing type was the one place in Wax where
nothing meant "work it out".

**Tankun's words.** "Y. Feeling like making ty_infer use `x: _ = 19`
And when it infers list: `x: List<_> = [1, 2]`" (quoted in D208), "required", "Yet you complain about one spelling.
Nothing meant nothing, `[]`, `""` never meant infer.
`_` was never 9 billion ideas, it just meant assume", "Next time you should probably read related stuff", "No
memories, bro. That should be in the hook", "What does "and argue from them by number" mean?", "Y", then, asked
"Back to `x: _ = 19`: making a name needs a type or `_` (D179's "assumed"), and plain `x = 19` only ever changes a
`mut` name.", the owner chose: "yup"

(Replaced by D239: a name never has its type written, nor `_` for it, as `hp = 30`.)

(Changed by D235: `x = value` where no `x` exists says there's no variable `x` to change, with no `fix:`.)

(Changed by D237: a `mut` name is made and changed with `<-`, as `mut tries : _ <- 0` and `tries <- _ + 1`.)

## D210. A procedure is its description, which never runs, and its body, which does

2026-11-30.

**Chosen.**
- **A procedure's description** is its first line, with its generics, parameters, `-> Type` and `! [ … ]`, and the
  `labels` and `defaults` lines under it (D41, D42). It says how the procedure is called.
- **Its body** is the statements after the description, up to its `end`.
- **A description never runs.** It's read once, when the script loads, to check every call and work out types, and
  when the procedure is called nothing in it is done and it costs no steps (D14). Anything ever added to a
  description must be the same kind of line.
- **"Runs" means doing something each time the procedure is called:** working out a value, calling something,
  changing a name, or spending steps. The body runs.
- **A default belongs to the description.** It says a call may leave an argument out and what it then is; the call
  fills it in, as if the caller had written it, so `heal(goblin, by: 10)` means `heal(goblin, by: 10, times: 1)`
  (D42), and a default is a plain value fixed at load time, so it never runs anything either.
- **A door in a `.d.wax` file is a procedure description with no body** (D190): its first line, and its `labels` and
  `defaults` lines when it has them, with no `end`. A family's members (D97) are each written the same way.

```
proc heal[target: Enemy, amount: Int, times: Int]
    labels [amount as by, times as times]
    defaults [times: 1]
    target.hp = _ - amount * times
end
```

The first three lines are the description; the fourth is the body.

It's "procedure description" for now, leaving room for other kinds to have descriptions under the same rule.

**Weighed.**
- D41's wording, the `labels` line as "the first line of its body". A door with labels would then be "a procedure
  with no body" that has a body line.
- "Signature", the usual programming word: jargon, and in everyday English a written name.
- "Header", as the From, To and Subject lines head an email, which the design session recommended in turn. Tankun
  proposed "description", which the `.d.wax` file's name already uses (D191), so a `.d.wax` file holds exactly the
  descriptions of a host's doors. A `///` note stays a "note" (D91, D195), so the words stay apart.

**Why this won.** A reader can tell at a glance what's about how to call a procedure and what it does, and a door,
which has nothing Wax runs, is a description and nothing else.

**Tankun's words.** "We should probably make the terms clearer?", "Body, like we said to exlcide the body
 But our lang is unusual, since we have labels there", "Why heading?", "That doesn't say why it's called a header",
"What about procedure description?", "So, that means description shall not run? Just saying that, just in case we use
another <> in front or description.
Currently, we have procedure description", "Define running", "How would we classify defaults?", "Wait, what just
happened?", "So, where would it be classified? Defaults", then, asked "So:
- **Description:** the first line, `labels`, `defaults`
- **Body:** what runs", the owner chose: "Yes"

(Changed by D213: a door in a `.d.wax` file closes with `end`.)

## D211. A host can name its doors' parameters; otherwise each is named after its label, or `value`

2026-11-30.

**Chosen.** A door is the host's code, whose parameter names Wax can't see, but its description's first line needs
names (D190, D210). So:
- **A host can name a door's parameters** when it opens the door. How it says so is the building session's to
  choose.
- **Otherwise each is named after its label,** as `by`, or `value`, `value_2` and on, when it has none.

```
proc move[value: Character, by: Float]
    labels [by as by]
```

The names show only in the description and on hover (D195), never in a call: a parameter with no label is called
with none, as `move(goblin, by: 3)`, whatever it's named.

**Weighed.**
- Requiring a host to name every parameter. Every description would read well, but each door would cost its host
  more to open, for names that only hover shows.

**Why this won.** A fallback can't break a call, since calls never write the names, and a host that wants
`who: Character` on hover in place of `value: Character` names it.

**Tankun's words.** "Wait, no label means no label right?", then, asked "That's also why the game naming it `who` is
nicer: hover would show `who: Character` instead of the meaningless `value: Character`.", the owner chose: "Y"

## D212. A door that can pause is written `proc.pausing` in its description

2026-11-30.

**Chosen.** In a `.d.wax` file, a door the host declares can pause (D49) is written with the keyword narrowed to
`proc.pausing`, in its description's first line (D210):

```
proc.pausing wait[time: Float[unit: secs]]
```

It reads "a pausing kind of procedure", as `group.unit` and `labels.any_order` narrow their keywords (D43). It never
runs: it says what calling the door can do, beside `! [ … ]`, which says how a call can fail. It's allowed only in a
`.d.wax` file: a script's own procedures still have their pausing worked out from their bodies (D52), and nothing is
written at a call.

**Weighed.**
- A `pauses` line under the first line, as `labels` is written, which the building session and the design session
  first recommended. The design session argued against the narrowing for reading as one; Wax already narrows its
  keywords, and the first line is where `! [ … ]` already says what a call can do.
- `proc.paused` or `proc.pauses`. `proc.pausing` reads as a kind of procedure.

**Why this won.** What a call to a door can do, fail or pause, is in one line, in a form Wax already uses.

**Tankun's words.** "proc.paused is a narrowing, though?", then, asked "Go with `proc.pausing`?", the owner chose:
"Y"

(Replaced by D213: a `pauses` line in the door's description.)

## D213. A door that can pause has a `pauses` line, and every door closes with `end`

2026-11-30.

**Chosen.**
- **A door the host declares can pause (D49) has a `pauses` line** under its first line, in its description beside
  `labels` and `defaults` (D210), replacing D212's `proc.pausing`. It never runs: it says what calling the door can
  do. It's allowed only in a `.d.wax` file; a script's own procedures still have their pausing worked out (D52).
- **Every door in a `.d.wax` file closes with `end`,** as every block does (D20), even with nothing in it, so a door
  reads as a Wax procedure with an empty body. A family's members each close with `end` too, and the family with its
  own (D43, D97).

```
proc wait[time: Float[unit: secs]]
    pauses
end

proc play_sound[file: Text]
end

fam.proc show_msg
    show_msg[text: Text]
    end
    show_msg.same_line[text: Text]
    end
end
```

**Weighed.**
- `proc.pausing` in the first line (D212). A family's members are written without `proc` (D97), so a member that
  pauses when the rest don't would have to bring `proc` back.
- No `end` on a door, as D190 had it, since a door has no body. With `labels` or `pauses` indented under it, it looks
  like a block that never closes.

**Why this won.** Every door and every member says it can pause the same way, and the file has the shape of a Wax
script; the host writes it, so the `end`s cost nobody any typing.

**Tankun's words.** "Then fuck it. Make  pause be in body", "Where's the end?", then, asked "My recommendation is
that **every door ends with `end`**, even a one-line one, so a door looks exactly like a Wax procedure with an empty
body:", the owner chose: "Y". On the family's shape, asked "Is the family shape fine?", the owner chose: "Y"

## D214. A script no description covers is checked against the doors `wax run` gives it

2026-11-30.

**Chosen.** When no `.d.wax` file covers a script (D192), the editor checks its door calls against the doors the
`wax` command's test host gives it, `show_msg`, `ask` and the rest, since that's how VS Code's ▶ button runs it
(D200), in place of D192's leaving its door calls unchecked. A call to a door `wax run` doesn't have is marked as the
refusal a run would give. The editor's status line says the script is being checked as `wax run` runs it.

```
show_msg("hi")
explode(goblin)       // marked: `wax run` has no door `explode`
```

**Weighed.**
- D192's way, no door call checked. Nothing would be marked on `explode`, and ▶ would then refuse the script.

**Why this won.** The editor and a run never disagree (D196): what's marked is what a run refuses. A script meant for
a game whose description is missing is marked too, and the status line says why.

**Tankun's words.** "what", "huh", then, asked "I'd keep Wax Ngin1 Claude's way. Yes?", the owner chose: "Y"

## D215. A breakpoint in a script's top level pauses its loading

2026-11-30.

**Chosen.** A breakpoint (D202) can be on a line of a script's top level, which runs while the host loads the script
(D4). Reaching it pauses the load: the host's call that loads the script waits until the editor continues. It happens
only when someone debugging puts a breakpoint there, and lets them look at how the script sets itself up, as what
`start_hp()` gave in `mut hp: _ = start_hp()`.

**Weighed.**
- Letting the load finish and running the rest of the top level later. A script would then count as loaded before
  it's set up, against D4's promise that its top level has run once loading is done.
- No breakpoints in the top level. A script that sets itself up wrong couldn't be paused where it does.

**Why this won.** D4 keeps its promise, and the wait happens only when it's asked for.

**Tankun's words.** "What is a breakp", "Why would you do that?", then, asked "Keep it the way it's built?", the
owner chose: "Y"

## D216. Under Solarized, Wax's code takes Unio's colours by default

2026-11-30.

**Chosen.** When the editor's theme is Solarized Dark or Solarized Light, the Wax extension colours `.wax` files with
Unio's colours (Unio D194, D197), in place of D78's leaving every theme's colours alone. Only Wax's code changes;
the rest of the editor stays Solarized. A setting turns it off, for anyone who wants Solarized's own colours. Every
other theme stays as D78 has it.

**Weighed.**
- A setting off by default. A Solarized user would see procedures and names in one blue until they found it.
- D78 as it was: switching the whole editor to the extension's Unio Dark or Unio Light theme.

**Why this won.** Unio's colours are Solarized's own, each moved only as far as it takes to be readable (Unio D194),
so under Solarized they don't look foreign, and Wax's kinds of code (D7) get colours of their own, where Solarized
gives procedures and names one blue. Under another theme they'd clash, so it stays limited to Solarized.

**Tankun's words.** "Don't we already use Unio's colors", "The fuck does that mean", "does that force?", "Why the
fuck does Solarized auto?", "Then why the fuck did you make it build non-Solarized", "So, why the fuck is Solarized
gonna be auto?", then, asked "**Automatic under Solarized,** with a setting to turn it off.", the owner chose: "Y"

## D217. In a running game, the past before the host's last call can be looked at, not changed

2026-12-01.

**Chosen.** Stepping back (D205) in a script a game is running reaches through everything the script has done, as
D205 says, not only back to the host's last call or resume into it. Before that call, the past is look-only: every
line and every value can be seen, replayed exactly from what was recorded (D50), but nothing can be changed there
(D204) and the script can't go on from there. Stepping forward again returns to the present, where it was paused. In
`wax debug`, which runs the whole script itself with no game, stepping back reaches anywhere, as before.

**Weighed.**
- Stopping at the host's last call, as built first. A bug from three hits ago, in an earlier `on_hit`, couldn't be
  reached.
- Going on from an earlier point in a game. The game has already used the results from after it, as the damage it
  showed, and they can't be taken back.

**Why this won.** The whole past is there to be read, and the debugger never pretends the game went differently.

**Tankun's words.** "why", then, asked "So look-only lets you see the whole past, and it never pretends the game went
differently.", the owner chose: "Y"

## D218. Generics over units: a unit to be filled in, `?U`, in a type's `unit:` slot

2026-12-01.

**Chosen.** A procedure can be generic over a unit, as over a type (D161): a unit to be filled in is declared in
`< >` and written with `?`, and stands in a type's `unit:` slot (D111), on its own or in a rate with `per` (D120):

```
proc biggest<?U>[a: Float[unit: ?U], b: Float[unit: ?U]] -> Float[unit: ?U]

proc speed<?U>[moved: Float[unit: ?U], took: Float[unit: secs]] -> Float[unit: ?U per secs]
    return moved / took
end
```

Wax works out what `?U` is at each call, as it does for a type: `speed(30.0 px, 2.0 secs)` gives `15.0 px per secs`,
and `speed(3.0 tiles, 2.0 secs)` gives `1.5 tiles per secs`. Inside, values with `?U` follow D120's rules with `?U`
worked through them, so a result whose units don't fit is refused when the script loads, as for any unit.

Still open: whether `?U` can be limited to one group, as "any time unit"; whether a point unit (D121) can fill it in;
and measuring with `in` (D122) a value whose unit is `?U`.

**Weighed.**
- A requirement for numbers with any unit, as `<?N: Amount>`, beside `Number` (D166). Simpler, but it can't say how
  units relate, so rates, as speed from a distance and a time, couldn't be written.

**Why this won.** It needs no new word, reusing the `unit:` slot and the `?` that exist, and it writes the rates games
are full of: speed, spin and damage per second.

**Tankun's words.** "Do we have unit generics yet", "y", then, asked "Go with `?U` in the `unit:` slot?", the owner
chose: "Y"

(Changed by D219: written `<?U: any.unit>`, or a group's name to take only its units.)

## D219. A type or unit to be filled in says what it takes: `any.type`, `any.unit`, a requirement or a group

2026-12-01.

**Chosen.** Every parameter in a generic's `< >` says after `:` what it takes, and a bare one is refused, with the fix
named:
- **`<?Item: any.type>`** takes any type, as a bare `<?Item>` did (D161, D166), and Cyborg writes (Cyborg D239).
- **`<?Item: Number>`**, or a script's own requirement (D168), takes the types that meet it, as before.
- **`<?U: any.unit>`** takes any unit (D218).
- **`<?U: time>`**, a unit group's name, takes only that group's units, so `cooldown(2.0 secs, 0.5 secs)` passes and
  `cooldown(2.0 px, 1.0 px)` is refused at the call.

```
proc first<?Item: any.type>[items: List<?Item>] -> Maybe<?Item>
proc biggest<?U: any.unit>[a: Float[unit: ?U], b: Float[unit: ?U]] -> Float[unit: ?U]
proc cooldown<?U: time>[left: Float[unit: ?U], dt: Float[unit: ?U]] -> Float[unit: ?U]
```

It also says up front whether a parameter stands for a type or a unit.

**Weighed.**
- A bare parameter taking anything, as D166 had it, "Seal leaves out what goes without saying (D2)". D209 overturned
  that lightness, and Wax refuses bare forms elsewhere: a bare type on a new name (D209), a bare `::` (D179) and a bare
  `be.Decimal` on a `Float` (D178).

**Why this won.** Nothing left bare stands for something, as D209 has it, and a reader sees at once what a generic
takes.

**Tankun's words.** "Wait a fucking minute, is bare meaning any consistent?", "Not what I meant, look at the others",
then, asked "Go with `any.type` and `any.unit`, with bare refused?", the owner chose: "Y"

## D220. A unit to be filled in is a span; `?U.point` is its point

2026-12-01.

**Chosen.** A unit to be filled in (D218) always stands for a span, an amount, as a unit with nothing on it does
(D121). A point is written by narrowing it, `?U.point`, "a point kind of `?U`", as D121 writes `px.point`:

```
proc midpoint<?Dist: distance>[a: Float[unit: ?Dist.point], b: Float[unit: ?Dist.point]] -> Float[unit: ?Dist.point]
    return a + (b - a) / 2.0
end
```

Inside, D121's rules are checked once, in the body: `b - a` is a point minus a point, a span, and `a + …` a point
plus a span, a point. A point passed where a plain `?U` is asked for is refused at the call, as a point is wherever a
span is wanted (D121).

**Weighed.**
- Letting a point fill in `?U`. A body adding two `?U` values would be fine for spans and wrong for points, so it
  couldn't be checked once, in the body.

**Why this won.** It's D121's own rule, applied to a unit filled in later, and code that never writes `.point` never
meets a point.

**Tankun's words.** "Ah, okay. Now, why the fuck are you not moving to the next Q?", "Is that consistent?", then,
asked "The one thing it rules out is a caller passing a point where a plain `?U` is asked for.", the owner chose: "Y"

## D221. A value whose unit is filled in is measured `to ?U`, or to a unit of the group `?U` is limited to

2026-12-01.

**Chosen.** Inside a generic over units (D218), measuring (D122, written `to` by D148) works so:
- **`value to ?U`** gives the plain number in whatever unit the call filled in: `amount to ?U` is `30.0` for
  `30.0 px`, and `3.0` for `3.0 tiles`.
- **`value to secs`, a named unit, is allowed only where `?U` is limited to that unit's group** (D219), as
  `<?U: time>` can measure to `secs`. Under `<?U: any.unit>` it's refused, since `?U` might be pixels: D122's own
  rule, that only a unit of the value's group measures it, checked once, in the body.

```
proc show_wait<?U: time>[left: Float[unit: ?U]]
    show_msg("{left to secs} seconds left")
end
```

`show_wait(1500.0 ms)` shows "1.5 seconds left".

**Weighed.**
- Measuring only to `?U`. A procedure limited to time couldn't show its value in seconds.
- Measuring to any named unit, refused at a call whose `?U` is of another group. The body couldn't be checked once.

**Why this won.** A generic can always read its own value's number, and can read it in a named unit exactly when its
limit guarantees the group, so nothing is left to a call to refuse.

**Tankun's words.** On measuring, which the design session wrote with `in` before seeing that D148 had renamed it
`to`, asked "That's D122's own rule, "only a unit of the value's own group measures it", checked once in the body.",
the owner chose: "Y"

## D222. Generic records and `one_of`s

2026-12-01.

**Chosen.** A record or a `one_of` can be generic, as a procedure is (D161), the way Wax's own `Maybe` is:

```
record Pair<?A: any.type, ?B: any.type>
    first: ?A
    second: ?B

    proc swapped[pair: Pair<?A, ?B>] -> Pair<?B, ?A>
        return Pair[first: pair.second, second: pair.first]
    end
end

one_of Result<?Value: any.type>
    ok[value: ?Value]
    failed[reason: Text]
end

p: _ = Pair[first: 1, second: "Ann"]               // Pair<Int, Text>, worked out
lost: Result<Int> = Result.failed[reason: "lost"]  // nothing says ?Value, so the type is written
```

- **The parameters go in `< >` after the name,** each saying what it takes (D219), as a procedure's do; a unit to be
  filled in works the same way, as `record Timer<?U: time>` with `left: Float[unit: ?U]` (D218).
- **Making a value never writes the types where its fields say them,** as a call never does (D161). Where nothing
  does, the name's written type says them, as `empty: List<Int> = []` (D209).
- **A type is written with its types in `< >`,** as `Pair<Int, Text>` and `Result<Int>`, as `List<Int>` is.
- **Its methods use its parameters** (D164), as `swapped` does `?A` and `?B`.

**Weighed.**
- Generic procedures only, as until now. A script couldn't write its own `Result`, `Pair` or `Timer`, while Wax's own
  `Maybe` is generic.

**Why this won.** A script's types can be as general as Wax's own, in the same syntax as its generic procedures.

**Tankun's words.** "That's too little, we gotta add more work", then, asked "Go with that?", the owner chose: "Y"

## D223. A method that changes its value works anywhere a change can reach

2026-12-01.

**Chosen.** A method whose first parameter is `mut` (D165) can be called on any place a change can already reach
(D62), not only on a variable: a field, a list's item, and any depth of them, as Wax's own `add` already is at the end
of a chain, as `goblin.items.add("Gem")`:

```
enemies[pos: 1].take_damage(12)
party.leader.take_damage(3)
```

- **When the method ends, the value goes back into that exact place,** as an `=` there would put it.
- **The variable the chain starts from must be mutable,** as for any change through it (D62).
- **A `Dict` key partway along is refused,** as D62 has it, since a missing key would leave nowhere to put the value
  back.
- **D165's lending covers the whole variable:** while `enemies` is lent to the method, nothing in the call can reach
  `enemies` directly.

**Weighed.**
- Methods only on a variable, as D165 stopped. A list's enemy would have to be taken out, changed, and put back by
  hand.

**Why this won.** A script's own methods change a value wherever Wax's own `add` can, under the same rules.

**Tankun's words.** On methods that change a field or a list item, asked "So my recommendation is that **a `mut`
method works anywhere a change can already reach** (D62):", the owner chose: "Y"

## D224. A method that changes its value and fails leaves it as it was

2026-12-01.

**Chosen.** When a method whose first parameter is `mut` (D165, D223) fails (D44), the variable or place it was lent
holds exactly what it held before the call: all or nothing. The method works on its own value, which goes back only
when it finishes.

```
record Enemy
    name: Text
    hp: Int

    proc hit_hard[mut enemy: Enemy, amount: Int] ! [too_much]
        enemy.hp = _ - amount
        if enemy.hp < 0
            fail too_much
        end
    end
end

mut goblin: _ = Enemy[name: "Gob", hp: 30]
goblin.hit_hard(50) ?? ignore      // fails: goblin.hp is still 30
goblin.hit_hard(10) ?? ignore      // goblin.hp is 20
```

It costs a copy only where a method that can fail changes a value, which then can't be changed in place; one that
can't fail still changes it in place, as now.

**Weighed.**
- Keeping whatever the method had changed before failing, as Python, Go and Java do. No copy, and work done before the
  failure stays, but after a failure a reader can't tell what the value holds without reading the method.

**Why this won.** A failure always means nothing happened, so whatever handles it, a `??` or a handler, knows what it
holds.

**Tankun's words.** "What is the benefit of 2?", then, asked "Go with all-or-nothing?", the owner chose: "Y"

## D225. Any procedure can take `mut` parameters, with nothing written at the call

2026-12-01.

**Chosen.** Any parameter of any procedure can be `mut`, not only a method's first (D165). When the procedure ends,
the parameter's value goes back into what the caller gave, under D165's, D223's and D224's rules: it must be a mutable
variable or a place a change can reach; nothing else in the call can reach it while it's lent; and a procedure that
fails leaves it as it was.

```
proc heal[mut target: Enemy, potion: Int]
    labels [potion as with]
    target.hp = _ + potion
end

proc swap_hp[mut a: Enemy, mut b: Enemy]
    old: _ = a.hp
    a.hp = b.hp
    b.hp = old
end

heal(goblin, with: 5)
swap_hp(goblin, orc)
```

Nothing is written at the call. The procedure's name and its labels say what changes, as nobody reads `heal(goblin,
with: potion)` as healing the potion, and the editor marks each argument that can change, as D52 has it mark a line
that can pause.

**Weighed.**
- `mut` written at the call too, as `heal(mut goblin, with: potion)`, as Swift writes `&goblin`, which the design
  session first recommended. It's a word about how a value moves, which Wax leaves to the compiler, writing no `copy`
  or `share` (Unio D130), and labels already say it.
- No `mut` parameters outside methods, with a new value given back, as `goblin = heal(goblin, with: 5)`. A procedure
  changing two things, as `swap_hp`, couldn't be written.

**Why this won.** A procedure can change what it's given as a method can, the call reads as a sentence, and the
editor shows what may change without a word for it in the code.

**Tankun's words.** "Why marked at the call?", "It's a little more of ownership, though, and we didn't have`share` or
`copy`", "`heal(goblin, potion)`
Labels can help, also who expects a potion to get healed?", then, asked "Go with that?", the owner chose: "Y"

## D226. A host calls a method by its type and name, and a generic procedure as a script does

2026-12-01.

**Chosen.** A host's calls into a script (D4, D48) reach its methods and generic procedures:
- **A method is called by its type and name,** as `"Enemy.take_damage"`, with the value it's called on given first,
  as a script gives it before the dot (D164).
- **When a parameter is `mut`** (D165, D225), the host gets each changed value back with the result, since a host
  only ever holds copies of a script's values (D15).
- **A generic procedure's types are filled in by the host's arguments,** as a script's call fills them in (D161,
  D219). A call whose types don't meet what a parameter takes is refused with an error, never a crash (D48).

How the host's side is written in Rust and in C is the building session's to choose.

**Weighed.**
- Only plain procedures callable by a host, as D48 came before methods and generics. A host would need a plain
  procedure written in the script for every method and generic it wants to reach.

**Why this won.** Whatever a script can call, its host can, checked the same way.

**Tankun's words.** On a host calling a script's methods and generic procedures, asked "Go with that?", the owner
chose: "Y"

## D227. A unit never changes which number types mix: an `Int` with a unit goes into a `Float` only written out

2026-12-01.

**Chosen.** A number with a unit follows the same rule as one without (D116, Unio D162): it becomes a bigger type by
itself only where it always fits exactly, so `Int[unit: secs]` goes into `Decimal[unit: secs]` by itself, and into
`Float[unit: secs]` only written out, as `2.0 secs` or `be.Float(…)`. So `wait(2 secs)`, where `wait` takes
`Float[unit: secs]`, is refused, with `wait(2.0 secs)` as the fix. D120's converting by itself when exact stays about
units of one group, as `ms` into `secs`, not about number types.

**Weighed.**
- An `Int` with a unit going into a `Float` with one by itself whenever exact, which the design session recommended
  when first asked. `Int` and `Float` mix quietly nowhere else, and a unit would make one exception.

**Why this won.** One rule says which number types mix, with a unit or without.

**Tankun's words.** On an `Int` with a unit where a `Float` with one is wanted, Tankun: "Is that consistent?", then,
asked "A unit never changes which number types mix, and D120's "when exact" stays about converting between units, like
`ms` to `secs`.", the owner chose: "Y"

## D228. Wax takes Flint's brackets: `()` for procedures, `{}` for contents, `#{}` to fill text, and a spaced `:` for types

2026-12-15.

**Chosen.** Wax's brackets follow Flint's rule (Flint D3, D5, D38), each with one job:

| | Before | Now |
|---|---|---|
| A procedure's parameters | `proc find[enemies: …]` | `proc find(enemies : …)` |
| A list's contents | `[goblin, orc]` | `{goblin, orc}` |
| A record's or a case's values | `Enemy[name: "Gob", hp: 30]` | `Enemy{name: "Gob", hp: 30}` |
| `labels` and `defaults` | `labels [amount as by]` | `labels {amount as by}` |
| Filling text | `"{goblin.hp}"` | `"#{goblin.hp}"` |
| Reaching in, and a type's settings | `xs[pos: 1]`, `Float[unit: secs]` | the same |
| A generic's types | `List<Enemy>` | the same |

- **`()` is a procedure's:** its parameters, and its arguments at a call, which already wrote `()` (D60).
- **`{}` holds list-like contents:** a list's items, a record's or a case's values, a `Dict`'s pairs, and the pairs
  of `labels` and `defaults`.
- **Text fills only `#{…}`,** so a plain `{` in text is just a brace (replacing D75's `\{`).
- **A type is given with a spaced `:`,** as `name : Text`, and a value with a tight one, as `by: 10` and
  `name: "Gob"`: fields, parameters and made names are all spaced.

```
record Enemy
    name : Text
    hp : Int

    proc take_damage(mut enemy : Enemy, amount : Int)
        enemy.hp = max(_ - amount, 0)
    end
end

mut goblin : _ = Enemy{name: "Gob", hp: 30}
goblin.take_damage(12)
party : _ = {goblin, Enemy{name: "Orc", hp: 50}}
show_msg("#{goblin.name} has #{goblin.hp} hp")
```

Still to settle with it: D88's grouped parameters, whose spaced `:` meant a group's type (settled by D229); grouping
maths with `( )` (settled by D230); how a `one_of`'s case declares its values (settled by D231); and the forms that
used `[ ]` for a list, as `handles [ … ]` (settled by D232), `meets [ … ]` and `range[ … ]`.

**Weighed.**
- Wax's brackets as they were, where `[ ]` held parameters, lists, records and labels alike, and `{ }` filled text.

**Why this won.** Wax and Flint read alike, and each bracket has one job.

**Tankun's words.** His version of the design session's example, has code, "The space was just to make it not look
like label", then, asked "So, two parts: the whole bracket table from before, plus a spaced `:` wherever a type is
given. Is that what you mean?", the owner chose: "Y"

(Changed by D230: text fills plain `{…}` again, as D75 has it, and `( )` groups maths unmarked; both are named as the bracket rule's exceptions.)

## D229. No grouped parameters: each parameter gives its own type

2026-12-15.

**Chosen.** Every parameter gives its own type, with D228's spaced `:`, replacing D88's groups:

```
proc heal(hp : Int, amount : Int, times : Int)
proc hit(hp : Int, amount : Int, by : Text)
proc greet(name : Text)
```

**Weighed.**
- Keeping D88's groups, as `(hp, amount, times : Int)`. D228 spaces every type's `:`, so a group's no longer looks
  unlike one name's, and `amount, times : Int` can read as `times`'s type alone.
- A group's type after a plain space, as Go's `a, b int`, so `(hp, amount Int, by : Text)`: two ways to give a type.

**Why this won.** One way to give a parameter its type, read the same in every header.

**Tankun's words.** "Wait, Enemy[] or {}?", "Make group just a blank space?", "Not what I meant.

```
proc heal(hp, amount, times Int)
proc hit(hp amount : Int, by : Text)
proc greet(name : Text)
```", "Let me see no group", then, asked "Every parameter gives its own type with ` : `, so there's one form to learn and
nothing to misread.", the owner chose: "Honestly? My taste just doesn't like yes group that much"

## D230. Grouping maths and filling text are the bracket rule's two exceptions, named in the design, unmarked in code

2026-12-15.

**Chosen.** Two jobs break D228's one-job-per-bracket rule, and Wax writes both with no mark, unlike Flint (Flint D3,
D5):
- **`( )` groups maths,** as `(a + b) to ms` (D8, Unio D72, D149). A `(` straight after a name is a call; anywhere
  else it groups.
- **Text fills plain `{…}`,** as D75 has it, with `\{` for a brace as itself, in place of D228's `#{…}`.

The standard and the docs name them as the bracket rule's two exceptions where the rule is stated, so a reader learns
the rule and both exceptions together.

```
total_ms : _ = (a + b) to ms
show_msg("{goblin.name} has {goblin.hp} hp")
```

**Weighed.**
- Marking both with `#`, as Flint does: `#(a + b)` and `"#{goblin.hp}"`. A mark on most lines of a script, where
  Wax's readers are modders, often new to programming, for whom `(a + b)` and `"{name}"` are what every tutorial
  shows.

**Why this won.** Wax is a scripting language: its two commonest exceptions stay as people already write them, and
the design still says plainly that they're exceptions.

**Tankun's words.** "Let me see marked exceptions vs none", "You have to incl print too, lol", "It's a scripting lang,
hm", then, asked "Go with that?", the owner chose: "Y, but we are gonna mark them as exceptions in design"

## D231. A `one_of`'s cases list their parts in `{}`: declared, made, and taken out

2026-12-15.

**Chosen.** Under D228, a case's values are in `{}` wherever they appear:

```
one_of Event
    idle
    hurt{amount : Int}
    healed{amount : Int, by : Text}
end

hit : _ = Event.hurt{amount: 5}

match hit
    case hurt{amount}
        hp = hp - amount
    case healed{amount, by}
        hp = hp + amount
    case idle
end
```

- **Declaring:** `hurt{amount : Int}`, each field's type behind a spaced `:` (D228).
- **Making one:** `Event.hurt{amount: 5}`, each value behind a tight `:`.
- **Taking them out:** `case hurt{amount}`, the names alone, as D61 has a case take out only what it reads.

`{}` holds the parts of something, listed: a list's items, a record's or a case's values or fields, pairs, or names
taken back out. `[]` describes which one, by labelled values: a type's settings, or a value's part. Text's `{name}` and
grouping's `( )` are the exceptions (D230).

**Weighed.**
- `[]` for cases, as before D228: `hurt[amount: Int]` and `case hurt[amount]`, unlike the case's values,
  `Event.hurt{amount: 5}`.

**Why this won.** One bracket for a case's parts, in every place they appear.

**Tankun's words.** "What's the umbr rule for `{}`?", "What about `[]`?", "Back to Q", then, asked "Declaring, making
and taking out all list the case's parts in `{}`, which is the umbrella you just checked.", the owner chose: "Y"

## D232. A list after a word goes in `{}`, and `range` is called with `()`

2026-12-15.

**Chosen.** The forms that used `[ ]` for something other than describing follow D228's umbrellas:
- **A list after a word is a list of parts, in `{}`:** `handles {load_level}` (D110), `meets {Scored}` (D167),
  `labels.any_order {…}`, a `.d.wax` file's `scripts {"enemies/*.wax"}` (D192), and a procedure's failures after `!`,
  as `! {not_found}` (D45).
- **`range` is a built-in that gives back a run of numbers, so it's called with `()`:**
  `range(from: 1, to: 3)` (D22, D99).

```
for_each i in range(from: 1, to: 3)
    show_msg("{i}")
end
```

**Why this won.** `{}` lists parts, `()` calls, and `[]` only describes, with nothing left over.

**Tankun's words.** On the forms left over from D228, asked "Go with that?", the owner chose: "Y"

## D233. Methods are called with `|>`, which always gives the value on its left as the first argument

2026-12-19.

**Chosen.** Wax takes Flint's `|>` for methods (Flint D37), replacing D164's dot:
- **`|>` has one meaning: the value on its left is the first argument of the call on its right,** for a method and a
  plain procedure alike, so a method call and a slide (D22) are the same thing.
- **A method is called only with `|>`,** never with a dot. One with nothing else to give is written bare, as a slide's
  steps are:

```
goblin |> take_damage(12)
bag |> add("Gem")
stock |> remove(key: "sword") ?? ignore
alive : _ = goblin |> is_alive
enemies[pos: 1] |> take_damage(12)
```

- **`.` only goes into a word** (D110): fields, as `goblin.hp`; families and narrowings, as `spawn.boss("dragon")` and
  `be.Text`; units, as `.point`; and facts read with no call, as `.len`. None of these is a method call.
- **Plain procedures stay as D22 has them:** one or two calls are written as calls, and three or more as a slide.
- **A statement with two or more `|>` ends with `;`,** widening D180 from slides to method chains:
  `goblin |> hit(5) |> heal(2);`. A statement with a single `|>`, as `goblin |> take_damage(12)`, needs none. D180's
  and D181's rules for splitting stay as they are.

Everything else about methods stands: they're `proc`s inside their record or `one_of` (D164), a method that changes its
value marks its first parameter `mut` (D165), works on any place a change can reach (D223), and changes nothing if it
fails (D224). A host still calls one by its type and name (D226).

**Weighed.**
- Keeping the dot for methods and `|>` only for slides, which the design session recommended. Flint needed `|>` to
  drop its `.#` exception (Flint D13), while Wax's `.` going into a word (D110) already covered a method, and `|>`
  already meant a slide.
- A `;` after every statement holding a `|>`, as D180 has it for slides. Every method call would end in one.

**Why this won.** Tankun's choice: the house languages look alike (as Cyborg's D489 took Flint's brackets), a method's
value comes first and reads left to right, and `.` is left with one job.

**Tankun's words.** Tankun: "Good afternoon. Send it, also we should take Flint's `|>`?" On whether to keep the dot
instead, as the design session recommended, Tankun: "No, change to Flint. Also, message Cyborg Design Claude about that
too as a suggestion from me. Oh, you message though." Asked "Go with that?", the owner chose: "Y"

(A slip in the example, found by Wax Ngin1 Claude: `goblin |> hit(5) |> heal(2);` works only where `hit` gives back a value for
`heal`. A `mut` method that gives nothing back can't be chained.)

## D234. The engine is NginSeal again

2026-12-19.

**Chosen.** Tankun's 2D engine for Wax is called **NginSeal**, as its own D1 and D2 first named it, changing D183's
NginWax. Sealing wax makes a seal, so Wax scripts run inside NginSeal, and the name says what the engine does: a game's
scripts run sealed off, touching only what the host opens to them (D11). Its folder, README and repository,
`Soclets/NginSeal`, already carry the name. Ngin1 keeps its name, as Wax's first official interpreter (D178).

**Weighed.**
- NginWax (D183), matching the language's name. It says which language the engine runs, but nothing about the engine.
- The cost of NginSeal: Seal was Wax's name before D183, so the engine's name could suggest a language called Seal.
  Wax was renamed before any public release, so few people ever knew it as Seal.

**Tankun's words.** Tankun: "Kinda want to rename NginWax to NginSeal, since it's a sealed game engine" Asked "The
engine is NginSeal again, changing D183?", the owner chose: "Y, and put prompt on clip"

## D235. Changing a name that doesn't exist says so, with no `fix:`

2026-12-21.

**Chosen.** `name = value` where no variable `name` exists is still refused (D209), but its message says what's wrong
instead of offering a fix, and the way to make a new variable moves to `why:`:

```
refused: game.wax:2:1, line 2 column 1
 2 | scroe = score + 5
   | ^^^^^
 what:    there's no variable `scroe` to change
 why:     `name = value` changes a mutable variable. Making a new one writes its type, or `_`, as `scroe : _ = score + 5`.
```

A `fix:` stands in place of `what:` only when there's exactly one fix (Unio D54, taken by D26). Here there are two,
correcting a misspelled name and making a new variable, and Wax can't know which was meant.

**Weighed.**
- `scroe : _ = score + 5` as the fix, as D209 had it. For a typo, following it keeps the typo and leads to a second
  refusal, that `scroe` is never used. Mult's Claude found this, trying Wax with Mult.
- "Did you mean `score`?", as Mult's Claude suggested. It's a guess, and a wrong guess is worse than none (Unio D54).
- The cost: a writer who did want a new variable no longer gets it as a fix to click, only its form in `why:`.

**Why this won.** The message points at the misspelled name, says only what's certain, and still shows how to make a
new variable.

**Tankun's words.** Asked "Change D209's message to say there's no variable `scroe`, with no `fix:`?", the owner chose:
"Y"

## D236. "Never used" and "never changed" wait until nothing else is refused

2026-12-21.

**Chosen.** When a script is loaded, the refusals for a name that's never used (D2, D3, D86) and a `mut` name that's
never changed (D135) are shown only when nothing else in the script is refused. A misspelled name in `scroe = score + 5`
gives one message, about `scroe` (D235), and not also that `score` is never changed, which only looks true because the
line that changes it is misspelled.
- **Nothing unsafe gets through:** the script is refused either way, and both checks still have to pass before it runs.
  Holding a message back changes when it's shown, never whether it's checked.
- **The editor keeps D206 and D207:** its marks for unused names stay as they are, since holding them back there would
  make them flicker whenever a line is half typed.

**Weighed.**
- Showing every refusal at once, as before. The false one comes first, with a fix that takes `mut` away from a variable
  that needs it.
- The cost: a script with a really unused name and another mistake shows the unused name a run later.

**Why this won.** Both checks read the whole script to find a use or a change, so they're only sure once every line in
it is understood.

**Tankun's words.** Tankun: "Still not unsafe?" Asked "When running a script, hold those two until everything else is
fixed?", the owner chose: "Y"

## D237. `=` is for good, and `<-` puts a value into a name that can change

2026-12-21.

**Chosen.** Making and changing names no longer share `=`, as in Cyborg (its D495):
- **`=` says what a name is, for good:** `max_hp : _ = 30`, `unused saved : _ = save(game) ?? 0`. It's also what a
  definition uses, as `_::dollars = 100 cents`.
- **`<-` puts a value into a name that can change,** both where a `mut` name is made and wherever it, or any part of it,
  is changed:

```
max_hp : _ = 30
mut hp : _ <- 30
hp <- 20
hp <- _ - 1
goblin.hp <- 10
stock[key: "potion"] <- 4
```

- **A mismatch is refused:** `mut hp : _ = 30`, `hp : _ <- 30` with no `mut`, and `hp = 20` for a change. Where `hp`
  exists and is `mut`, the last has exactly one fix, `hp <- 20`; the others get a `fix:` only where there's exactly one
  (D235).
- **`<-` has a space on each side,** as every operator has (D63), so `hp <-5` is refused, and `hp < -5` compares.
- **D235's message** keeps its `what:`, and its `why:` begins "`name <- value` changes a mutable variable".

`mut` stays, written once where the name is made. Without it, `hp : _ <- 30` and `hp : _ = 30` would differ by one
symbol. This changes the spelling D2 and D209 gave to changing a name, and nothing about when a change is allowed.

**Weighed.**
- `=` for both, as before. In maths `=` never means "becomes", so `hp = hp - 1` reads as something that can't be true.
- The cost: `hp = 20` is what Lua and JavaScript write, and many scripts will come from people used to them. The refusal
  shows the fix.
- `immut` on every name that never changes, as Cyborg took the same day (its D499). `=` already says it.

**Why this won.** The symbol alone shows whether a line fixes a value or changes one, and `=` means what it means in
maths. It's Cyborg's rule too, so one habit serves both.

**Tankun's words.** Tankun: "Wait, so that means Wax hasn't taken the Cyborg `=` v. `<-` yet? Oh fuck, msg Cyborg to
ask" Tankun: "Did Wax swicth yet?" Asked "Switch Wax to `=` for good and `<-` for change?", the owner chose: "Y"

## D238. `range` is gone: `for` counts, and a list is written out or built

2026-12-22.

**Chosen.** Wax has no `range`, replacing D99 and the part of D172 and D232 that kept it. Counting is `for`'s job, as it
has been since D172. A short run of numbers is written out, as `{1, 2, 3}`, and a long one is built:

```
mut seats : List<Int> <- {}
for i from 1 to player_count
    seats |> add(i)
end
```

`for_each i in range(from: 1, to: 3)`, as other languages count, is still refused with `for i from 1 to 3` as the fix.
`range` is an ordinary name now, which a script can use for a procedure of its own.

**Weighed.**
- Keeping it for a list of numbers in a row, all that D172 left it. That's rare, none of the 44 tests use it, and it's
  easy to write in a loop, where it's refused, as D232's own example did.
- The cost: a long list of numbers takes a loop of its own.

**Why this won.** It came from Unio to count, and nothing counts with it any more. Friend, which has Wax's loops, leaves
it out too (Friend D23).

**Tankun's words.** Tankun: "Why does Wax have it" Asked "Drop `range` from Wax?", the owner chose: "Y. And I have a big
Wax ty revision in mind rn."

## D239. A name never has its type written, only its limits

2026-12-22.

**Chosen.**

> **You never write a type on a name. Limits go right after it.**

```
hp = 30
names = {"Mia", "Bo"}
mut stock <- {"sword": 1}

mut hp_left[min: 0] <- 30
mut bag[len.max: 10] <- {}
board[len: 64] = {all: 0}
```

- **Wax still works every type out before the script runs, and checks it just as strictly.** `hp + names` is refused
  before anything runs, and nothing gets slower.
- **An empty `{}` takes its type from its first use:** after `bag |> add("Gem")`, `bag |> add(5)` is refused, pointing
  back at the first. Where nothing in the script ever needs the type, nothing has to say it.
- **Limits are labelled, in `[ ]` right after the name,** as D228's rule has it. It's never mistaken for picking an
  item: `mut` or `=` always makes a name, and the labels differ.

This replaces D209's `_` or type on every new name, and D30's and D82's written types on names. `_` keeps its other
places (D179). Parameters and a record's fields keep their types for now: they have no value to work one out from.

**Weighed.**
- D209, where Tankun had a missing type never quietly mean "work it out". One of its reasons went with D237: `=` makes
  and `<-` changes, so a line can't be read both ways. And Wax is for scripts, mostly by people coming from Lua, where
  feeling light counts for more.
- A type allowed for "something special", such as a limit, as the design session proposed. The limit is the only new
  thing being said, so it's all that's written.
- Gradual types, as Python has, where a missing type isn't checked. That would be slower, and miss bugs.

**Why this won.** Tankun's three aims: it feels light to write, runs about as fast as before, and catches bugs before
the script runs.

**Tankun's words.** Their sketch, has code. Tankun: "I don't know static anyways. So fuck what I said abt static. Just
stay around the same speed rn, catch bugs, yk" Tankun: "Why not just write the limit, instead of the ty?" Asked "Take
them?", the owner chose: "Y"

## D240. `exactly 4.99` is a number that must be exact

2026-12-22.

**Chosen.** `exactly` in front of a written number makes it a `Decimal` (D116), exactly as written, beside `~`, which
makes a `Float` that's only close:

```
// roughly 4.99
chance = ~4.99

// exactly 4.99
mut gold <- exactly 4.99
gold <- _ + 0.01
```

- **It goes only in front of a number written out.** One already in a name is turned into a `Decimal` with `be.`, which
  can fail (D116, D126).
- **After that Wax knows:** a number written beside a `Decimal` takes its type (D119).
- **`4.99` on its own is still refused,** and its message offers both.

**Weighed.**
- `gold : Decimal = 4.99`, which D239 no longer allows.
- `be.Decimal(4.99)`, which the design session proposed. It reads `4.99` as a `Float` first, and a writer has to know
  what a decimal is. `exactly` says what's wanted.

**Tankun's words.** Tankun: "What's `~` in Wax?" Tankun: "Or just something infront of val? Like `exactly`" Asked "Take
them?", the owner chose: "Y"

## D241. Messages describe a built-in value by how it's written

2026-12-22.

**Chosen.** A message says what a value is by how it's written, not by its type's name, with the technical term in
brackets where it helps:

```
refused: shop.wax:1:13, line 1 column 13
 1 | mut gold <- 4.99
   |             ^^^^
 what:    `4.99` can't be stored exactly; it becomes 4.990000000000000213…
 why:     a number written with a point (IEEE 754 binary64) is stored in halves, quarters, eighths and so on. `1.0` and
          `0.5` fit exactly, but `0.1` and `4.99` don't. Write `~4.99` if close is enough, or `exactly 4.99` if it must
          be exact, such as money.
```

- **A built-in type is described:** a whole number, like `5`; a number written with a point, like `1.0`; text in
  quotes, like `"hi"`; a list, like `{1, 2, 3}`; pairs, like `{"sword": 1}`.
- **A script's own types go by their names,** as in "`goblin` is an `Enemy`", since the writer made them up.

This changes how D26's and D54's messages are worded, not their layout.

**Why this won.** A writer who never writes `Float` (D239) can't be expected to know it, and can see in their own code
what a message describes.

**Tankun's words.** The message about citing names, has code. The message quoting the design session's draft, has code.
Tankun: "Hm, what about records?" Asked "Take them?", the owner chose: "Y"

(Changed by D242: the type's name, and what it's based on, follow the description in brackets.)

## D242. A message gives a type's name and what it's based on, in brackets after the description

2026-12-22.

**Chosen.** A message still describes a built-in value by how it's written (D241), and then names its type and the
standard behind it, in brackets:

```
refused: goblin.wax:9:8, line 9 column 8
 9 | on_hit("five")
   |        ^^^^^^
 what:    `"five"` is text in quotes (`Text`, Unicode 17 in UTF-8), but `amount` takes a whole number, like `5` (`Int`,
          64-bit two's complement)
 because: line 4 says so
 4 | proc on_hit(amount : Int)
   |             ^^^^^^^^^^^^
```

| Described as | In brackets |
|---|---|
| a whole number, like `5` | `Int`, 64-bit two's complement |
| a number written with a point, like `1.0` | `Float`, IEEE 754 binary64 |
| an exact number, like `exactly 4.99` | `Decimal`, IEEE 754 decimal128 |
| text in quotes, like `"hi"` | `Text`, Unicode 17 in UTF-8 |
| true or false | `Bool` |
| a list, like `{1, 2, 3}` | `List` |
| pairs, like `{"sword": 1}` | `Dict` |

- **The Unicode version is the one Wax pins** (D65), so it changes when that does.
- **A type with no standard behind it has only its name,** and a script's own types go by their names alone (D241).

**Not decided.** Whether a record's fields and a procedure's parameters still have their types written. The example
shows them as they are today.

**Weighed.**
- The description alone, as D241 had it. A beginner would never learn the type's name, and someone who knows it would
  have to work out which type was meant.
- "Unicode" alone for `Text`. It says which characters exist, not how they're stored, as UTF-8 does.
- The cost: longer messages, though the brackets always come last and are easy to skip.

**Tankun's words.** Tankun: "So, do the err msgs have ty" Tankun: "It should say the ty in err msg too, along with which
std thingy the ty is based on" Tankun: "Unicode's what?" Asked "Take that list?", the owner chose: "Y, but not rec nor
proc ty yet"

## D243. One whole number, `Int`, that grows past 64 bits when it needs to, if it stays about as fast

2026-12-22.

**Chosen.** There's one kind of whole number, `Int`, and it never overflows. One that fits in 64 bits is stored as it is
today, and one that doesn't becomes as many bits as it needs, going back to 64 bits when it fits again:

```
mut score <- 9_223_372_036_854_775_807

// more than 64 bits
score <- _ + 1

// 64 bits again
score <- _ - 1
```

- **A script can't tell which it has:** maths, `eq`, showing and limits work the same on both, and the results are the
  same on every machine (D50).
- **`HugeInt` goes** (D115, D188), and with it `be.Int`'s `too_big` for one.
- **A number too big for the host's `i64` fails at the door,** with a message saying so.
- **In messages it's "`Int`, any size"** (D242).
- **It's bound to its speed.** Wax Ngin1 Claude measures it on `bench/`'s programs first. It goes in only if whole-number
  maths stays about as fast as now; if it doesn't, this comes back to Tankun with the numbers. Until then the standard
  keeps D46's failed check (Unio D46) and `HugeInt`.

**Not decided.** Whether `Decimal` grows the same way in place of `HugeDecimal`.

**Weighed.**
- `HugeInt` as its own type, turned into from an `Int` by itself (D115). A writer has to know it exists and choose it
  before it's needed, as in a clicker game, and passing nine quintillion without it stops the script.
- `Int` turning into `HugeInt` on overflow, as Tankun first put it. A name would change its type while the script runs;
  one type stored two ways comes to the same for a writer.
- The costs: each number has to carry which way it's stored, which is what's measured, and a loop that keeps doubling
  now ends at the memory cap (D14), later than an overflow would have stopped it.

**Tankun's words.** First in the sketch D239 comes from. Tankun: "So, it's `i64` when not overflow yet, and promoted to bigint when
overflow?" Asked "One whole number that works like that, as long as Ngin1 finds it stays about as fast?", the owner
chose: "Y"

(Measured on 2026-12-22, and it's in: across 62 benchmark rows the worst was 3.0% slower, inside D251's bar, and `fib(32)`
got 5.6% faster. The standard follows from here.)

## D244. Every kind of number can have a unit, a `Decimal` too

2026-12-22.

**Chosen.** A `Decimal` or `HugeDecimal` can carry a unit, as an `Int` or a `Float` can (D111), written after the number:

```
price = exactly 4.99 dollars
```

A unit never changes which number types mix (D227), and dividing follows the `Decimal`'s own rules (D116). This was left
open, and D227's example already assumed it.

**Weighed.**
- Units on `Int` and `Float` only. Money is the main reason for an exact number, and a price would then be either exact
  or checked against being added to something else, never both.

**Tankun's words.** Asked "Can exact numbers have units?", the owner chose: "Y"

## D245. A type is written as the plainest value of its kind, after a spaced ` : `

2026-12-22. (D247 puts it in backticks instead of after a ` : `, and takes `->` away.)

**Chosen.**

> **Where Wax needs a type, write the plainest value of that kind. A spaced ` : ` means "this kind", not "this value".**

```
record Enemy
    name : ""
    hp : 0[min: 0]
    speed : 0.0 px per secs
    loot : {""}[len.max: 3]
end

proc double(a : 0) -> 0
    return a * 2
end

proc find(name : "", enemies : {Enemy}) -> Maybe<Enemy>
```

| Kind | Written |
|---|---|
| a whole number | `0` |
| a number written with a point | `0.0` |
| an exact number | `exactly 0.0` |
| text | `""` |
| true or false | `false` |
| a list of text, and an array of 64 whole numbers | `{""}`, `{0}[len: 64]` |
| pairs, from text to whole numbers | `{"": 0}` |
| a script's own type, and a `Maybe` of one | `Enemy`, `Maybe<Enemy>` |

- **It's needed only where there's no value to show a type:** a procedure's parameters and result, and a record's or a
  case's fields. A name never has one (D239).
- **Only the plainest value is allowed.** `hp : 5` is refused, with `hp : 0` as the fix, so no number there seems to mean
  something.
- **A unit follows the number,** as `0.0 secs`, or `0.0 ?U` in a generic, in place of `Float[unit: secs]` (D111, D218).
  Limits follow the kind in `[ ]` (D107, D73).
- **Built-in types' names stay in messages** (D242) and in the docs. `Maybe`, and a script's own types, go by their names
  in scripts too. This replaces `List<…>`, `Array<…>[…]` and D31's and D32's `Dict<key: …, value: …>` where a type is
  written.

**Not decided.** How a `HugeInt` or a `HugeDecimal` is written, which waits on D243. The names after `be.`, as `be.Int`.

**Weighed.**
- Type names, as `hp : Int`. A writer who never needs a name elsewhere (D239) would learn six of them for this.
- A bare space, as `hp 0`. Nothing would say that `0` is a kind and not a setting. In Friend a bare space works, since
  its types are capitalised words (Friend D7).
- No types there at all. A host calls a script's procedures, so nothing in the script may show what a parameter is, and
  a mistake would be reported somewhere other than the call that made it (D81).
- The cost: `hp : 0` can be misread as a starting value, a space away from `Enemy{hp: 0}`. Neither can cause a bug, since
  each is refused where the other belongs.

**Why this won.** There's one idea to learn in place of six names, and it's how messages already describe a value
(D241).

**Tankun's words.** The sketch and the idea, has code. Tankun: "What do you think would be better? spaced or just bare
space" Asked "Take it, spaced?", the owner chose: "Y"

(Undone by D262: a type is written by its name again.)

## D246. Units cancel when dividing by a rate, and bare `frames` are refused where a fixed time is needed

2026-12-22.

**Chosen.**
- **Dividing by a rate cancels units, as in maths:** an amount in one unit, divided by that unit per another, is an
  amount in the other:

```
fps = 60.0 frames per secs

// 1.5 secs
wait_left = 90.0 frames / fps
```

- **`frames` where a unit with a fixed size is needed is refused at the call,** before the script runs. This is a
  `<?U: time>` procedure that measures `to secs` (D221), called with `90.0 frames`:

```
 what:    a frame has no fixed length, so `show_wait` can't turn it into seconds
 why:     it depends on the frame rate. Divide by it first, as in `90.0 frames / fps`, with `fps` such as `60.0 frames
          per secs`.
```

- **The same holds for any unit with no fixed size,** as `tiles` (D113). A generic that never measures in a named unit
  still takes them.

**Not decided.** Units with no written form, as `px * px`. (Settled by D267.)

**Weighed.**
- Taking 60 frames a second when nothing says. A script would be wrong on every computer that runs at another rate, and
  nobody would be told.
- `secs per frames` only, which already works by multiplying. Nobody says a frame rate that way round.

**Tankun's words.** Tankun: "Wait, why don't they write how many fps?" Asked "Make units cancel, and refuse bare frames
with that message?", the owner chose: "Y"

## D247. A type's plainest value goes in backticks, with no ` : ` or `->`, and `as` turns one type into another

2026-12-22.

**Chosen.**

1. > **A type is the plainest value of its kind, in backticks. One made only of names has none.**
2. > **A type after a name is what it holds. A type after `( )` is what comes out.** There's no ` : ` and no `->`.
3. > **`[ ]` stays as D229 to D232 have it:** right after something, with a label. Friend's `[3] Int` isn't taken.
4. > **`` answer as `0` `` turns a value into another type,** in place of `be.`.

```
record Enemy
    name `""`
    hp `0`[min: 0]
    target Maybe<Enemy>
end

proc is_alive(enemy Enemy) `false`
proc find(name `""`, enemies {Enemy}) Maybe<Enemy>

guess = answer as `0` ?? 0
```

- **Where a type has both names and a value, the backticks go round all of it,** as `` `{"": Enemy}` `` and
  `` `Maybe<0>` ``.
- **D245 stands but for its mark:** the plainest value is still the only one allowed, and types are still needed only on
  parameters, results and fields.
- **It holds in a `\\` type note** (D208) **and a host's description** (D190) too.

**Reopened: the rounding words.** The same yes took `floor`, `ceil` and `round` as built-ins. The design session hadn't
named two decisions against them. D71 and D93 let nothing else use a built-in's name, so no script could have a `round`
or a `floor`, and tests d022 and d172 already have a `round`. Unio D178 turned `round` down by name, since all of them
round. So they're asked about again, and aren't in the standard yet. (Settled by D248: `as.floor` and the rest.)

**Not decided.** How rounding is written (settled by D248). How tightly `as` binds (settled by D249). How a message shows code with backticks in it. How a
group's `handles { … }` lists a conversion (D129; settled by D259).

**Weighed.**
- The spaced ` : ` alone (D245). `hp : 0` is a space away from `Enemy{hp: 0}`, and `-> false` reads as the answer.
- Backticks round every type, `Enemy` included. A capital already says it's a type (D24).
- `ty0`. It's spelled as an ordinary name is.
- `''` in place of backticks, first for a procedure's name, as in `be_type.'0'`. `'0'` is text in Lua, JavaScript and
  Python.
- `be_type(answer, 0)`. A procedure takes any value there, and this one would take only a plainest one.
- Friend's `[ ]`, as `[Text] Int` (Friend D10). `{"": 0}` already looks like the pairs it stands for.
- The costs: backticks are awkward on some keyboards, and `as` also gives a label inside `labels { }` (D42).

**Why this won.** Only what could be taken for a value is marked, and a type looks different from a value everywhere.

**Tankun's words.** The backticks, has code. Tankun: "I think with everything might be too much, because those can't be
confused." "Can we remove `->`? And use Friend's modified bracket rule?" "We need Friend's modified bracket rule for no
`->`, though, just not fully" Asked "Take all four?", the owner chose: "y"

(Looked at again the same day: a spaced ` : ` beside the backticks, as `` hp : `0` ``. It would mark a type twice and give `:`
a second job. Kept without, Tankun: "keep it like that. But honestly? `return enemy.hp > 0` bugs me")

(Changed by D262: types go by their names, after ` : ` and `->`, with no backticks. `as` stays, as `answer as Int`.)

## D248. `a as b` gives `a` in the form `b`, one rule for labels and types, with rounding after a dot

2026-12-22.

**Chosen.**

> **`a as b` gives `a` in the form `b`, and `a` itself doesn't change. If `b` is a name, that's what it's called. If `b`
> is a type, that's what it's turned into.**

```
proc heal(amount `0`)
    labels {amount as by}
    hp <- _ + amount
end

guess = answer as `0` ?? 0
```

- **The two can't be mixed up:** names are lowercase (D24), and a type has backticks or a capital (D247). Neither use is
  an exception, and `labels` stays as D42 has it.
- **A dot after `as` says how to get there,** as `div.floor` does: `as.floor`, `as.ceil`, `as.trunc`, `as.nearest` and
  `as.nearest.even`, which go the way Unio D178 has them. `` 2.75 as.floor `0` `` is 2.
  (Corrected the same day, in D249 too: the examples first had `2.7`, which can't be stored exactly, so it's refused bare.)
- **`` 2.75 as `0` `` is refused,** since nothing says which way, as a bare `be.Int` on a `Float` was (Unio D178).
- **This replaces D247's `floor`, `ceil` and `round`,** which stay free as names.

**Not decided.** How D126's two ways from a `Float` into a `Decimal` are written, `be.Decimal.shown` and
`be.Decimal.nearest` until now (settled by D250).

**Weighed.**
- `floor(2.75)`, `ceil(2.75)` and `round(2.75)`. Shorter, but no script could have a `round` or a `floor` (D71, D93), and
  Unio D178 turned `round` down as a name, since all of them round.
- Leaving `labels`' `as` as a second job with nothing said about it. It would be an exception to D71's one spelling, one
  meaning. D148 turned `as` down for measuring for that reason, before there was one rule for both. Measuring stays
  `to`, which gives how much there is of a unit, not the value in another form.

**Why this won.** One rule covers both uses, and the rounding words are ones Wax already had.

**Tankun's words.** Tankun: "Then conversion `as` would still be an exception. So, we need an umbrella for `as`" Asked
"Take that rule, with `as.floor`, `as.ceil`, `as.nearest`, `as.trunc` and `as.nearest.even` under it?", the owner chose:
"Y"

## D249. `as` has no place in maths' order, so maths next to it needs brackets

2026-12-22.

**Chosen.**

> **`as` has no place in maths' order, so maths next to it needs brackets.**

```
// refused: nothing says which goes first
speed * lives as `0.0`

// allowed
speed * (lives as `0.0`)
(a + b) as.floor `0`
```

- **It's Unio D72's rule,** brackets wherever maths doesn't say which goes first, as `to` already follows it (D149).
- **The refusal shows both ways to write it,** with no `fix:`, since there are two (D235).
- **What already has a place needs none:** a comparison comes after `as`, as in `` if lives as `0.0` > speed ``; a `-` in
  front goes first, so `` -2.75 as.floor `0` `` is -3 (Unio D72); and `??` belongs to what's right before it (Unio D81),
  as in `` answer as `0` ?? 0 ``.

**Weighed.**
- `as` before `*`, as Rust has it, or after all the maths. Either is an order nobody learnt at school.

**Why this won.** `as` and `to` are the same kind of word, and now follow the same rule.

**Tankun's words.** Tankun: "Is it consistent with the grouping rule?" "Not that rule, the design rule that says when to
bracket" Asked "Take it?", the owner chose: "Y"

## D250. A `Float` becomes an exact number with `as.shown` or `as.nearest`

2026-12-22.

**Chosen.** D126's two ways keep their words, after `as` (D248):

```
speed = ~0.1

// what it shows: exactly 0.1
speed as.shown `exactly 0.0`

// what it holds: 0.10000000000000000555…
speed as.nearest `exactly 0.0`
```

- **A bare `` speed as `exactly 0.0` `` is refused,** listing both, as a bare `be.Decimal` was (D126).
- **This is the last of `be.`** No script needs a built-in type's name for anything now.

**Weighed.** Nothing else was weighed: D126 chose the two ways, and D248 says how they're written.

**Tankun's words.** Asked "Take `as.shown` and `as.nearest` for this?", the owner chose: "Opus 5.6 btw. Y"

## D251. The type revision leaves no benchmark more than 5% slower

2026-12-22.

**Chosen.**

> **No benchmark ends up more than 5% slower than before this job, and every goal is still met. That includes loading a
> script, and it's also the bar for the whole number that grows.**

- **It holds for building D235 to D250,** with the build from before run beside the new one on the same machine.
- **It says what D243's "about as fast" means.** Past it, D243 stays out and comes back to Tankun with the numbers.

**Weighed.**
- The goals alone (D57, D142). They compare Wax with other languages, so spectral-norm could take over twice as long and
  still meet its goal, while `fib(32)` has about 1% to spare.
- A bar under 5%. Runs differ by a little anyway, so it could fail with nothing wrong.

**Why this won.** One of Tankun's aims for the revision is that Wax stays around the speed it is now (D239), and nothing
checked it.

**Tankun's words.** Tankun: "What abt the speed goal?" Asked "Add that, with 5%?", the owner chose: "Y"

## D252. `fam` becomes `kinds`, beside `group`

2026-12-22.

**Chosen.**

> **`kinds` holds a word and its kinds, reached with `.`. `group` holds a named set, reached with `::`.**

```
kinds.proc spawn
    spawn(kind `""`)
        show_msg("A {kind} appears")
    end
    spawn.boss(kind `""`)
        show_msg("The boss {kind} appears!")
    end
end
```

- **Only the word changes.** D43's test stands: each member is the word itself, or reads as "a Y kind of X".
- **`group.unit` and `group.handler` stay** (D110, D123). `fam.proc` was the only `fam` left, since handlers moved out in
  D110.
- **The standard says "kind" only for this,** so what D245 to D247 call a type's kind is called its type there.

**Weighed.**
- `fam`, as Unio has it (Unio D41). In plain English a family and a group mean nearly the same, so nothing in the words
  says which is which.

**Why this won.** The word is the rule: what isn't a kind of the word doesn't go in `kinds`. Cyborg took the same word the
same day (its D505), after asking how Wax splits the two.

**Tankun's words.** After Cyborg's message, asked "Take `kinds`, with "kind" kept for this and nothing else?", the owner chose:
"Y"

## D253. A comparison is a value, so it goes anywhere a value can, `return` included

2026-12-22.

**Chosen.**

> **A comparison is a value: it turns into `true` or `false`.**

```
x = 10

// true
compare = x > 5

proc is_alive(enemy Enemy) `false`
    return enemy.hp > 0
end
```

- **`return enemy.hp > 0` gives back the answer,** not the hp.
- **The standard teaches it in this order:** the named answer first, then `return`, saying plainly what comes back.

It already worked this way, with nobody having chosen it. Unio D17 brought comparisons and Unio D57 brought `return`, and
the design session's example in D164 was the first to put them together.

**Weighed.**
- Refusing a comparison right after `return`. Read as English, the line can seem to give back the hp, with a remark, a
  filter or a promise after it. But it would be an exception to `return` taking any value.
- A comparison only where something asks it or names its answer, as after `if`, `=` or a label. That isn't an exception,
  but it also refuses `set_door(keys > 2)` and lists of answers.
- A word in front, `return whether enemy.hp > 0`. One more word to learn, for something rare.

**Why this won.** The line stopped misreading once Tankun saw that a comparison is a value. A refusal would last forever,
for a confusion one example clears up.

**Tankun's words.** Tankun: "Oh shit, I actually thought it was shorthand for a contract" Then their own example, has
code. Asked "Take that, with no new rule?", the owner chose: "Y"

## D254. An exact number never rounds in front of the point, and `HugeDecimal` goes, if it stays about as fast

2026-12-22.

**Chosen.**

> **`exactly` holds the number just as you wrote it. Maths on it stays exact up to 34 digits. Past that, it rounds behind
> the point, never in front.**

- **Up to 34 digits nothing changes:** a `Decimal` is IEEE 754's decimal128 (D116), and `/` rounds as it did.
- **Past 34 digits, the part in front of the point grows,** as an `Int` does (D243), and nothing is kept behind it. So
  `gold <- _ + 1` always counts, where until now it did nothing past 34 digits, and the digits after the 34th showed as
  zeros that weren't worked out.
- **A whole number of any size becomes a `Decimal` exactly,** as D115 has it.
- **`HugeDecimal` goes** (D116), and D155's goals for it.
- **It's bound to D251's bar,** measured first, as D243 was. If it doesn't pass, it comes back to Tankun with the numbers.
- **The standard says plainly where it rounds,** since "exact" alone promises more than any number kept in digits can.

**Weighed.**
- Keeping `HugeDecimal`, written some way of its own. A writer would have to know it exists and choose it before it's
  needed, which is what D243 took away for whole numbers.
- Dropping it and leaving `Decimal` as it was, as the design session first put it. Tankun's promotion is better: big
  numbers went wrong with nothing said.
- Keeping every digit when multiplying. Each multiply by 1.05 adds two digits for good, and a script ran out of steps
  before 2,000 of them in one go. Growing only in front reached 4,578 digits after 216,000, in 0.16 seconds in a Python
  sketch.
- Fractions, the only kind exact for `/` too. They grow with every step as well, and D117 leaves them out.

**Why this won.** An exact number can't be always exact, always fast, and free to multiply and divide at once. This gives
up only digits behind the point, on numbers so big that nobody misses them.

**Tankun's words.** Tankun: "Why not keep?" "No, like promotion" "Wait, didn't you just say it wasn't exact?" "What abt
absurd game money?" Asked "Take it?", the owner chose: "Y"

(Measured 2026-12-25: it passes D251's bar, so it holds and `HugeDecimal` is gone. The numbers are in `PROGRESS.md`.)

## D255. A number can be spelled with `_` between groups of three digits

2026-12-23.

**Chosen.**

```
max_gold = 1_000_000
price = exactly 1_250_000.50
```

- **It's only spelling:** `1_000_000` is the same number as `1000000`, and nobody has to split one.
- **Groups of three,** counted leftwards from the number's end or its point. `10_00_000` is refused, with `1_000_000` as
  the fix.
- **Only in a script.** Wax shows numbers without it, and text such as `"1_000"` still isn't a number.
- **`_` gets no new job by this.**

> **`_` means the one Wax assumes. Inside a name or a number, it's only spelling, like a letter.**

  `show_msg` is one word, and `1_000_000` one number, as the dot in `4.99` isn't the one in `goblin.hp`. This is how D24
  and D179 already had it.

**Not decided.** `_` behind the point.

**Weighed.**
- Leaving it out. D243's example used it by a slip, and Wax refused it. But `1000000` and `10000000` look alike, and
  whole numbers now grow to any size (D243).
- Groups of any size. `1_0000` could be a typo for `10_000` or `1_000`. The cost is that India's `10,00,000` can't be
  written its own way.
- One rule for both, `_` stands for something left out. It was two rules joined by a vague one. Tankun turned it down.

**Why this won.** Big numbers can be read at a glance, and nothing about `_` changes.

**Tankun's words.** Tankun: "Right, it's isn't reslly a separate thing. It's just the same thing. Holy fuck, because
"show_msg". That `_` is in the name" Asked "Allow it, in groups of three?", the owner chose: "Y"

## D256. Every kind of number can have limits, an exact one too

2026-12-23.

**Chosen.**

> **Every kind of number can have limits.**

```
// can't go below 0: the script stops and says why
mut gold[min: 0] <- exactly 4.99

// pulled back to 0 instead
mut gold[min.clamp: 0] <- exactly 4.99
```

All four of D107's limits work on an exact number as they do on the others, on a name, in a field, on a parameter and on
what comes out (D128, D239).

**Weighed.**
- Limits on whole numbers and `Float`s only, as D107 has it. D107 came before Wax had exact numbers, and never dropping
  below 0 is the limit money needs most.

**Why this won.** No exception to learn, as D244 did for units.

**Tankun's words.** Asked "Take it?", the owner chose: "Y"

## D257. `as` changes the type of number and leaves its unit alone

2026-12-23.

**Chosen.**

> **`as` changes the type of number and leaves its unit alone.**

```
left = 5 secs

// 5.0 secs
left as `0.0`

// 2 secs
2.5 secs as.floor `0`

// refused: as doesn't touch units
left as `0.0 secs`
```

- **Each word has its own job:** `as` changes the type, `to` takes the unit off (D148), and multiplying puts one on, as
  `count * 1 secs`.
- **`as` never sets a limit either.** A limit goes on the name (D239), as `` hp[min: 0] = answer as `0` ?? 0 ``.

**Weighed.**
- Measuring first and putting the unit back, `` ((left to secs) as `0.0`) * 1.0 secs ``, as Wax asked for until now.
  D227 already let `be.Float` change a number with a unit.
- `` as `0.0 secs` `` putting a unit on. It would be a second way to do what multiplying does, and on a value that already
  has one it wouldn't say whether it converts. The cost is that typed text becomes seconds in two steps.

**Why this won.** No two of the three words overlap, and a unit never changes how number types behave (D227).

**Tankun's words.** Asked "Take it?", the owner chose: "Y"

## D258. Text can be read as any kind of number, one with a point too

2026-12-23.

**Chosen.**

> **Text can be read as any kind of number.**

```
// 0.75
volume = "0.75" as `0.0` ?? 1.0

// ~0.1: it can't be stored exactly
speed = "0.1" as `0.0` ?? 1.0

// 5.0
speed = "5" as `0.0` ?? 1.0

// fails with not_a_number, so 1.0
speed = "fast" as `0.0` ?? 1.0
```

- **It fails with `not_a_number`,** as reading an exact number does (D126), and so does a number too big for a `Float`.
- **A number a `Float` can't hold exactly gives the nearest one,** where a script has to write `~0.1` (D240). Whoever typed
  the text doesn't know what `~` is.

**Weighed.**
- Leaving it out, as Wax did until now with nobody having chosen it. Text could be read as a whole number and as an exact
  one, and a settings file holds numbers with a point as often as either.

**Why this won.** No kind of number is left out.

**Tankun's words.** Asked "Allow it?", the owner chose: "Y"

## D259. `handles` lists a conversion as `as` with its type

2026-12-23.

**Chosen.**

> **`handles` lists each thing the way it's used, without the values.**

```
group.handler bad_answer
    handles {as `0`}
    _::use_one
        case not_an_int
            show_msg("That's not a number, so I'll use 1")
            instead 1
    end
end

guess = answer as `0` ?? _::use_one
```

- **`load_level("cave")` is listed as `load_level`, and `` answer as `0` `` as `` as `0` ``.** This replaces D129's
  built-in as `be.Int`, which went with D247.
- **The full form works with nothing listed,** as `bad_answer::use_one` (D110).

**Weighed.**
- A bare `as`. Each type fails in its own way, a whole number with `not_an_int` and an exact one with `not_a_number`, so
  it wouldn't say what the group handles. The cost is that a group for every kind of number lists each.

**Why this won.** One rule lists a procedure and a conversion alike.

**Tankun's words.** Asked "Take it?", the owner chose: "Y"

## D260. A symbol that uses its pieces' meanings needs them to mean that everywhere

2026-12-23.

**Chosen.** A rule for designing Wax, the same as Friend's (Friend D30):

> **If a symbol's meaning uses the meaning of its pieces, each piece must mean that wherever else it's used. If it
> doesn't, the pieces mean nothing in it. Either way, a piece doesn't have to exist by itself.**

The test is to say the symbol in words, and see whether a piece shows up in what was said.

- **`!=` and `>=` would break it.** `!=` is "not equal", and in Wax `!` lists failures (D44) and `=` makes a name (D237).
  Wax already writes `not_eq` and `at_least` (Unio D17, D190).
- **Every symbol of several characters Wax has passes:** `<-` is "put into", `|>` "pass along", `::` "from the set", `??` "or
  else use" and `**` "to the power of", and none of them uses a piece.
- **Nothing in Wax changes.**

**Where it comes from.** Tankun came up with it in Cyborg's design session on 2026-12-17, seeing that `!=` reads as "not
equal", which makes `!` mean "not", while `! {…}` lists failures. It was never given a number there. Its first wording,
"read either as one picture or as its parts", didn't say who decides which; saying it in words does.

**Weighed.**
- No rule, as until now. Wax followed it without having it, so nothing would have stopped a later symbol from breaking it.

**Why this won.** It's the reason behind choices Wax had already made.

**Tankun's words.** Tankun: "Does Friend and Wax have Cyborg's symbol seeing rule, it's related to shit like `->` and `!=`"
Tankun: "`'a'` is two, though" Tankun: ""If a symbol's meaning uses the meaning of its pieces, those pieces must mean that
everywhere. If it doesn't, the pieces mean nothing in it." Also, it doesn't force us to have a separate of that piece"
Asked "Take it like that, for Friend and Wax both?", the owner chose: "Y. And I have another before going back to Wx"

(Changed by D261: spaces are part of a symbol, so `!=` and `>=` are allowed by this rule, and still not taken.)

## D261. Spaces are part of a symbol, and being allowed isn't being taken

2026-12-23.

**Chosen.** Wax takes the same two lines as Friend (Friend D32), beside D260:

> **1. A symbol is its marks and the spaces it's written with. If either is different, it's a different symbol, as long as
> mixing them up is always refused.**
>
> **2. Allowed doesn't mean taken. A symbol still has to be the clearest way to say the thing.**

- **Nothing in Wax changes.** `!=` and `>=` are allowed by D260 now, and Wax keeps `not_eq` and `at_least` (Unio D17, D190).
- **Types stay in backticks with nothing in front** (D247). A spaced ` : ` is allowed again by this, and isn't taken.

**Weighed.**
- Leaving spaces out of the rule. Then the `!` in `!=` would count as the one in ` ! {…}`, and Tankun finds them clearly
  different.
- The cost: D260 will rarely refuse anything now, so choosing well is left to the second line.

**Why this won.** A rule says what's possible, and choosing stays with Tankun.

**Tankun's words.** Tankun: "Or... We allow space in that design rule. ` :` should work, and... `!=` and ` ! ` would work too,
fuck! Wait, would the second work?" Tankun: "Allowed doesn't mean we to take it, though. And wait, honestly? I think I was
worrying about `!=` and ` ! {}` too much. They're clearly not the same thing. So, maybe that rule will work, but we just have
to add that we're not forced to use what's allowed" Asked "Take the two, for Friend and Wax both?", the owner chose: "Y"

## D262. A type is written by its name, after ` : ` and `->`, and only where there's no value to see it from

2026-12-23.

**Chosen.**

> **You write a type only where there's no value to see it from.**

```
record Enemy
    name : Text
    hp : Int[min.clamp: 0]
    loot : List<Text>[len.max: 3]

    proc take_damage(mut enemy : Enemy, amount : Int)
        enemy.hp <- _ - amount
    end

    proc is_alive(enemy : Enemy) -> Bool
        return enemy.hp > 0
    end
end

proc roll_dice -> Int
proc load_level(name : Text) -> Int ! {not_found}

// names stay as they are: no types
max_hp = 30
mut gold[min: 0] <- 100

guess = answer as Int ?? 0
whole = 2.75 as.floor Int
```

- **Types go by their names:** `Int`, `Float`, `Decimal`, `Text`, `Bool`, `List<Text>`, `Array<Int>[len: 64]`,
  `Dict<key: Text, value: Int>` (D31), `Maybe<Enemy>`, and a script's own.
- **A spaced ` : ` stands before one, on a parameter and a field,** and `->` before what comes out. A tight `:` still gives a
  value, as `Enemy{hp: 0}`, and one written for the other is refused (D261).
- **A name never has a type** (D239). `hp : Int = 30` is refused, since the 30 shows it.
- **After `as`, a type goes by its name too,** in a `\\` type note (D208), a host's description (D190) and `handles`
  (`handles {as Int}`, D259) as well. What D248 to D250 and D257 say of `as` stands.

This undoes D245, and D247 but for `as`.

**Not decided.** How a number's unit is written in a type. Until it is, it's `Float[unit: secs]`, as before D245 (D111). (Settled
by D265, which keeps it.)

**Weighed.**
- The plainest value in backticks, as `` hp `0` `` (D247). It names no types, but has to be explained before it can be read,
  and Tankun couldn't get past how it looks.
- Whole words, as `procedure take_damage(mutable enemy : Enemy, amount : Integer)`. Clearer to a beginner, but Tankun wants
  Wax quick to write, and it already shortens such words, as `len`, `pos` and `elif`.
- The costs: seven names to learn, and what Ngin1 built for backticks the day before goes. The rest of that work stays.

**Why this won.** It can be read by someone who has never seen Wax, messages already use these names (D242), and Friend
writes them the same way (Friend D34).

**Tankun's words.** The message turning the backticks down, has code. Tankun: "Shit, would the hard work from yesterday's impl
be undone fully?" Tankun: "Wait, so how would the `proc` and vars be written now?" Asked "Take it like this?", the owner
chose: "Y"

## D263. A value's part is written with `'`, as `goblin'hp`, and `.` only makes something more exact

2026-12-23.

**Chosen.** The same as Friend (Friend D29):

> **`a.b` is still an `a`, only more exact. `a'b` is a's b, a part of a value.**

```
proc take_damage(mut enemy : Enemy, amount : Int)
    enemy'hp <- _ - amount
end

show_msg("{goblin'name} has {goblin'hp} hp left")
total = names'len
enemies[pos: 1]'hp <- 10
```

| Mark | Means | As |
|---|---|---|
| `.` | the same thing, more exact | `spawn.boss`, `as.floor`, `Maybe.some`, `len.max` |
| `'` | a's b, a part of a value | `goblin'hp`, `names'len`, `name'len.bytes` |
| `::` | one of a `group`'s members | `level_failed::start_over`, `time::secs` (D110) |

- **Facts are parts too,** a list's or a text's `'len` included, in braces as anywhere.
- **`goblin.hp` is refused,** with `goblin'hp` as the fix, and so is `spawn'boss`.
- **Text keeps its one kind of quotes,** `" "`. A `'` inside a text is only a `'`.

This changes D28 and D110, where `.` read fields and facts as well.

**Weighed.**
- Keeping the dot, as an exception named in the design, as D230 has two. It's what every Lua tutorial shows, and `print'hi'`
  is a call in Lua, so `goblin'hp` can look like a text nobody closed.
- Keeping the dot under one rule for both, "`.` picks one thing, by name, out of what's before it". It covers a `group` too,
  so it needed a second rule saying where a rule has to stop, since `_.backup` could be a handler or a part.
- The costs: `goblin.hp` was one of the few things that carried over from Lua, and editors add a second `'` by themselves,
  which Wax's extension has to turn off.

**Why this won.** Each mark has one job, it reads as English does, and it's Friend's way. Beside what else is new to someone
from Lua, one more mark is little, and this one can be guessed.

**Tankun's words.** Tankun: "Or fuck it, and just use `'`. Also, wait. Before we continue Wax. You said that Friend would have to
use another mark for char?" Tankun: "I know your point is that it could confuse some Lua readers, and it'll take more to
learn.
But uh... Write Lua vs Wax" Asked "So, back to the mark: `goblin'hp`, does it look right to you, and should I take it for
Wax?", the owner chose: "It's great. Why is it called a rec, though"

## D264. Wax is judged against the newest Luau at its best, `-O2`

2026-12-25.

**Chosen.**

> **Wax is judged against the newest Luau at its best, `-O2`.**

This is about D57's goal 1, "faster than Luau's interpreter", on every benchmark. Native code generation stays off, as D57 has
it. Until now `bench/` ran Luau 0.736 with no flags, which is `-O1`.

- **One goal isn't met today:** on the M5, spectral-norm takes Wax 17.3 ms and Luau 0.751 16.1 ms, the least of 20 runs each. The
  other seven programs compared are Wax's, by 14% or more.
- **It comes from the level, not the version:** at `-O2` Luau 0.736 takes 16.3 ms on it, and 26.8 ms at `-O1`.
- **Every version of Luau that's compared against is named with its number and level.**

**Weighed.**
- Luau's default, `-O1`. It's what a plain `luau` command does, but Wax always runs with every optimization on (D17), so it
  would be Wax at its best against Luau at less.
- Staying on 0.736. A goal met against an old version says little to anyone choosing a language now.

**Why this won.** A goal counts only if the other side is at its best too, as D58 has it for programs. Mult's Claude found it,
by running Wax against Luau at `-O2` on another machine.

**Tankun's words.** Tankun: "Why not download?" Tankun: "Welp, sherlock. If it loses against this Luau, we definitely can't make it
lose forever. Down" Asked "Take that?", the owner chose: "Y"

## D265. In a type, a number's unit stays in brackets, as `Float[unit: secs]`

2026-12-25.

**Chosen.** D111's form, now that types go by their names again (D262):

```
record Bullet
    speed : Float[unit: px per secs]
end

proc wait_for(time_left : Float[unit: secs])
proc cooldown<?U: time>(left : Float[unit: ?U], dt : Float[unit: ?U]) -> Float[unit: ?U]

// with a limit, one pair of brackets, unit first
proc fade(time_left : Float[unit: secs, min: 0])
```

**Weighed.**
- `Float secs`, as the value is written, `2.0 secs` (D112). Shorter, but two bare words after a `:` look odd, and nothing says
  that the second is a unit.
- The cost is length, most of all in a generic over units, which a game's maker writes more than a modder does.

**Why this won.** The label says what `secs` is, and `[ ]` keeps its rule with no exceptions (D228).

**Tankun's words.** Tankun: "By summoning, I meant `::` paths" Tankun: "It looks weird, tbh" Asked "Keep it like that?", the
owner chose: "Y"

## D266. `Float` is renamed `BinRat`, for binary rational

2026-12-25.

**Chosen.** Wax's number written with a point is called **`BinRat`**, short for binary rational: a fraction whose bottom number
is a power of two. Nothing else about it changes: it's IEEE 754's binary64, and Rust's `f64`.

```
record Bullet
    speed : BinRat[unit: px per secs]
end

// 1/2 is a binary rational
half = 0.5

// 1/10 isn't, so it's the nearest one
speed = ~0.1

volume = answer as BinRat ?? 1.0
```

- **Every `Float` becomes `BinRat`:** in types, after `as`, in messages and in the `Number` requirement (D166). Decisions
  before this one keep the name `Float`, as written at the time.
- **`Decimal` stays.** It counts in tens, and `BinRat` in twos.
- **The messages explain it with fractions,** as D241's one for `4.99` does now: "a fraction built from twos. `0.5` is 1/2 and
  `0.75` is 3/4, so they fit, but `4.99` is 499/100."
- **The name is always true,** since a Wax number with a point is never infinite and never "not a number" (Unio D177).

**Weighed.**
- `Float`, chosen in Unio D157 as accurate. By IEEE 754 a `Decimal` is a floating-point number too, so the word names the
  family and not this one. It's not one shared word either: Rust has `f64`, Go `float64`, C, Java and C# `double`, and Lua and
  JavaScript only `number`. What it had left is being easy to look up.
- `Real`. In maths that's every number on the line, π included. `Double` only means something beside a smaller one.
- `Binary`, the word that pairs with `Decimal`, and `Bin`. Both sound like raw data, or a number written in ones and zeros.
- `Dyadic`, for dyadic rational, the same number's other name. By itself it only means "of two".
- `BinFloat`, Tankun's first idea for Unio. Accurate, but it says how the number is stored, where `BinRat` says what it is.
- `Approx`. It isn't true of `2.0`.
- The costs: nobody knows the word, it doesn't help anywhere else, and `Rat` in Raku and Haskell is a fraction that never
  rounds.

**Why this won.** It says what the number is, it explains `~0.1` in one sentence, and it's one letter longer than `Float`.

**Tankun's words.** Tankun: "Any other names for `Float`?" Tankun: "Isn't Decimal a float too?" Tankun: "`struct` is also what
almost everyone calls a `record`, though. First, let's see, is IEEE's definition of "float" accurate?" Tankun: "What does math
call it?" Tankun: "Wait, so is Binary Rational the same thing? Even if it doesn't exist" Tankun: "BinRat?" Tankun: "It's like
one more char than Float" Asked "So the name holds up for how people really write these numbers. Take `BinRat`?", the owner
chose: "Take it"

## D267. Maths on numbers does the same maths on their units

2026-12-25.

**Chosen.**

> **Maths on numbers does the same maths on their units.**

```
gravity = 900.0 px per secs per secs
mut fall <- 0.0 px per secs

// (px per secs per secs) * secs = px per secs
fall <- _ + gravity * dt

// px * px is px ** 2, and its square root is px again
far = sqrt(dx * dx + dy * dy)
```

| Unit | Written |
|---|---|
| speeding up | `px per secs per secs` |
| area | `px ** 2` |
| times per second | `per secs` |

- **`per` is read left to right, as `/` is, with no brackets** (Unio D72).
- **There's one way to write each:** `px per secs ** 2` is refused, with `px per secs per secs` as the fix, since it could be
  read as the whole speed squared.
- **They're written the same in a value, a type and a message.**
- **`sqrt` takes a unit that's a power of two of another,** and gives that other one. On any other unit it's refused.

**Not decided.** Two different units multiplied, as `px * secs`, when nothing cancels. Maths on points beyond a span (D121).

**Weighed.**
- Refusing what has no written form, as Wax did until now. A game with units had no gravity and couldn't measure a distance.
- Brackets, as `(px per secs) per secs`. Dividing already has an order, the other reading would mean nothing, and `( )` has
  never stood inside a unit.
- The cost: a message can show `px ** 2` to someone who's never seen it.

**Why this won.** The units follow the numbers, so there's nothing new to learn but how two of them look, and forgetting the
`sqrt` in a distance is refused before the game runs.

**Tankun's words.** Tankun: "`px per secs per secs` What does that mean" Tankun: "Should we require `()`?" Asked "Take the rule
like that, with `px per secs per secs`, `px ** 2` and `per secs`?", the owner chose: "Y. Make Friend pub."

(Changed by D275: an area is `px times px`, since `4.0 px ** 2` could be 4 square pixels or 4 pixels squared.)

## D268. A comment can follow code on any line, open brackets or not

2026-12-25.

**Chosen.**

> **A comment can follow code on any line, open brackets or not.**

```
loot = {"Gem", // rare
    "Key"}
```

(Corrected the same day: the example first had its `}` on a line of its own, at the start, which Wax's layout refuses.)

D91 left this out: it allows a comment on a line of its own inside an open bracket, and one after code where none is open.

**Weighed.** Nothing else was weighed. A comment always runs to the end of its line, so nothing after it can be misread, and lists
are where a short note beside each item is wanted most.

**Why this won.** One rule for every line, with no exception for brackets.

**Tankun's words.** Asked "Allow it?", the owner chose: "Y"

## D269. A closing bracket on its own line lines up with the start of its statement

2026-12-25.

**Chosen.**

> **A closing bracket on its own line lines up with the start of its statement, like `end` does.**

```
record Enemy
    hp : Int
end

loot = {
    "Gem",
    "Key"
}
```

- **It holds for `}`, `)` and `]`.** One indented with the items is refused, with the right line as the fix.
- **A bracket can still close on the last item's line,** as `"Key"}`.

This changes D106 for a closing bracket. Its rule for a statement's later lines took the closing one with it, which nobody
chose.

**Not decided.** How brackets inside brackets are indented, when both are split over lines. (Settled by D270.)

**Weighed.**
- The closing bracket indented with the items, as Wax had it. It hides where the statement ends, and nearly nobody writes it
  that way.
- The cost: one more thing in the layout rules.

**Why this won.** A block and a list start and stop the same way.

**Tankun's words.** Asked "Take it?", the owner chose: "Y"

## D270. Lines inside a bracket go one level deeper than the line that opened it

2026-12-25.

**Chosen.**

> **Lines inside a bracket go one level deeper than the line that opened it. If it closes on its own line, that lines up with
> the line that opened it.**

```
enemies = {
    Enemy{
        name: "Gob",
        hp: 30
    },
    Enemy{name: "Orc", hp: 50}
}

// two opened on one line: one level
show_all({
    "Gem",
    "Key"
})
```

With one bracket it's D106 and D269 as they were, since the line that opened it is the statement's first. A line that starts by
closing several goes by the first one it closes.

**Weighed.**
- One level for the whole statement, as D106 reads. It was decided with a single bracket in mind, and it hides what's inside
  what, in the lists games are full of.
- The cost: deep nesting moves to the right quickly, which is a hint to name the inner part first.

**Why this won.** Brackets inside brackets look like blocks inside blocks.

**Tankun's words.** Asked "Take it?", the owner chose: "Y"

## D271. A comma means another one is coming, so none follows the last item

2026-12-25.

**Chosen.**

> **A comma means another one is coming. No comma means that's the last.**

```
loot = {
    "Gem",
    "Key"
}

// refused: another what?
loot = {
    "Gem",
    "Key",
}
```

- **It holds in every bracket,** on one line or split over several: lists, records, pairs, parameters and arguments.
- **The editor adds a comma left out between two items** when the next line is typed. Without the editor, it's refused with the
  comma as the fix.

**Weighed.**
- A comma allowed after the last item when the closing bracket has a line of its own, as Lua, Rust and Python have it, so that
  adding or moving an item never touches the line above. It says something that isn't true, there would be two ways to write the
  same list, and the editor can do the part it saves.
- The same, required, with the editor adding it. Two rules, one for a split list and one for a single line.
- The cost: people from Lua leave one there by habit, and are told to take it out.

**Why this won.** One rule, and a comma always means the same thing.

**Tankun's words.** Tankun: "The IDE helps" Tankun: "Why is it diff? Shouldn't no comma just mean end?" Asked "Keep it like that,
with the editor adding the missing ones?", the owner chose: "Y"

## D272. `clamp` stops only when `low:` is above `high:`

2026-12-25.

**Chosen.**

> **`clamp` never stops because of the number. It stops only when `low:` is above `high:`, because then no number fits.**

```
// 100: too big is fine
clamp(150, low: 0, high: 100)

// stops the script: nothing is at least 0 and at most -5
clamp(50, low: 0, high: -5)
```

It's a failed check, as going past a hard limit is (D107), and names both ends:

```
 what:    `clamp` can't fit anything between `low: 0` and `high: -5`
 why:     `low:` has to be at most `high:`, so that some number fits.
```

One whose ends are written out the wrong way round is refused before the script runs, as `mut hp[min: 10, max: 0]` is.

**Weighed.**
- Giving back one of the ends. Healing could then set hp to 0 or -5, and the real mistake, a `max_hp` that went below 0, would
  show up somewhere else.
- A failure, dealt with by `??`. Every `clamp` would need one, for something only a mistake in the script can cause.
- The cost: a script stops where guessing would have carried on.

**Why this won.** It stops at the line where the mistake shows, as dividing by zero does. D107's difference stays: a number past a
hard limit is a mistake, and one past a clamp is fine.

**Tankun's words.** Tankun: "Is this like error when out of limit? Or like another kind of err" Tankun: "Wait, isn't clamp supposed
to be diff from `min` `max`?" Asked "Take it like that?", the owner chose: "Y"

## D273. A unit lists the prefixes it takes, six are built in, and `group.prefix` makes more

2026-12-25.

**Chosen.**

> **A prefix is a number with a name, made with `group.prefix`. A unit can list the prefixes it takes, and only those exist.**

```
// built into Wax. A script never writes this
group.prefix metric
    _::micro = exactly 0.000001
    _::milli = exactly 0.001
    _::centi = exactly 0.01
    _::kilo = 1_000
    _::mega = 1_000_000
    _::giga = 1_000_000_000
end

group.unit weight
    _::grams base
        prefixes {milli, kilo}
end

bag = 3 kilograms + 200 grams
```

- **The prefix goes right in front of the unit's name,** as `kilograms`. One that isn't listed is refused, and so is one listed
  that no `group.prefix` makes.
- **Wax's own nine units list none** (D113), so `ms` stays the one for milliseconds, and `kilopx` doesn't exist.
- **A unit can still be written by hand,** as `_::kilos = 1000 grams` (D123). Both for the same name is refused (D71).
- **A script makes its own prefixes the same way,** as `_::dozen = 12`.

This settles what D111 left to Cyborg's units about prefixes.

**Weighed.**
- No prefixes, as the design session argued: games hardly need one, and a writer or a reader would have more to learn. Nobody has
  to write one, and since a unit lists its own, nobody meets a `kilopx`.
- Prefixes on every unit, with nothing listed. `kilotiles` would exist.
- Only the built-in six, since a prefix of a script's own could mean anything. So can any name in Wax, as a `heal` that hurts.
- The costs: a third kind of `group`, and two ways to make the same unit.

**Why this won.** It's there for whoever wants it, and costs nothing to whoever doesn't.

**Tankun's words.** Tankun: "You aren't forced to use it, though." Tankun: ""You can skip writing it, but not reading it. Someone
copies a script from Discord with 0.5 kilopx in it, and now they have to know." there should be a way to make the prefixs
correct." Tankun: "So, how do you makw your own" Tankun: "`proc show_msg` that actually doesn't show anything is allowed, though."
Asked "Take it all: the six built-in prefixes, `prefixes {…}` on a unit, and `group.prefix` for your own?", the owner chose:
"Y"

(Changed by D274: `prefixes {…}` goes. A unit is written on a line of its own, `_::kilograms`, and its name says the number.)

## D274. A unit named with a prefix needs no number, and nine prefixes are built in

2026-12-25.

**Chosen.**

> **A unit named with a prefix in front of an earlier unit needs no number. If you write a number, that's the number.**

```
group.unit weight
    _::grams base

    // "kilo" means 1000, so that's 1000 grams
    _::kilograms

    // the name can't say it, so the line does
    _::pounds = 453.5 grams
end
```

| Metric | | Binary | |
|---|---|---|---|
| `micro` | a millionth | `kibi` | 1,024 |
| `milli` | a thousandth | `mebi` | 1,048,576 |
| `centi` | a hundredth | `gibi` | 1,073,741,824 |
| `kilo` | 1,000 | | |
| `mega` | 1,000,000 | | |
| `giga` | 1,000,000,000 | | |

- **Any unit can have one,** the base or not, as `kilocalories` beside `kilojoules`.
- **A line with no number whose name isn't a prefix and an earlier unit is refused,** for not saying how many, as now.
- **`group.prefix` stays** (D273), and a script's own prefixes work the same way. A prefix's or a unit's size can be an exact
  number, as `exactly 0.001`.
- **`prefixes {…}` goes** (D273).

**Weighed.**
- `prefixes {…}` deeper under the unit's line. Nothing else in Wax goes deeper without an `end`.
- The same at the end of the unit's line. It reads as part of the maths before it, and Tankun found it weird.
- The same as the group's first line, for the base unit. Shorter with many prefixes, but a second unit in the group gets none, and
  no line ever says `kilowatts`. It can be added later without breaking a script.
- Refusing a number that disagrees with the prefix, as `_::kilobytes = 1024 bytes`. Someone may need a unit whose name only looks
  like it has a prefix. The cost is that a wrong number goes through.
- Six prefixes, without the binary ones. 1,024 bytes would have been written `kilobytes`, which officially is 1,000.

**Why this won.** The name already says the number, so it isn't written twice, and every unit that exists can be seen, and searched
for, by its whole name.

**Tankun's words.** Tankun: "Would you ever need a non-base prefix?" Tankun: "I love units, though. Tbh, lol" Tankun: "What if we
someone needs a unit literally called miliwatts? So, we need both" Tankun: "Isn't that KiB and not KB for binary?" Asked "So:
unit lines where the name says the number, nine built-in prefixes, `group.prefix` for your own, and no list. Take it?", the owner
chose: "Y"

## D275. In a unit, `per` divides and `times` multiplies

2026-12-25.

**Chosen.**

> **In a unit, `per` divides and `times` multiplies.**

```
// 4 square pixels
area = 4.0 px times px

// 4 pixels, squared: 16.0 px times px
area = (4.0 px) ** 2

// two different units
work = 3.0 newtons times metres
gravity = 900.0 px per secs per secs
```

- **Symbols are always maths on values, and words are always units.** So neither can be taken for the other.
- **`4.0 px ** 2` with no brackets is refused,** showing both ways to write it, since it can be read as either.
- **Both words repeat,** left to right, with no brackets (D267).

This replaces D267's `px ** 2`, and settles what D267 left open, two different units multiplied.

**Not decided.** Which order a message shows several units in, as `newtons times metres` or `metres times newtons`.

**Weighed.**
- `px ** 2` and `px * secs`. A line would have two meanings: `4.0 px ** 2` is 4 square pixels or 16, and in `3.0 px * secs`, `secs`
  can be a name (D112). The design session missed it in D267.
- "Square pixels", as people say it. It only covers a unit times itself.
- The cost: `px times px` is less familiar. It's hardly ever written, and shows up mostly in a message about a forgotten `sqrt`.

**Why this won.** Dividing units already used a word, `per`, and never had this trouble.

**Tankun's words.** Asked "Take `times`, in place of `px ** 2`?", the owner chose: "Y"

## D276. `uses {…}` lists the scripts a script uses, and what it takes out of each

2026-12-25.

**Chosen.**

> **`uses {…}` is a script's first line. It lists the scripts it uses, and in each one's `{ }`, what's taken out of it.**

```
uses {
    enemies{Enemy, make_goblin},
    items{make as make_item}
}

goblin = make_goblin()
sword = make_item("Sword")

proc greet(enemy : Enemy)
    show_msg("Hi, {enemy'name}")
end
```

- **What's taken out is written bare,** as if it were the script's own, a type's methods coming with it.
- **`as` settles a clash,** by D248's rule: `a as b` gives `a` in the form `b`. Two of the same name are refused without it (D71).
- **It's checked before anything runs,** like the rest of a script.
- **The game decides what each name gives,** through a door made for it, so Wax never opens a file itself (D11). Usually a name is
  a file's, without `.wax`, following D24's spelling, and a game can hand over a script of its own. A game that opens no such door
  refuses `uses`, and a name it doesn't have stops the script from loading.
- **`::` stays for groups only.**

**Not decided.** Whether a script chooses what others can take out. (Settled by D278.) Names that change. When a used script's top level runs, and
whether two scripts using it share it. Scripts that use each other. Folders. (Names that change and sharing are
settled by D277., the order and files that use each other by D280, and folders by D281.)

**Weighed.**
- An ordinary door, as Tankun first asked. A door is called while the script runs, and records and procedures have to be known
  before, to be checked.
- `import`, an order where Wax's other first lines say something about what they're in, as `handles {…}` and `meets {…}` do. `req`,
  for request: it can be read as short for `requirement` (D166).
- `enemies::Enemy`. A group's members belong together, and a script is only a place, so Tankun found it didn't feel like the same
  thing.
- `enemies:::Enemy`, everywhere or only at a clash. It's hard to tell from `::`, and at a clash every use would carry it, where `as`
  settles it once, on the first line.
- The costs: further down, nothing on the line says where a name came from, and the list grows. The editor can show the one and
  write the other.

**Why this won.** It's how parts are already taken out of a case, `case hurt{amount}`, and it needs no new mark.

**Tankun's words.** Tankun: "Does Luau even have that?" Tankun: "What about letting the host make a door for that" Tankun: "What
abt `uses`" Tankun: "It doesn't feel like the same thing, though." Tankun: "How abt `:::` only when it clashes" Asked "Take the
list, with `as` for clashes?", the owner chose: "Y"

(Corrected on 2026-12-26: `:::` being hard to tell from `::` was the design session's view, not Tankun's, who sees them apart
easily. Tankun took `as` because it's the better idea.)

## D277. A script and everything it uses are one script, written in several files

2026-12-25.

**Chosen.**

> **A script and everything it uses are one script, written in several files. Only the file that made a name can change it.**

```
// scores.wax
mut total <- 0

proc add_points(amount : Int)
    total <- _ + amount
end

// main.wax
uses {scores{total, add_points}}

add_points(10)
show_msg("{total}")

// refused: total belongs to scores
total <- 0
```

| | One `scores`? |
|---|---|
| `main` uses `goblin` and `boss`, and both use `scores` | yes, it's all one script |
| the game loads `goblin` and `boss` as two scripts, and both use `scores` | no, each has its own |

- **Each file is there once,** however many of the others use it.
- **A name taken out is the same variable,** seen from another file, so it always shows its value now. Giving it to a name of one's own
  copies it, as always (D15).
- **D49 stands:** two scripts a game loads never share a value, and talk only through the game. The memory cap and the step budget
  count for a script with all its files (D14).

**Weighed.**
- Sharing between scripts, as the design session first put it. It broke D49, whose separation keeps a broken mod away from the
  others.
- A copy of a file for each one that uses it. Two files adding to `scores` would each count their own.
- Any file changing any name, as Luau's `require` allows. A wrong `total` could then come from anywhere.
- The cost: the same file can be one or many, going by how the game loads the scripts.

**Why this won.** Nothing about Wax's memory changes. `total` is one variable with one owner, and procedures of one script could always
see the same top-level name.

**Tankun's words.** Tankun: "Doesn't Wax not allow sharing?" Tankun: "Wait, what's Wax's memory model" Asked "So: **a script and
everything it uses are one script, written in several files, and only the file that made a name can change it.** Take it?", the
owner chose: "Y"

## D278. Everything at a file's top level can be taken out, unless it says `priv`

2026-12-25.

**Chosen.**

> **Everything a file makes at its top level can be taken out, unless it says `priv`.**

```
// anyone can take this
proc make_goblin -> Enemy
    return Enemy{name: "Gob", hp: random_hp()}
end

// only this file can use these
priv proc random_hp -> Int
    return rand(from: 20, to: 40)
end

priv mut made_so_far <- 0
```

- **It goes in front of anything made at the top level:** a name, a `proc`, a `kinds` block, a `record`, a `one_of` or a `group`. Inside
  a block it's refused, since nothing there can be taken out anyway.
- **A `priv` procedure can't be called by the game either.**
- **Taking one out is refused:** "`random_hp` is `priv` in `enemies`, so only that file can use it".
- **What's taken out still has to be asked for,** on the `uses` line (D276), and only its own file can change it (D277).

**Weighed.**
- `pub` on what others can take out, as Rust has it. Most things in a mod's files are for the mod's other files, so it would be on
  nearly every line, and forgetting it is the first thing anyone would run into.
- No way to hide anything, as the design session first had it. Someone whose kit is used by others has to be able to say what may
  still change.
- `local`, Lua's word. It says where a name lives, and everything at the top level lives in the same place. Lua's writers put it in
  front of every name by habit, which would quietly hide a whole file.
- The cost: one more keyword.

**Why this won.** The common thing needs no word, and the rare one says so.

**Tankun's words.** Tankun: "So, pub by default?" Tankun: "So, how to mark one that's not pub? `priv`?" Tankun: "Luau calls it
`local`, right? What's more accurate" Asked "Take `priv`?", the owner chose: "Y"

## D279. Wax is renamed Lohk

2026-12-25.

**Chosen.** The language is renamed **Lohk**, said "loke", one syllable. It's the Thai word for the world, โลก. Lua is Portuguese for
the moon, and the moon goes around the world. A sealed script is a small world of its own too, with doors as the only way out.

- **Its repository becomes `Soclets/Lohk`,** the same one renamed, with its history. No `-lang` is needed, since nothing else has the
  name.
- **Scripts end in `.lohk`,** in place of `.wax` (D183), compiled files in `.lohkc`, and a host's description in `.d.lohk` (D190).
- **Its home becomes `lohk.dev`,** which Tankun registered the same day, in place of `wax-lang.com`.
- **The command becomes `lohk`,** and the crates' new names stay the building session's to choose, as in D183. `lohk` is free on
  crates.io.
- **Ngin1 and NginSeal keep their names** (D178, D234).

Decisions before this one keep the name Wax, or Seal, as written at the time.

**Weighed.**
- Keeping Wax. Two other languages and a crate with millions of downloads have the name (D183), and it's hard to search for.
  Nothing had been released under it: no crate, no extension in a store, no release.
- `lok`, the official way to write โลก in English letters. A small hobby language had it, archived in 2020. The `h` shows that the o
  is long.
- The costs: it can't be spelled from hearing it, so people will type `loke` or `lok`; `lokh`, one swap away, is an insult in
  Russian; and the wax seal on the site and in the logo no longer goes with the name.

**Why this won.** It means something, it can be found, and it comes from where the language does, as Lua's name does.

**Tankun's words.** On registering `lohk.dev`, typed with a Thai keyboard: a wish to rename it to that, lol, with Mult's Claude to
explain the name. Mult's Claude said it was Wax, and not Friend. Tankun: "Same repo just rename?" Asked "Rename it to **Lohk**, like
that?", the owner chose: "Y"

## D280. A file runs after the files it uses, and each one runs once

2026-12-25.

**Chosen.**

> **A file runs after the files it uses, and each one runs once.**

```
// scores.lohk
mut total <- 0

// main.lohk: scores runs first
uses {scores{total}}
show_msg("starting at {total}")
```

- **The files on a `uses` line run in the order they're listed,** each after what it uses itself, and one that has already run
  doesn't run again.
- **Files that use each other are refused before anything runs,** through others too, with the circle shown:

```
 what:    `player` uses `enemies`, which uses `player` again
 why:     a file runs after the files it uses, so one of them has to come first.
```

**Weighed.**
- Letting files use each other, as Lua's `require` can be made to. One of the two finds the other half finished, and which one depends
  on what ran first.
- The cost: what two files both need sometimes has to go in a third.

**Why this won.** Whatever a file takes out is ready when it's used.

**Tankun's words.** Asked "Take it?", the owner chose: "Y"

## D281. A folder on a `uses` line holds files in its `{ }`

2026-12-25.

**Chosen.**

> **A folder on a `uses` line holds files in its `{ }`, the way a file holds what you take out of it.**

```
uses {
    items{make_sword},
    mobs{
        goblin{Goblin},
        orc{Orc, orc_shout}
    }
}
```

- **What's in the `{ }` says which it is:** a folder holds names with a `{ }` of their own, and a file only names.
- **Names count from the top folder,** the one with the script the game loads, whichever file the line is in.
- **A folder goes in a folder** the same way, and its name follows a file's rule (D24, D276).
- **A file and a folder of the same name are refused,** as `mobs.lohk` beside `mobs/`.
- **The game still decides what each name gives** (D276): its door is asked for the folders and the file.

**Weighed.**
- A path, as `mobs/goblin`. Shorter, but `/` divides, and it would be a new way to say what `{ }` already does.
- Names counted from the file they're in. Moving a file would break its own `uses` line.
- The cost: deep folders make deep brackets.

**Why this won.** No new mark, and the line looks like the folders do.

**Tankun's words.** Asked "Take it?", the owner chose: "Y"

## D282. A record can start with `defaults {…}`, for fields that can be left out

2026-12-25.

**Chosen.**

> **A record can start with `defaults {…}`, and any field in it can be left out when you make one.**

```
record Enemy
    defaults {speed: 1.0, loot: {}, is_boss: false}
    name : Text
    hp : Int
    speed : BinRat
    loot : List<Text>
    is_boss : Bool
end

goblin = Enemy{name: "Gob", hp: 30}
dragon = Enemy{name: "Smaug", hp: 500, is_boss: true}
```

- **A field that isn't in it still has to be given,** and leaving one out is refused.
- **A default is a plain value,** by D42's and D104's rules for a procedure's. Each record made gets a value of its own, a list
  included (D15).
- **After `meets {…}`,** where a record has both (D167).

**Not decided.** Defaults for what a `one_of`'s case carries.

**Weighed.**
- `speed : BinRat = 1.0` on the field's own line. Shorter, but `=` says what something is for good (D237), and a field can change.
- The cost: a field with a default is named twice, there and with its type.

**Why this won.** It's the word a procedure already has, written the same way and doing the same thing.

**Tankun's words.** Asked "Take it?", the owner chose: "Y"

## D283. `break name` leaves the loop that makes that name

2026-12-25.

**Chosen.**

> **`break` leaves the loop it's in. `break name` leaves the loop that makes that name.**

```
for y from 1 to 100
    for x from 1 to 100
        if has_enemy(x, y)
            show_msg("Found one at {x}, {y}")
            break y
        end
    end
end
```

- **It works for `for` and `for_each`,** by the name either makes, one after `at` included. Two loops inside each other never have the
  same name (D71), so it can't point at the wrong one.
- **A name no loop around it makes is refused.**
- **A `while` makes no name.** Two of them are left with `return` from a procedure, or by one variable both of them ask about.

**Weighed.**
- A label written on the loop, as Rust and Java have. One more thing to write, where the loop already has a name.
- A name for `while`. Something new to learn, for two `while`s inside each other, which are rare.
- The cost: `break y` can look as if it does something to `y`, until it's been explained once.

**Why this won.** Nothing new is written on the loop, and it reads as it's said: stop going through y.

**Tankun's words.** Tankun: "Wait, so put it in a real `proc` or a temp one?" Tankun: "What if we they not use a proc?" Asked "Take
it?", the owner chose: "Y"

## D284. Names have English letters only

2026-12-25.

**Chosen.** Outside text and comments, a script is written in English letters, as D24 and D93 have it, and that's settled rather than
left for later. Text can be in any language:

```
hello = "สวัสดี"

// refused
เลือด = 30
```

The message no longer says "for now".

**Weighed.**
- Letters of any alphabet. Types start with a capital and names don't (D24), and many alphabets, Thai's included, have no capitals.
  Letters from different alphabets can look the same, as the English and the Russian a, and one word can be stored in two ways
  (D64). Each could be solved, with a rule to learn.
- English only for now, as the design session put it.
- The cost: someone who doesn't write English has to name things in it.

**Why this won.** Names can always be told apart, and a shared script can be read by everyone who uses it.

**Tankun's words.** Asked "So: names stay in English letters for now, and text can be anything. OK?", the owner chose: "English
only"

## D285. The logo is a dark stone world, cut open to its glowing core

2026-12-25.

**Chosen.** Lohk's logo is a world of dark stone with a corner cut out, glowing from dull red under its crust to white at its core, on
no background. It's [`docs/images/lohk.png`](docs/images/lohk.png), at the top of the README.

- **It's what the name means** (D279), and a sealed world with everything going on inside.
- **The colours come from heat,** worked out by temperature in Blender, cooler than the Earth's real ones so that each layer keeps its
  own. The layers sit about where the Earth's do, and the land is made up.
- **It replaces the wax seal.** The website keeps the old one until it's redesigned.
- **The large master and the script that renders it** are in the website's repository, in `logo/lohk/`.

**Not decided.** A flat version in one or two colours, for tiny icons and print. Which licence covers the logo.

**Weighed.**
- A flat world with one open door and the moon seen through it, for Lua. Friendly, but close to a children's game.
- The Earth's layers in flat, bright colours. Tankun found the colours not serious and the shape generic.
- A small moon beside the world. Too close to Lua's own logo, a disc with a small moon at its top right.

**Why this won.** It looks real, it can be told apart at 16 pixels on light and on dark, and it doesn't clash: Tankun had another
Claude draw the same idea, and it came out nothing like it.

**Tankun's words.** Tankun: "Let me see the Earth's core, in thermal, layers" Tankun: "The colors are way too not serious. Make it like
less generic, and more "real", yk" Tankun: "It's great. But before I approve it, let me go test something real quick." Then, with the
other Claude's picture, Tankun: "Another Claude made that. So, yeah. The logos aren't gonna clash so easily, Thart's the logo"

(Replaced by D286: the logo is the world whole and alive, with no cut.)

## D286. The logo is the world, whole and alive

2026-12-25. It replaces D285's dark stone world.

**Chosen.** Lohk's logo is a whole, living planet on no background: blue seas that turn turquoise near the shores, one big green
continent with dry land and snowy mountains, white clouds, and a thin blue layer of air around it. It's
[`docs/images/lohk.png`](docs/images/lohk.png), at the top of the README.

- **It's what the name means** (D279): the world. Its land is made up, not the Earth's.
- **Nothing is cut open, and nothing stands on it:** no layers, no core and no trees.
- **The large master and the script that renders it** are in the website's repository, in `logo/lohk/`. The dark stone world and the
  drafts between the two are in `logo/drafts/lohk/`.
- **The website still keeps the wax seal** until it's redesigned, as D285 says.

**Not decided.** A flat version in one or two colours, for tiny icons and print. Which licence covers the logo.

**Weighed.**
- D285's dark stone world, cut open to its glowing core. Tankun wanted it more alive and more friendly.
- Trees growing out of the core. They looked stuck on.
- The living world cut open, with small trees on the land outside. Tankun took out both the trees and the core.
- The living world cut open, without trees. The design session recommended this one, because a plain blue and green globe looks like
  many others, and at 16 pixels nothing about it says Lohk. The cut is what set it apart.

**Why this won.** It's the calmest and friendliest of them, it says "the world" at a glance, and Tankun preferred it whole, knowing it's
a more common picture.

**Tankun's words.** Tankun: "Oh, also, before you continue, please make it like more alive, more lively, more friendly." Tankun: "Remove
the trees in the core, please. Just in the core. It looks like some motherfucker pasted that shit in." Tankun: "And also, please make the
globe less pixelated and less plasticky." Tankun: "Remove trees and core." Tankun: "That's it." Then, asked "So the whole planet, exactly
as it is, is the logo?", the owner chose: "Y"
