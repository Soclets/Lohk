# 8. Built in

Lohk's built-ins are only what touches nothing outside the script, so they behave the same in every host (D11). Showing
text, asking, files, time, sound and randomness aren't built in: they're doors, if the host opens them (chapter 9).

| Built-in | What it does | Decided in |
|---|---|---|
| `sqrt(x)` | a `BinRat`'s square root, stopping on a negative number | D22, Unio D185 |
| `abs(x)` | an `Int`'s or `BinRat`'s distance from zero | D107, D243 |
| `min(a, b)`, `max(a, b)` | the smaller or the larger of two values of the same type, `Int` or `BinRat` | D107 |
| `clamp(x, low:, high:)` | `x`, pulled up to `low` or down to `high` if it's past either; all three of one type. It never stops because of `x`; `low` above `high` is a failed check, since no number fits | D107, D272 |
| `sin(x)`, `cos(x)`, `tan(x)` | an angle's sine, cosine and tangent; the angle in any `angle` unit, or a plain `BinRat` in radians | D109, D113 |
| `asin(x)`, `acos(x)`, `atan2(y:, x:)` | the angle for a sine, a cosine, or a point, as a plain `BinRat` in radians, or in `rads` when `atan2` is given values with units; `asin` and `acos` stop outside -1 to 1; `atan2` of 0 and 0 gives 0, -0.0 included | D109, D113, D133, D134 |
| `pi` | the `BinRat` nearest π | D109 |
| `lerp(a, to: b, by: t)` | the `BinRat` part of the way from `a` to `b`: `a` at `t` 0, `b` at `t` 1, past either end outside 0 to 1; `a` and `b` in one unit group | D114 |
| lists' and arrays' methods and facts | `\|> add`, `\|> remove`, `'len` | D22, D233, Unio D77 to D80 |

Unio's standard, chapter 9, has `sqrt` in full.

**Not decided:** every other built-in.
