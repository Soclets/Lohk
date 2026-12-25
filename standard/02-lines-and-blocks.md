# 2. Lines and blocks

```
mut tries <- 0
while tries < 3
    show_msg("Try {tries}")
    tries <- tries + 1
end
```

## Lines

- **The end of a line ends its statement.** There's no `;` (D8), except at the end of a statement holding a slide
  (chapter 4, D180).
- **Inside an open `(`, `[` or `{`, a line break carries on** until the bracket closes, with no blank line inside (D8,
  D93):

```
spawn_enemy(kind: "goblin", x: 10, y: 20,
    health: 30, speed: 2)
total = (first_round + second_round +
    third_round)
```

- **A line that ends where a value is still wanted is refused,** as `total = a + b +` with the rest on the next line;
  the fix wraps it in `( )` (D8).
- **There's no `\` to carry a line on,** and two statements can't share a line (D8, Unio D146).

## Blocks

A block's opening line, such as `if`, `while` or `proc`, has no `:` at its end (D9). Its body is the deeper-indented
lines after it, and it closes with `end` at the opening line's depth (D20, D102):

```
opening line
    body
end
```

where `opening line` is the block's first line and `body` its statements.

- **An `end` can carry a note naming its block,** written after `\\`: `end \\ proc on_hit`. The note is optional, it's
  coloured like a comment, and it's checked: a note naming any other block is refused, so it can't go stale (D102).
- **With the editor's "Block notes" setting on,** off by default, **the language server writes the note** when it
  closes a block (D208), as `\\ if`, `\\ while`, `\\ for`, `\\ match`,
  `\\ otherwise`, `\\ proc heal`, `\\ record Enemy`, `\\ one_of Event`, `\\ kinds.proc spawn`,
  `\\ group.handler level_failed`, `\\ spawn.boss`, `\\ _::start_over` or `\\ comment old_scoring`: what the block is,
  with its name when it has one (D102).
- **A line that makes a name can end in a `\\` note giving the name's type,** as `potions = stock[key: "potion"] ?? 0
  \\ Int`. It's coloured like a comment, changes nothing, and is checked, so a wrong one is refused. The editor's
  "Type notes" setting writes them: off (the default), where the value doesn't show the type, or on every name (D208).
- **An `end` at the wrong depth is refused** (D20).
- **A missing `end` is reported naming the block it should close,** as in "the `while` on line 3 has no `end`" (D20).

```
proc on_hit(amount : Int)
    for_each enemy in enemies
        if amount > enemy'hp
            show_msg("{enemy'name} falls")
        else
            show_msg("{enemy'name} is hit")
        end \\ if
    end \\ for
end \\ proc on_hit
```

## Indentation

Indentation is required: a body is indented one level deeper than its opening line (D9, D20). One level is 4 spaces,
and anything else, a tab included, is refused, with the corrected line as the fix (D63, Unio D10).

**Lines inside a bracket go one level deeper than the line that opened it, and a closing bracket on its own line lines up with
the line that opened it** (D270, D269, D106). Any other indentation is refused, with the corrected line as the fix:

```
enemies = {
    Enemy{
        name: "Gob",
        hp: 30
    },
    Enemy{name: "Orc", hp: 50}
}
```

Two brackets opened on one line make one level, as `show_all({` does. A line that starts by closing several goes by the first
one it closes.

## Spacing and comments

- **Spacing is fixed,** as Unio's table has it (Unio's standard, chapter 2), with one space on each side of operators,
  `!` included, and none inside brackets; a mistake is refused with the corrected line as the fix
  (D63, Unio D98, D100). A `:` before a type has a space on each side, as `name : Text` (D262), and one giving a value has
  none before it, as `by: 10` and `name: "Gob"` (D228).
- **`//` comments to the end of the line,** with one space before it after code, as `x = 1 // hi`; `x = 1// hi` is
  refused, with the spaced line as the fix (D63, D91, Unio D74).
- **A comment can follow code on any line,** inside an open bracket too, as `"Gem", // rare` in a list written over several
  lines (D268).
- **A comment on a line of its own is indented like the line after it,** inside an open bracket too (D63, D91, Unio
  D145).
- **`///` is a doc comment** on the lines right before a declaration: a procedure, a `kinds` block, a record, a `one_of`, a
  field, a case or a top-level name (D63, D91, Unio D74).
- **`comment name` on its own line starts a block comment,** closed by `end`, as any block is; everything
  between is ignored. `comment` is a keyword, so it can't be a name (D63, D91, Unio D74).
- **One blank line in a row is fine; two or more are refused** (D63, Unio D97).
- **`\r\n` counts as one line break,** and in text **`\`** makes the next character literal (D63, Unio D30, D144):
  `\"`, `\\` and `\{`. A `\` before any other character, as in `"\n"`, is refused, and so is a tab character inside
  text, since it can't be told from spaces (D92).
A line break or a tab inside text is written with the built-in names `{newln}` and `{tab}` (D118).

## Brackets

Each bracket has one job (D228, D232):

| Bracket | Its job | As |
|---|---|---|
| `( )` | a procedure's parameters, and its arguments at a call | `proc heal(hp : Int)`, `heal(10)` |
| `{ }` | the parts of something, listed: a list's items, a record's or a case's values or fields, pairs, and names taken back out | `{1, 2, 3}`, `Enemy{name: "Gob"}`, `hurt{amount : Int}`, `case hurt{amount}`, `labels {amount as by}` |
| `[ ]` | right after something, which one exactly, by labelled values: a new name's or a type's limits, or a value's part | `mut hp[min: 0] <- 30`, `hp : Int[min: 0]`, `xs[pos: 1]` |
| `< >` | a generic's types | `Maybe<Enemy>` |

Two jobs are exceptions to this, written with no mark (D230):
- **`( )` also groups maths,** as `(a + b) to ms`. A `(` straight after a name is a call; anywhere else it groups.
- **Text fills in its braces,** as `"{goblin'hp} hp"`, with `\{` for a brace as it is (D75).

**A comma means another one is coming, and no comma means that's the last** (D271). So a comma after the last item is refused,
on one line or split over several, and one left out between two items is refused, with the comma as the fix.

## Files

A script is one file ending in `.lohk` (D25).

**A script can use others, on its first line** (D276). `uses {…}` lists them, and in each one's `{ }`, what's taken out of it:

```
uses {
    enemies{Enemy, make_goblin},
    items{make as make_item}
}

goblin = make_goblin()
sword = make_item("Sword")
```

- **What's taken out is written bare,** as the script's own names are. `as` gives one another name, which settles a clash (D248,
  D71).
- **The game decides what each name gives,** through a door of its own. Usually it's the file of that name, without `.lohk`. A game
  that opens no such door refuses `uses`.

- **A script and everything it uses are one script, written in several files** (D277). Each file is there once, however many of the
  others use it, and they share one memory cap and one step budget. Two scripts a game loads apart never share anything, even
  when both use the same file (D49).
- **Only the file that made a name can change it** (D277). The others see it as it is now, and call its procedures to change it.

- **Everything a file makes at its top level can be taken out, unless it says `priv`** in front, as `priv proc random_hp -> Int` and
  `priv mut made_so_far <- 0`. Only its own file can use a `priv` one, and the game can't call it either (D278).

- **A file runs after the files it uses, and each one runs once** (D280). Files that use each other, straight or through others, are
  refused before anything runs, with the circle shown.
- **A folder holds files in its `{ }`, the way a file holds what's taken out of it** (D281), as `mobs{goblin{Goblin}, orc{Orc}}`.
  Names count from the top folder, whichever file they're in. A file and a folder of the same name are refused.

