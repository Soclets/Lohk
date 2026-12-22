# Wax

Wax is a sandboxed scripting language for game mods. This extension brings it to VS Code.

## What it does

- **Refusals as you type.** Everything Wax would refuse is underlined in red, saved or not, with its fix one click
  away in the light bulb. There are no warnings or tips: red means Wax refuses it, and nothing else is marked.
- **Blocks close themselves:** press Enter after a line that opens a block, as `` proc heal(amount `0`) `` or `if hp < 10`,
  and its `end` is written under it. A procedure picked from the dropdown comes with its `()`.
- **Spacing that can't end up wrong.** Wax fixes its spacing so every script reads alike. You never fix it by hand:
  when you leave a line, the editor puts its spacing right.
- **Names not used yet** are marked once you leave the block they're made in, or their line at the top level, so
  you're never nagged while still writing.
- **Suggestions that know where you are,** from Wax's own reading and checking of the script: after a value's `.`,
  its fields and facts, and after `|>` its methods first; inside a call, what fits the value it wants first, and its labels; after `case`, the
  cases not handled yet; inside a record's `{ }`, the fields not given yet; where a type goes, types; at a line's
  start, the keywords its block allows; inside text, only within braces; inside a comment, nothing. No grey text appears for Tab to accept, from Wax or another extension such as Copilot,
  in `.wax` files (D198).
- **The Outline panel,** folding by block, every use of a name picked out, **Format Document**, a call's parameters
  shown as it's typed, and **Go to Symbol in Workspace** across every script.
- **Hover** shows a name's kind and type, a procedure's or door's first line, and its `///` note.
- **Go to definition, find every use, rename** everywhere. A door goes to its line in the game's `.d.wax` file.
- **Colouring** from the language server: variables, procedures, narrowings, methods, doors, types and labels each
  look different. Under Solarized Dark and Solarized Light, `.wax` files take Unio's colours by default, so a
  procedure and a name never share Solarized's one blue; the rest of the editor stays Solarized. Unio's colours also
  come as two themes, Unio Dark and Unio Light, offered once.
- **Lines where a script can pause** are marked in the gutter.
- **▶ Run** saves the script and runs it with `wax run`. A script that uses a game's doors says so, since it runs
  only in its game.
- **Debug** runs the script under Wax's debugger: breakpoints, stepping forwards and backwards, and changing `mut`
  names while paused. A game that turns the debugger on shows each of its scripts, and stepping back reaches its
  whole past, look-only before its last call.

## A game's doors

A game writes a description of its doors to a `.d.wax` file when it builds, and the extension reads it, so it knows
the game's doors with the game closed. A script no description covers is checked as `wax run` runs it, with
`show_msg`, `ask`, `rand` and `wait`.

## Settings

- `wax.typeNotes`: whether the editor writes a checked type note after a line that makes a name, as
  `` potions = stock[key: "potion"] ?? 0 \\ `0` ``: off (the default), where the value doesn't show its type, or on
  every name.
- `wax.blockNotes`: whether it writes a checked note after each `end` naming its block, as `end \\ if`. Off by
  default.

- `wax.unioColoursUnderSolarized`: whether `.wax` files take Unio's colours under Solarized Dark and Solarized Light.
  On by default; off gives Solarized's own colours. Other themes are never changed.

Every note in a file is checked whatever these say.

## Thanks

Unio Dark and Unio Light take their backgrounds and their colours for other languages from VS Code's own Solarized
Dark and Solarized Light themes (MIT License, Copyright (c) Microsoft Corporation), with Unio's colours for Wax's
kinds of code on top.
