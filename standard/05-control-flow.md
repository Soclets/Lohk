# 5. Control flow

## `if`

```
if guess < secret
    show_msg("Too low")
elif guess > secret
    show_msg("Too high")
else
    show_msg("Correct!")
end
```

- **No `:`** after `if`, `elif` or `else` (D9), **one `end`** for the whole `if` (D20).
- **`elif`** is short for "else if" (D10, D40). Unio writes `else if`, and Lohk's `elif` is a deliberate difference.
- **A condition must be a `Bool`:** `if lives` is refused, with `if lives not_eq 0` as the fix (D16, Unio D187).

## Comparisons and logic

`eq`, `not_eq`, `<`, `>`, `at_least` and `at_most` compare, and `and`, `or` and `not` combine (D22, D158, Unio D17,
D34, D190). Comparisons on `BinRat`s are exact (Unio D184).

**A comparison is a value: it turns into `true` or `false`** (D253). So it can be given a name, or go anywhere else a
value can:

```
x = 10

// true
compare = x > 5
```

`return` works the same way. It gives back the answer, not the number that was compared:

```
proc is_alive(enemy : Enemy) -> Bool
    // true with hp at 30, false with hp at 0
    return enemy'hp > 0
end
```

Unio's standard, chapter 5, has the rules in full.

## `while` and `break`

```
mut tries <- 0
while tries < 7 and not won
    tries <- tries + 1
end
```

`while` runs its body as long as its condition holds, and `break` leaves the loop (D22, Unio D19, D32). `eq` and
`not_eq` between two `BinRat`s are refused in a `while` condition (Unio D184).

## `for_each`

`for_each` is one keyword, its two words joined as `one_of`'s and `at_least`'s are (D146).

```
for_each name at pos i in names
    show_msg("{i}. {name}")
end
```

As in Unio (D22, Unio D171 to D174):
- **It goes through a `List` or an `Array`,** in order, or a `Dict`'s values, with `at
  key name` giving each key (D33); `at pos` and `at offset` on a `Dict` are refused, with `at key` as the fix (D105).
- **The item's name is new for each pass,** made by the `for_each` line, and ends with the loop.
- **`at pos i` or `at offset i`** gives the position too, counting from 1 or from 0.
- **What it goes through can't change inside it,** nor through a call that can change it, and a loop going through a
  top-level name can't pause; copying it into a name of its own first is the fix (D69).
- **`break` leaves it.**

Unio's standard, chapter 5, has the rules in full, except for `range`, which Lohk doesn't have (D238).

`for_each` goes through a text by graphemes, what a person sees as one character (D65, D66).

## `for`

`for` counts, with `from`, `to` or `before`, and `step_by` (D172):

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

- **`to` includes the last number, `before` stops short of it,** and `step_by` is optional, counting by 1, negative to
  count down. A step of 0, or one pointing away from the end, is refused where Lohk can see it and stops with a failed
  check otherwise (D172).
- **The counter is a new immutable variable for each pass,** ending with the loop; `break` leaves it.
- **`for_each` goes through items; `for` counts.** There's no `range` (D238): `for_each i in range(from: 1, to: 3)`, as
  other languages write it, is refused, with `for i from 1 to 3` as the fix.
- **`for` with `in`,** as Python writes `for x in xs`, is refused, with `for_each x in xs` as the fix.

- **`break` leaves the loop it's in, and `break name` the loop that makes that name** (D283), as `break y` inside `for x` inside
  `for y`. A `while` makes no name, so two of them are left with a `return`.

**Not decided:** other loops.
