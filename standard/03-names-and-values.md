# 3. Variables and values

## Making and changing variables

A variable is a named value. It's **mutable** when it's made with `mut`, so it can change, and **immutable**
otherwise, so it never does (D162).

```
name = value
mut name <- value
unused name = value
name <- value
```

where `name` is the variable's name and `value` its value. `mut`, `unused`, `=` and `<-` are written as they are. The
first three make a variable; the last changes one.

- **`=` says what a name is, for good, and `<-` puts a value into one that can change** (D237). A `mut` variable is made
  and changed with `<-`, and so is any part of one, as `goblin'hp <- 10` and `stock[key: "potion"] <- 4`; everything
  else is made with `=`. `=` never compares: `eq` does (D96).
- **A mismatch is refused:** `mut hp = 30`, and `hp = 20` where `hp` exists. Where `hp` can change, `hp <- 20` is the
  second one's fix (D237).
- **`<-` has a space on each side,** as every operator has (D63), so `hp <-5` is refused and never mistaken for
  `hp < -5` (D237).
- **A name never has its type written** (D239). Lohk works the type out from the value before the script runs, and checks
  it just as strictly: `hp = 30` makes a whole number, and `hp + names` is refused where `names` is a list.
- **An empty `{}` or `{:}` takes its type from its first use,** as `mut bag <- {}` and then `bag |> add("Gem")` make a
  list of text, and `bag |> add(5)` is refused after that, pointing back at the line that settled it. Where nothing in
  the script ever needs the type, nothing has to say it (D239).
- **Limits go right after the name,** labelled, as `mut hp[min: 0] <- 30`, `mut bag[len.max: 10] <- {}` and
  `board[len: 64] = {all: 0}` (D239, chapter 6).
- **`name <- value` only changes a variable,** which is allowed only if it's mutable, made with `mut` (D2). Where no
  variable `name` exists, it's refused, saying there's no variable `name` to change, with no fix offered, since a
  misspelled name and a new variable are both possible; `why:` shows how a new one is made (D209, D235).
- **A mutable variable must be changed somewhere,** by `<-`, a method that changes it, or a change deep inside it, or
  it's refused, with the line made with `=` and no `mut` as the fix (D135, D237).
- **A variable that's made and never read is refused,** saying plainly that it's never used, with no guess at what was
  meant (D2, Unio D54). A typo in a change, such as `tires <- tries + 1`, is refused anyway: there's no `tires` to
  change (D209).
- **`unused` marks a variable that's never read on purpose,** so it isn't refused, and reading it later is refused.
  Throwing a value away is the same: give it a name and mark it `unused` (D3).
- **The same holds for parameters and `for_each` variables,** as `proc on_hit(unused amount : Int)` and `for_each
  unused round in …`, and to a `for_each`'s `at` variable, as `at key unused item` (D86); a `case` instead takes out
  only the values it reads (D61).

```
mut tries <- 0
tries <- tries + 1          // changes tries
tires <- tries + 1          // refused: there's no `tires` to change
unused saved = save(game) ?? 0
```

- **A name made inside a block ends where the block ends,** and a loop's body is a fresh block each pass. Names from
  outside are visible inside, and while a name exists it can't be made again (D56, Unio D93, D94, D209).

## `_`: the one assumed here

`_` stands for the one Lohk assumes from where it stands, and is allowed only in these places, each with one fixed
direction to look in; anywhere else it's refused (D179):

| Where | What `_` assumes | Example |
|---|---|---|
| On the right of a `<-` that changes a name | the left side's current value | `hp <- _ - 1` |
| Before `::`, right after a call | the group that handles that call (chapter 7) | `?? _::start_over` |
| Declaring a member inside a group | the group it's inside (chapters 6 and 7) | `_::start_over` |

A value has no `::` members, so `_::` always means a group, and `_` on its own always a value.

### What's being changed

On the right of a `<-` that changes a name, `_` is that name's current value, or the current value of whatever part of
it is being changed (D147):

```
mut score <- 0
score <- _ + 10
hp <- clamp(_ + heal, low: 0, high: max_hp)
enemies[pos: i]'hp <- _ - 1
```

- **It works with anything,** maths, calls or facts, so Lohk has no `+=` and its kin.
- **The left side is worked out once,** positions and keys included, and `_` reads it.
- **It can appear more than once,** as `x <- _ * _`.
- **It's refused where nothing is being changed:** when a name is being made, with `=` or `<-`. The name must be `mut`, as for any
  change (D2).
