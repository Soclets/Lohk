# Changes

## 0.6.0

- The language is now called Lohk (D279). Scripts end in `.lohk`, and a game's description of its doors in `.d.lohk`.
- Types go by their names again, after a spaced ` : ` and `->`, as `proc heal(hp : Int) -> Int` (D262), with a number's
  unit as a label, as `BinRat[unit: secs]` (D265). `Float` is `BinRat` (D266).
- A part of a value is `goblin'hp`, and `.` only makes something more exact (D263): the dropdown after `'` has fields and
  facts, and after `.`, narrowings.
- A comma left out between two items is added as the next one is typed (D271), a comment can follow code inside a bracket
  (D268), and brackets inside brackets are indented one level deeper each (D269, D270).
- Big numbers can be split in threes, as `1_000_000` (D255).
- Units follow the maths, as `px per secs per secs` and `px times px` (D267, D275), and one named with a prefix needs no
  number, as `_::kilograms` (D274).
- A script can be in several files (D276 to D281): `uses {enemies{make_goblin}}` on its first line takes things out of
  others. The dropdown on that line has the files and folders, then what a file makes, and going to a definition, finding
  every use and renaming reach every file. A mistake in a file that's used is marked in it and on the `uses` lines.
- An exact number can have limits, as `gold[min: 0] = exactly 4.99` (D256), and never rounds in front of its point (D254), so
  `HugeDecimal` is gone.
- Going to a definition, hovering and renaming work on a method after `|>`, as `gob |> heal()`.
- A record can start with `defaults {…}` (D282), and `break name` leaves the loop that makes that name (D283): the dropdown
  after `break` has the loops around it.

## 0.5.0

- Names and types as Wax writes them now (D237, D239, D245, D247): `=` makes a name for good and `<-` makes and changes
  a `mut` one, a name never has its type written, and a type is its plainest value, in backticks, as
  `` proc heal(hp `0`, target Enemy) `0` ``. Each old form is refused with the new one as its fix.
- Backticks close themselves, the dropdown inside and outside them offers each type with what it stands for,
  and a type in backticks is coloured as a type.
- `as` turns a value into another type, with the way after a dot, as `` speed as.floor `0` `` (D247 to D250), and
  `exactly 4.99` is an exact number, which can have a unit (D240, D244).
- Messages say what a value is by how it's written, then its type's name and what it's based on (D241, D242).
- `range` is an ordinary name (D238), a whole number is any size (D243), and `fam` is `kinds` (D252).

## 0.4.0

- Wax's new brackets (D228 to D232): `proc heal(hp : Int)`, lists and records in `{ }`, as `{1, 2}` and
  `Enemy{name: "Gob"}`, `[ ]` only to reach in, as `xs[pos: 1]`, and a spaced ` : ` where a type is given. Each old
  form is refused with the new one as its fix, and Format Document puts every `:` right.
- Methods with `|>` (D233): the dropdown after `|>` offers the value's methods first; after `.`, its fields and facts.
- An argument a call can change, given to a `mut` parameter, is underlined, dotted (D225).
- Generic records and `one_of`s, and units to be filled in, `?U`, are read, checked and suggested (D218 to D222).

## 0.3.0

- Suggestions know where the cursor is: Wax's own reading and checking of the script says what fits there, a value of
  the wanted type, a field, a case not handled yet, a type, a keyword its block allows, and nothing a run would refuse.
- The Outline panel, folding by block, every use of a name picked out, Format Document, a call's parameters shown as
  it's typed, and finding a name in every script of the workspace.
- The debugger follows every script a game loads, and in a game, stepping back reaches before its last call, where
  the past can be looked at, not changed.

## 0.2.0

- Under Solarized Dark and Solarized Light, `.wax` files take Unio's colours by default, with a setting to turn it off.
- A breakpoint pauses only its own script: in a game, its other scripts carry on.
- Enter after a line that opens a block writes its `end`, and a procedure picked from the dropdown comes with `()`.
- Where a type goes, as after `->`, the dropdown has types.
- No grey text from other extensions, such as Copilot, in `.wax` files (D198).
- The debugger can change a paused script's `mut` names of every type, records, lists, `Dict`s and units included.

## 0.1.0

The first version: the language server, colouring, the Unio themes, the Run and Debug buttons, and pause marks.
