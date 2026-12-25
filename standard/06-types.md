# 6. Types

**Changing, once measured:** past 34 digits a `Decimal` rounds only behind the point, never in front, and `HugeDecimal` goes,
if no benchmark gets more than 5% slower (D254, D251). Until then this chapter holds.

Lohk's types are Unio's, with Unio's rules for them (D16), except that Unio's `Whole` is called `Int` in Lohk (D187) and its
`Float` `BinRat` (D266). Unio's standard, chapter 7, has them in full; read its
examples in Lohk's syntax (README).

## Writing a type

**A type is written only where there's no value to see it from** (D262, D239): on a procedure's parameters, after `->` for
what comes out, and on a record's or a case's fields.

```
record Enemy
    name : Text
    hp : Int[min: 0]
    speed : BinRat[unit: px per secs]
    loot : List<Text>[len.max: 3]
    target : Maybe<Enemy>
end

proc find(name : Text, enemies : List<Enemy>) -> Maybe<Enemy>
proc roll_dice -> Int

// a name never has one
max_hp = 30
```

- **A spaced ` : ` stands before a type, and a tight `:` before a value,** as `Enemy{hp: 0}`. One written for the other is
  refused, with the right one as the fix (D261, D262).
- **A type with more than one blank to fill in labels each one,** as `Dict<key: Text, value: Int>`; one with a single
  blank, as `List<Text>`, doesn't (D31).
- **A type's limits follow it in `[ ]`,** as `Int[min: 0]` (D107).
- **A number's unit is a label in the same `[ ]`,** as `BinRat[unit: px per secs]`, before any limit, as `BinRat[unit: secs, min: 0]`
  (D111, D265).

## The types

| Type | What it holds | At the doors, in Rust |
|---|---|---|
| `Int` | an integer of any size, negatives included, limited only by the script's memory cap: 64 bits while it fits, and as many as it needs when it doesn't, which a script can't tell apart (D187, D243, D14) | `i64`, and one too big for that is a failed check |
| `Decimal` | an IEEE 754 decimal128 number: 34 decimal digits, exact for numbers written with that many, rounding past them (D116) | the building session's choice |
| `HugeDecimal` | a decimal number of any size, exact (D116) | the building session's choice |
| `BinRat` | a binary rational: a fraction whose bottom number is a power of two, stored as an IEEE 754 binary64 number, with `~` on inexact literals and Unio's rules for showing, rounding and comparing (Unio D155, D157, D175 to D184) | `f64` |
| `Bool` | `true` or `false` | `bool` |
| `Text` | text | `String` |
| `List<T>` | a list of `T`s, with an optional most it may hold, `len.max` (Unio D167) | `Vec` |
| `Array<T>[len: n]` | exactly `n` `T`s (Unio D167) | `Vec` |

- **`_` can split a number into groups of three digits,** counted leftwards from its end or its point, as `1_000_000` and
  `exactly 1_250_000.50`. It's only spelling, as in a name, so `1_000_000` is `1000000` (D255). Any other grouping is
  refused, with the right one as the fix. Lohk shows numbers without it, and text such as `"1_000"` isn't a number.
- **A number never starts with a leading zero,** as `007`; `0` itself and `0.5` are fine (D93).
- **`BinRat` is short for binary rational** (D266). It counts in twos: `0.5` is 1/2 and `0.75` is 3/4, so they fit exactly,
  and `0.1` is 1/10, so only the nearest one does, `~0.1`. It's what other languages call a float or a double. `Decimal`
  counts in tens. Both are floating-point numbers by IEEE 754, so the word float tells neither from the other.
- **A number with a point is a `BinRat`, and one without is an `Int`** (Unio D180), so a worked-out type is never in
  doubt for a literal: `speed = 2.0` makes a `BinRat`. One that can't be stored exactly is refused, and is written
  `~4.99` where close is enough, or `exactly 4.99` where it must be exact, which makes a `Decimal` (D240).
- **`Int` and `BinRat` don't mix quietly:** `(lives as BinRat) * speed` (Unio D162, D247), with a unit or without, so
  `wait(2 secs)` is refused where `wait` takes `0.0 secs`, with `wait(2.0 secs)` as the fix (D227).