- `_` alone is never a name, since a name never starts with `_` (D24).

## Spelling

A name is lowercase English letters `a` to `z`, digits, and `_` between words, starting with a letter: `player2`,
`hp_max`, `get_service`. No capitals, and `_` never at the start or end, nor two in a row (D24, Unio D99). Types are
capitalised, as `Int` and `List`, so a capital always means a type (D24). A type's name has no `_`, and letters
beyond plain English, as in `café`, are refused in any name for now (D93).

- **There's no `$`** (D7).
- **A name can't be a keyword:** `mut if <- 3` is refused (D7).
- **A name can't be `all`,** since `{all: 5}` would read both as a list of 5s and as a `Dict` keyed by the name (D83,
  Unio D207).
- **Colours and font are recommended, never forced:** Lohk's docs show code in Unio's colours and font (Unio D194,
  D197, D198), and Lohk's editor extension offers Unio's colours as a theme, suggested once when it's installed. The
  language server only says what each piece of code is, for any theme, and a host shows Lohk's messages however
  it likes (D7, D78). The extension is "Lohk" by Soclets, in VS Code's Marketplace and Open VSX (D193).
- **Under Solarized Dark and Solarized Light, `.lohk` files take Unio's colours by default,** with a setting to turn
  it off; other themes are left alone (D216).
- **The editor's suggestions put what fits first:** names, procedures, doors and built-ins in reach; after a `'`,
  fields and facts; after a `.`, narrowings; after `|>`, methods first; a type's cases; a call's labels. Those of the wanted type come first, and nothing is
  left out (D194).
- **Hovering over a name shows what it is and its type,** worked out or written, its whole first line, and its `///` note;
  a host's description carries its doors' notes as `///` lines (D195).
- **The editor adds a comma left out between two items** when the line after it is typed (D271).
- **Refusals show as you type,** each fix a click away, and spacing can't end up wrong: it's never flagged on the line
  being typed, and is put right when the line is left. Fixes that change meaning wait for a click (D196).
- **The editor marks only refusals,** as errors, never warnings or tips; a name not used yet, or a `mut` not changed
  yet, is marked only once the text cursor leaves the block it's made in (D206), or, at a script's top level, its
  line (D207).
- **The extension suggests Auto Save once,** when it's installed and Auto Save is off; "No" means it never asks
  again (D197).
- **The dropdown is the only way the editor suggests:** no grey text ahead of the cursor for Tab to accept (D198).
- **VS Code's ▶ button saves a script and runs it with `lohk run`;** a script that uses a game's doors is told to run
  from its game (D200).
- **The editor goes to a name's definition, finds every use, and renames it everywhere,** checking the new name;
  doors, a host's types and built-ins aren't renamed (D201).
- **A name can't be made where its spelling already means something,** a top-level name, another name in use, a
  procedure, a door or a built-in, whether as a name, a parameter, a `for_each` name or a `case` value: there's no
  shadowing (D71). A procedure can't take a built-in's or a door's name either (D93).
- **The host's doors and their narrowings follow the same spelling,** checked when the host opens them (D24).

**Names have English letters only,** and text can be in any language (D284, D93).

**Not decided:** Lohk's full list of keywords.

## Values

Every name owns its own value: after `b = a`, changing `b` never touches `a`, lists included. No reference can be
kept, so nothing dangles, nothing leaks, and no cycles form (D15, Unio D130).

- **There's no garbage collector.** Lohk counts the holders of each big value, copies one only when it's written while
  shared (copy-on-write), and frees it the moment its last holder ends (D15).
- **A name that's never read again lets go of its value right after its last read,** so a value then changed through
  another name isn't copied on its account (D186).
- **Something that's really one thing, shared with the host, is held by an ID** and changed through the host's doors,
  as in `damage(enemy_id, 10)` (D15, chapter 9).

## The top level

A script's top level runs once, top to bottom, when it's loaded (D4). Three things are refused there, at load time
(D67):
- **reaching a top-level name before the line that makes it,** directly or through a procedure it calls;
- **pausing,** through a door or procedure that can pause;
- **`return`, `fail` and `?`,** since nothing called the top level; a failure there is handled with `??` or `otherwise`.

`record`, `one_of`, `proc` and `kinds` are declared at the top level only; inside a block they're refused (D93).
