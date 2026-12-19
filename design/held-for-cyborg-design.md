# Held for Cyborg's design session

What the design session owes Cyborg's design session, held by Tankun's choice ("save as later", 2026-12-19) to be sent
when Tankun says so. Removed once sent.

## How `|>` landed in Wax (D233, 2026-12-19)

Promised when passing on Tankun's suggestion that Cyborg call methods with Flint's `|>`:

- Wax took it as D233: `|>` has one meaning, the value on its left is the first argument of the call on its right, for
  methods and plain procedures alike, so a method call and a slide are the same thing.
- A method is called only with `|>`: `goblin |> take_damage(12)`, `stock |> remove(key: "sword") ?? ignore`, and one
  with nothing else to give is written bare, `goblin |> is_alive`, as a slide's steps are.
- `.` never calls a method; it reads fields (`goblin.hp`), facts (`.len`), families and narrowings (`spawn.boss(…)`,
  `be.Text`) and units (`.point`).
- Plain procedures keep D22: one or two calls written as calls, three or more as a slide.
- A statement with two or more `|>` ends with `;` (widening D180 from slides to method chains), as
  `goblin |> hit(5) |> heal(2);`; a single `|>` needs none, so ordinary method calls carry no `;`.