- **A `Decimal` counts in tens,** so `0.1` is exactly 0.1. It holds 34 digits; past them it rounds, nearest with ties
  to even, and `/` rounds the same way. It never shows `~`, since what it shows is always exactly what it holds (D124).
  It keeps its trailing zeros as IEEE decimal128 does, so `1.50 + 1.50` shows `3.00`; `eq` compares amounts, so
  `3.00 eq 3.0` (D125). A `HugeDecimal` never rounds on `+`, `-` or
  `*`, and its `/` gives the exact answer or stops, as `/` on an `Int` does (D116, Unio D70, D155).
- **Where it always fits, a number becomes the bigger type by itself:** an `Int` into a `Decimal` or `HugeDecimal`,
  and a `Decimal` into a `HugeDecimal`. Every other way is written with `as` and
  can fail (D247), and a `BinRat` mixes quietly with none of them (D116).
- **`exactly` in front of a written number makes it a `Decimal`,** exactly as written: `mut gold <- exactly 4.99`. It
  goes only in front of a number written out; one already in a name is turned into a `Decimal` with `as Decimal` (D240, D247).
- **A number written with a point is a `Decimal` or `HugeDecimal` where one is wanted,** exactly as written, the other
  side of an operator included, so `gold + 0.5` and `gold > 0.5` just work with `gold` a `Decimal` (D116,
  D119).
- **Text counts graphemes by default,** what a person sees as one character: `'len` counts them, and `[pos:]`,
  `[offset:]` and `for_each` each give one grapheme as a `Text`. `'len.ucp` counts Unicode code points and `'len.bytes`
  UTF-8 bytes. Each Lohk version pins one Unicode version (D65, D66).
- **`|> split(by: t)` gives a `List<Text>`,** keeping empty pieces, and `|> split.no_empty(by: t)` drops them (D65,
  D233).
- **Splitting by empty text is refused while loading** wherever the empty text can be seen, as `split(by: "")`; one
  that only turns out empty while running is a failed check, as dividing by zero is (D89).
- **`eq` and `not_eq` compare two texts exactly,** character by character, with nothing normalised:
  `"Yes" not_eq "yes"`; `<` and `>` on text are refused for now, since text has no one right order (D64, D96).
- **`eq` and `not_eq` compare bigger values by their contents** (D95): records field by field; lists and arrays by
  length and their items in order; `Dict`s by their keys, each with an equal value, whatever order they were added in; and
  `one_of`s by their case and its values.
- **Text is written in double quotes, and joined only by filling it in with braces,** as in `"{first} {last}"` (D16,
  D75, D77, Unio D21, D201). Lohk has no operator for joining text: `&` is refused, and so is `+` on text, each with
  the braces form as the fix.
- **Maths:** `+`, `-`, `*`, `/`, `div.floor`, `div.trunc`, `rem` and `sqrt` (D22, Unio D27, D70, D71, D185). BinRats
  are checked after every operation (D18).
- **`**` raises to a power,** binding tighter than `*`, so `2 * x ** 2` is `2 * (x ** 2)` (D108). It follows maths
  order: a chain groups from the right, `2 ** 3 ** 2` being `2 ** (3 ** 2)`, and it comes before a negating `-`, so
  `-2 ** 2` is `-(2 ** 2)`, and `(-2) ** 2` is 4 (D132). `Int ** Int` gives an `Int` of whatever size
  it needs (D243), and a negative power of an `Int` is refused; `BinRat ** BinRat` gives a `BinRat`, correctly
  rounded (D50). The two don't mix.
- **Lists:** `{ }` literals (D228), `pos:` and `offset:`, the methods `add` and `remove` (D233), `'len`, `len.max` with its failure `full`, and
  `{all: value}` (D22, Unio D75 to D80, D167 to D169).
- **A list's `len.max` is part of its type:** moving a list into a limit at least as big, or none, is allowed, and into
  a smaller one it can fail with `full`, as `big_bag ?? {}`; a literal longer than its `len.max` is refused (D73).

```
mut bag[len.max: 10] <- {}
board[len: 64] = {all: 0}
```

A name's type is never written, only its limits, right after it (D239). `[len: 64]` makes `board` an array, and without
it `{…}` makes a list. An empty list takes its type from its first use (chapter 3).

A limit, as `len.max:` or `len:`, on a name or in a type, is an integer written there, or a name made at the top level from an
integer written there and never changed, with no `mut`, as `max_items = 10` and then
`bag[len.max: max_items] = {}`. Any other name, a calculation or a call is refused, since its value isn't
known while loading (D103).

## Units

Units are optional: any number can carry one, as `2.0 secs` or `exactly 4.99 dollars`, as Cyborg's do, and nothing is
ever required to (D111, D244):

