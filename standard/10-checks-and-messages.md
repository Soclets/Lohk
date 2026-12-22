# 10. Checks and messages

## Checks

- **At load time:** types, names, unused names, braces in text, doors and narrowings, and every refusal. A script with
  any of these doesn't load (D17).
- **While running:** `Int` overflow, a bad list position, division by zero, a `Float` becoming infinite or NaN, and
  the limits. A failed check stops the script at its exact line (D14, D17, D18).
- **Floats are checked after every operation,** so every failed float check names its exact line (D18).
- **No check is ever dropped for speed.** One is removed only where it's proved unable to fail, as for a `for_each`
  position or maths on plain numbers (D17).

## Build modes

Wax has none: a script loads and runs one way in every host, with every check on. A host chooses a script's doors and
limits, never whether checking happens (D17).

## Messages

Every message goes to the host two ways (D26):
- **as ready-made text,** in Unio's layout (Unio's standard, chapter 11, Unio D54);
- **as its parts:** its kind (`refused` or `check failed`), file, line, column, and its `what`, `when`, `fix` and `why`.

```
refused: goblin.wax:4:5, line 4 column 5
 4 |     tires <- tries + 1
   |     ^^^^^
 what:    there's no variable `tires` to change
 why:     `name <- value` changes a mutable variable. A new one is made with `=`, as `tires = tries + 1`.
```

The wording follows Unio's rules: plain sentences, no error codes, no "did you mean" guesses (Unio D54).
**Messages describe a built-in value by how it's written, then give its type's name and what it's based on, in
brackets;** a script's own types go by their names (D241, D242):

```
refused: shop.wax:1:13, line 1 column 13
 1 | mut gold <- 4.99
   |             ^^^^
 what:    `4.99` can't be stored exactly; it becomes 4.990000000000000213…
 why:     a number written with a point (`Float`, IEEE 754 binary64) is stored in halves, quarters, eighths and so on.
          `1.0` and `0.5` fit exactly, but `0.1` and `4.99` don't. Write `~4.99` if close is enough, or `exactly 4.99` if
          it must be exact, such as money.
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

The Unicode version is the one this Wax pins (D65). A type with no standard behind it has only its name.

A `fix:` is given only when there's exactly one; otherwise `what:` says what's wrong (Unio D54, D235).

The refusals for a name never used and a `mut` name never changed are shown only when nothing else in the script is
refused, since a mistake elsewhere, as a misspelled name, can make either look true when it isn't. The script is refused
either way, and the editor's own marks don't wait (D236, D206, D207).

**Not decided:** each message's wording; a kind for a script stopped by a limit; how `?? crash`'s message reads in a
script.

## The same everywhere

A script, given the same calls and the same answers from its doors, gives the same results on every machine, bit for
bit, floats included (D50). A maths function Wax adds later must be correctly rounded (D50).

## Testing against Ralph

What Wax shares with Unio is compared against Unio's oracle, Ralph, as a black box, through a translator from Wax to
Unio and a fuzzer (D19).