```
wait(2 secs)
wait(500 ms)
total = 2 secs + 500 ms                  // 2500 ms
```

- **A number takes its unit bare, right after it,** as `2 secs`. Units belong to groups, and the group is written,
  as `time::secs`, only to settle a clash between two groups with a unit of the same name. A unit only ever stands
  after a number or in a type, so it never takes a word away from names (D111, D112).
- **Units of one group combine and convert by themselves when the result is exact:** `2 secs + 500 ms` is `2500 ms`,
  in the finer unit, so an `Int` stays exact, and a value goes where another unit of its group is wanted when it
  converts exactly. A conversion that can't be exact is refused, with the fix saying how to round. Units of different
  groups, as seconds and pixels, never combine by `+` or `-` (D120).
- **`per` writes a rate right where it's used,** as `120.0 px per secs`, with no declaration: multiplying and dividing
  work the units out, so `speed * dt` with `dt` in `secs` gives `px`, and a result is refused where its units don't
  fit (D113, D120).
- **Where a unit is expected, a plain number is refused,** with the unit added as the fix, so a door taking a time
  can't be given a bare `2` (D111).
- **Maths on numbers does the same maths on their units** (D267): `gravity * dt` is a speed with `gravity` as
  `900.0 px per secs per secs`, `dx * dx` is in `px times px`, and `sqrt` of that is in `px`. Units that cancel out leave a plain
  number (D246).
- **In a unit, `per` divides and `times` multiplies** (D275), each repeated as needed and read left to right, with no brackets:
  `px per secs per secs`, `px times px`, `newtons times metres`, and `per secs` with nothing in front (D267). Symbols are maths on
  values, so `(4.0 px) ** 2` is `16.0 px times px`, and `4.0 px ** 2` with no brackets is refused, with both ways to write it.
- **Units have short names,** as `secs` and `ms`, since their group says what they measure (D111).
- **`to` measures a value in a unit,** giving the plain number it reads as there: `total to secs` is `2.5` and
  `total to ms` is `2500` for `total` of `2500 ms` (D148, replacing D122's `in`, which stays the loop's).
  Maths before `to` needs brackets, as `(a + b) to ms`; `a + b to ms` is refused, with the brackets as the fix (D149). The value is unchanged; only a unit of its own group can measure
  it, and the result is a `BinRat` where it can't be an integer (D122).
- **A unit is an amount, a span, unless it's marked a point,** with the narrowing `.point`, as `px.point` for a place
  on screen or `secs.point` for a moment. A point plus a span is a point, a point minus a point is a span, and two
  points added are refused (D121).
- **A unit named with a prefix in front of an earlier unit needs no number** (D274): after `_::grams base`, `_::kilograms` is
  1,000 grams. Where a number is written, that's the number, whatever the name looks like. Only the units a group writes
  exist, so `kilopx` is refused.
- **Nine prefixes are built in** (D274): `micro`, `milli`, `centi`, `kilo`, `mega` and `giga`, which are metric, and `kibi`
  (1,024), `mebi` and `gibi`, which are binary. A script makes its own with `group.prefix`, as `_::dozen = 12` (D273).
- **Showing a unit follows Cyborg's units** where Lohk hasn't decided its own (D111).

Lohk's own unit groups are (D113):

| Group | Units |
|---|---|
| `time` | `ms`, `secs`, `mins`, `frames` |
| `angle` | `degs`, `rads`, `turns` |
| `distance` | `px`, `tiles` |

`frames` and `tiles` have no fixed size, so they convert only through a rate: `3.0 tiles * r`, with `r` as `16.0 px per
tiles`, or `90.0 frames / fps`, with `fps` as `60.0 frames per secs`, since units cancel when dividing by a rate (D246).
A bare `90.0 frames` is refused where a time is measured in a named unit (D246). Other units, as money or a game's own, a script or host declares as a group of
its own (D113).

A script declares a unit group of its own with `group.unit`, its members written `_::name` (D179), one of them marked
`base`, and each other one defined as so many of an earlier unit (D123):

```
group.unit money
    _::cents base
    _::dollars = 100 cents
end

price = 3 dollars + 50 cents             // 350 cents
```

An inexact ratio is written with `~`, as a `BinRat` is.

## Ranged numbers

Every kind of number can be given a lowest and a highest value (D107, D256), right after a name (D239), or as a type's
settings where a type is written, as `hp : Int[min: 0]` in a record:

```
mut gold[min: 0] <- 0
mut hp[min.clamp: 0, max.clamp: 100] <- 100
mut speed[min: 0.0, max: 12.5] <- 0.0
```

- **`min:` and `max:` are hard limits:** storing a value outside them stops the script with a failed check, and one
  Lohk can see while loading, as `gold[min: 0] = -5`, is refused (D18, D54, D107).
- **`min.clamp:` and `max.clamp:` pull a value back to that edge** each time one is stored, so `hp <- hp - 150` leaves
  `hp` at 0. Each edge chooses for itself (D107).
- **A ranged number is its type plus a check:** a plain `Int` goes into a `0[min: 0]` freely, checked or pulled
  back as it lands, and comes out with nothing to do. It lands wherever a value is stored: a name, a field, a list
  item, a parameter, and a `return` (D128).
- **Either can be left off,** and both are type settings, so each is a number written there or a top-level name made
  from one (D103).

For edges only known while the script runs, `clamp` does the same to one value (chapter 8).

**Not decided:** other types.

## Records

```
record Enemy
    name : Text
    hp : Int
    x : BinRat
    y : BinRat
end

mut goblin <- Enemy{name: "Goblin", hp: 30, x: 0.0, y: 0.0}
goblin'hp <- goblin'hp - 5
```

- **`record Name` declares a record,** its fields one per line, each with its type, closed by `end` (D20, D27).
- **It's built with `{ }`, naming every field (D228);** a field left out is refused (D27).
- **A record can start with `defaults {…}`,** as `defaults {speed: 1.0, is_boss: false}`, and any field in it can be left out when one
  is made (D282). Each is a plain value, as a procedure's defaults are (D42, D104), and it comes after `meets {…}` where there's one.
- **A field is read with `'`,** as `goblin'hp`, goblin's hp (D263), and changed only through a `mut` name. A record is a value: `b = a` gives `b`
  its own copy (D15, D27).
- **A change can reach through any depth of fields and positions** of a `mut` name, as `bodies[pos: 1]'vx <- 2.0`, with
  a method allowed at the end, as `goblin.items |> add("Gem")`; a `Dict` key partway along is refused, since a
  missing key would have nowhere to be dealt with: the value is taken out, changed and put back (D62, D90).
- **At the doors a record is a Rust struct** (D27).

- **A record can hold a record,** and a type can hold itself where a value can end, through a `one_of` case, a
  `List`, a `Dict` or a `Maybe`; with no way to end, as a field `next Node` in `record Node`, it's refused (D72).

### Methods

A record or a `one_of` can have methods: `proc`s written inside its block, after its fields or cases, each taking a
value of the type as its first parameter, and called only with `|>` after such a value (D163, D164, D233):

```
record Enemy
    name : Text
    hp : Int

    proc is_alive(enemy : Enemy) -> Bool
        return enemy'hp > 0
    end
end

goblin = Enemy{name: "Goblin", hp: 30}
alive = goblin |> is_alive
```

- **The value before `|>` is the first parameter,** and the rest are given in `( )` as any call's are; a method with
  nothing else to give is written bare, as a slide's steps are (D233).
- **Neither `'` nor `.` calls a method** (D233). **`a.b` is still an `a`, only more exact, and `a'b` is a's b, a part of a
  value** (D263): `spawn.boss` is a `spawn`, while `goblin'hp` and `names'len` are numbers.
- **Two types can each have a method of the same name,** as `size` on `Enemy` and on `Tree`, since a method is only
  ever reached through a value of its type.
- **A method that changes its value marks its first parameter `mut`,** as
  `proc take_damage(mut enemy : Enemy, amount : Int)`. Inside, it's a mutable variable; when the method ends, its value goes back into the variable it was called
  on, which must be mutable, as for `bag |> add("Gem")` (D165, Unio D77). A top-level variable can't be lent this way to a
  method that also reaches it directly (D165, as D69).
- **It also works on a field or a list item of a mutable variable,** as `enemies[pos: 1] |> take_damage(12)`, wherever a
  change can reach, the value going back into that place (D223, D62).
- **If such a method fails, what it was lent holds what it held before the call:** all or nothing (D224).
- **Any procedure's parameters can be `mut`,** under the same rules, with nothing written at the call; the editor
  marks each argument that can change (D225).

- **A record or `one_of` can be generic,** with its parameters in `< >` after its name, each saying what it takes,
  as `record Pair<?A: any.type, ?B: any.type>` and `one_of Result<?Value: any.type>`. Making a value works its types
  out from its fields, and where nothing does, as in `lost = Result.failed{reason: "lost"}`, it takes them from its first use (D222, D161,
  D219, D239).

**Not decided:** methods on types a script didn't declare; defaults for what a case carries.

## Dictionaries

```
mut stock <- {"sword": 1, "potion": 3}
stock[key: "potion"] <- 4
potions = stock[key: "potion"] ?? 0
```

- **A `Dict` holds values looked up by key,** each key once, its type written `Dict<key: Text, value: Int>` (D31). `Dict` is
  short for dictionary (D32).
- **Its literal writes the keys as values,** and `{:}` is an empty one; the same key twice in one literal is refused
  (D32, D73).
- **It's reached with `key:`;** setting a key through a `mut` name replaces its value or adds it (D32).
- **A missing key is the failure `missing`,** handled with `??` or `otherwise` (D32, Unio D23).
- **It keeps the order keys were added in,** and is copied as a whole, a Rust `HashMap` at the doors (D15, D32).

`for_each` goes through a `Dict`'s values in the order their keys were added, and `at key name` gives each key (D33):

```
for_each count at key item in stock
    show_msg("{item}: {count}")
end
```

- **`|> remove(key: k)`** takes a key out, failing with `missing` if it isn't there; **`|> has(key: k)`** gives a
  `Bool`; **`'len`** is the number of keys (D34, D233).
- **Keys can be `Int`, `Text` or `Bool`;** a `BinRat` key is refused (D34).

**Not decided:** lists and records as keys; other methods.

## Options

```
one_of Event
    idle
    hurt{amount : Int}
    healed{amount : Int, by : Text}
end

mut last <- Event.hurt{amount: 5}
```

- **`one_of` declares a type whose value is exactly one of its cases,** listed one per line, closed with `end`; one with no
  cases is refused, since no value of it could exist (D35, D36, D93).
- **A case may carry values, named in `{ }`,** declared as `hurt{amount : Int}` and built as a record is (D27, D35,
  D231).
- **A case is written as a narrowing of its type,** as `Event.hurt{amount: 5}` and `State.idle`; one the type doesn't
  have is refused at load time (D35, Unio D41).

`match` reads which case a value is (D37):

```
match last
    case hurt{amount}
        hp <- hp - amount
    case healed{by}
        show_msg("{by} healed you")
    case idle
end
```

- **Every case must be covered;** there's no catch-all (D37).
- **A case's values come out by name,** read-only, for that case's body, and a case takes out only the values it
  reads, in their declared order (D37, D61, D87).
- **A case runs until the next `case`,** and one `end` closes the `match` (D37, D102).

## `Maybe`

Lohk has no `nil`, `null` or `None`: a name of a type always holds a real value of that type (D38). "Might not be
there" is `Maybe<T>`, a built-in `one_of` with the cases `none` and `some{value T}`, read with `match` or given a
fallback with `??`, and Rust's `Option<T>` at the doors (D38):

```
target = nearest_enemy()
match target
    case some{value}
        attack(value)
    case none
end
id = nearest_enemy() ?? 0
```

A `Maybe` is made as any `one_of`'s case is (D35), as `Maybe.some{value: p}` or `Maybe.none`. Like `{}`, a
`Maybe.none` can't say its `T`, so it takes it from its first use (D239); a `return` into a procedure's written result
type already says it (D81).

`?? crash` on a `Maybe` stops the script with a failed check when it's `none`, as for a failure (D54, D79). `?? ignore`
on a `Maybe` is refused, since the name would be left with nothing in it, with `??` and a value as the fix (D79).

## Filling in text

Every text fills in what's in its braces, wherever it's written (D75, Unio D200):

```
mut msg <- "Hello, {player}"
show_msg("Correct! You got it in {tries} tries")
```

- **Braces hold a name, which may be followed by its fields and facts,** as `{goblin'name}` and `{names'len}`, never
  a calculation or a call; a name, field or fact that doesn't exist is refused at load time (D12, D28, Unio D29).
- **Every value shows as it's written in Lohk,** a list, record, `Dict` or `one_of` included, with text inside in its
  quotes and a `BinRat` with its `~` when it isn't exact: `"{bag}"` with `{"Gem", "Key"}` shows `{"Gem", "Key"}`, and
  `as Text` gives the same (D100, D247, Unio D155).
- **`{newln}` and `{tab}` give a line break and a tab,** built-in names filled in like any other, as
  `"Game over{newln}Score: {score}"`; no name can be `newln` or `tab` (D71, D118). They exist only in braces, so the
  text holding just a line break is `"{newln}"`, as in `save |> split(by: "{newln}")` (D129).
- **Empty braces, as `"{}"`, are refused,** with `"\{}"` as the fix (D93).
- **A brace to show as it is is written `\{`,** as in `"Type \{help}"`, which shows `Type {help}` (D63, D75, Unio
  D30).

A `BinRat` or an exact number in braces can take `places:` after a comma, showing exactly that many digits after the point, rounded to the
nearest with a tie going away from zero, and with no `~`, as Unio's chapter 7 has it (D94, Unio D175, D176, D178):

```
show_msg("Speed: {speed, places: 2}")       // Speed: 0.30
```

## Converting

**`a as b` gives `a` in the form `b`, and `a` itself doesn't change.** If `b` is a name, that's what it's called, as in
`labels {amount as by}` (chapter 4). If `b` is a type, that's what it's turned into (D247, D248):

```
guess = answer as Int ?? 0
speed = lives as BinRat
cost = answer as Decimal ?? exactly 0.0
```

- **`as` has no place in maths' order, so maths next to it needs brackets** (D249, Unio D72), as `to` does (D149):
  `speed * (lives as BinRat)` and `(a + b) as.floor Int`. Without them it's refused, with both ways to write it.
  Comparisons come after `as`, a `-` in front goes before it, and `??` belongs to what's right before it (Unio D81), so
  none of those need any.
- **`as` changes the type of number and leaves its unit alone** (D257, D227): with `left` as `5 secs`, `left as BinRat`
  is `5.0 secs`. A unit is taken off with `to`, as `left to secs`, and put on by multiplying, as `count * 1 secs`. A unit
  or a limit after `as` is refused; a limit goes on the name (D239).
- **Text can be read as any kind of number** (D258). Read as a whole number it fails with `not_an_int` when it isn't one
  (D187), and as a number with a point or an exact one with `not_a_number`, one too big for a `BinRat` included. A number
  a `BinRat` can't hold exactly, as `"0.1"`, gives the nearest one, shown as `~0.1`.
- **Text read as `Bool` gives `true` for `"true"` and `false` for `"false"`,** and fails with `not_a_bool` on any
  other text (D101).
- **Any value can be turned into text,** shown as it's written (D100).
- **The new number types take these operations** (D127):

  | | `Decimal` | `HugeDecimal` |
  |---|---|---|
  | `+`, `-`, `*`, comparisons | yes | yes, exact |
  | `/` | rounds to 34 digits | exact or stops |
  | `div.floor`, `div.trunc`, `rem` | a whole-valued `Decimal` and what's left | the same, exact |
  | `**` | whole powers, rounding past 34 digits | whole powers, exact |
  | `abs`, `min`, `max`, `clamp` | yes | yes |
  | `sqrt` | correctly rounded | exact or stops |
  | `lerp` | yes | no |
  | the angle built-ins | no | no |

- **Between the number types,** `as` converts every way that isn't automatic (D126): into a `Decimal` from a `HugeDecimal`, rounding to 34 digits; and into a
  `BinRat` from a decimal, to the nearest `BinRat`.
- **A number written with a point says how it's turned into a whole number,** after a dot (D248, Unio D178), and a bare
  `2.75 as Int` is refused, with a message listing them:

  | Written | Which way | 2.75 | -2.75 | 2.5 |
  |---|---|---|---|---|
  | `as.floor Int` | down | 2 | -3 | 2 |
  | `as.ceil Int` | up | 3 | -2 | 3 |
  | `as.trunc Int` | the end cut off | 2 | -2 | 2 |
  | `as.nearest Int` | the nearest, halves away from zero | 3 | -3 | 3 |
  | `as.nearest.even Int` | the nearest, halves to the even one | 3 | -3 | 2 |

- **A number written with a point says how it's turned into an exact one** (D250, D126): `as.shown Decimal` takes
  the number it shows, so `~0.1` gives exactly `0.1`, and `as.nearest Decimal` the nearest to what it holds,
  0.10000000000000000555…. A bare `as Decimal` on one is refused, with a message listing both.

- **Any other conversion is refused,** as text into a list, or an `Int` into a `Bool` (D101).
