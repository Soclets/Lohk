# 9. Hosts

A host is the program that embeds Lohk: a Rust program, or one in any language that can call C, through Lohk's C API
(D1, D136). This chapter says what a script sees of it, which is the same either way; how a host's code calls Lohk is
the building session's to propose.

## Loading and calling

- **Loading a script checks it and runs its top level once,** setting things up (D4, D17). A refused script doesn't
  load, and the host gets the messages (D17, D26).
- **The host then calls the script's procedures by name,** whenever its own events happen, as a game engine calls an
  enemy's `on_hit` (D4). The call is checked against the types in the procedure's header (D81).
- **A host calls a method by its type and name,** as `"Enemy.take_damage"`, giving the value first, and gets back
  every `mut` parameter's changed value; a generic procedure's types are filled in by its arguments, and a call they
  don't fit is refused with an error (D226).
- **A script with no procedures is a program,** run once from top to bottom (D4).
- **A host can load a script from its text, or from a bytecode file compiled ahead of time,** which Lohk verifies
  before loading and refuses if it's been changed or comes from another Lohk version. The script means the same
  either way (D141). A damaged or out-of-date file is always refused; a host can also require each file to be
  signed with its own key, using ML-DSA, so a file changed in any way is refused (D169).

## Doors

- **Doors are the only way a script reaches outside itself.** Each is a procedure the host makes and names; Lohk defines
  none (D11).
- **A host gives a script doors only,** not ready-made values: a script gets what it needs through a door, once, at its
  top level, as in `ws = get_service("Workspace")` (D23).
- **A door's name, and its narrowings' names, follow Lohk's spelling,** checked when the host opens it (D24).
- **A host can give its doors narrowings,** declared with the door, working exactly like Lohk's own; an unknown one is
  refused at load time, with the door's real narrowings listed (D13, Unio D102).
- **Values cross the doors as copies,** and the host's own objects arrive as IDs (D15).
- **A door can take a unit,** as `wait(2 secs)`, or a plain number with its label saying the unit, as
  `wait(seconds: 2)`; the host chooses (D111, chapter 6).

- **A host can open types too,** its own records and `one_of`s, made with `#[derive(Lohk)]` (D48). A script uses them
  by name without declaring them, as it uses a door, and declaring a type of the same name is refused (D71, D85).
- **A door can fail,** with failures the host declares, handled like any other (D44).

- **A door can have labels,** chosen by its host, as `wait(seconds: 2)` (D55).
- **A host writes a description of its doors and types to a file,** generated from them when it builds, for the
  language server to read, so an editor knows them with the game closed (D189).
- **That description is written in Lohk:** each door as a procedure's first line with no body, and the host's types,
  unit groups and narrowings as Lohk writes its own. Each door is a procedure description, its first line with its
  `labels` and `defaults` lines, with no body, closed by `end`, which is allowed only there (D190, D210, D213).
- **A host can name its doors' parameters;** otherwise each is named after its label, or `value`, `value_2` and on.
  The names show only in the description and on hover, never in a call (D211).
- **A door that can pause has a `pauses` line** in its description, under its first line, allowed only in a `.d.lohk`
  file (D213).
- **Its file ends in `.d.lohk`,** as `game.d.lohk`, with the host choosing the rest of the name, and isn't loaded as a
  script (D191).
- **It starts by listing the scripts it's for,** as `scripts {"enemies/*.lohk"}`, paths counted from its own folder
  with `*` for any name, written by the host from how it chooses each script's doors (D192).
- **A script no description covers is checked against the doors `lohk run` gives it,** as VS Code's ▶ runs it, and the
  editor's status line says so (D214).
- **A host with its own editor can build the language server in,** as a library, and hand it its doors directly,
  with no `.d.lohk` file (D199).
- **A host can turn on Lohk's debugger,** which speaks DAP, so an editor can pause its running scripts; it's off unless
  turned on (D202).
- **A breakpoint pauses only its own script;** the game and other scripts carry on, and a paused script spends no
  steps (D203).
- **A breakpoint in a script's top level pauses its loading** until the editor continues (D215).
- **The debugger can change a paused script's `mut` names,** only to values a `<-` would accept there (D204, D237).
- **The debugger steps backwards too,** replaying a script with the doors' results it recorded, which D50 makes
  exact; nothing is recorded without the debugger (D205).

**Not decided:** defaults on doors.

## Scripts apart, and pausing

- **In a running game, the past before the host's last call is look-only:** seen in full, never changed or gone on
  from (D217).
- **Each loaded script is fully separate,** with its own names, memory, limits and doors; two never share a value, and
  talk only through the host's doors (D15, D49).
- **A door can pause a script,** and the host resumes it later, as `wait(seconds: 2)` in a patrol might (D49).
- **Each call into a script is a task.** While one is paused, the host can call the script again; only one task runs
  at a time, they switch only at pauses, and they share the script's top-level names (D51).
- **A host declares which doors can pause;** Lohk works out which procedures can, from their bodies, and the language
  server marks every line where a pause can happen. Nothing is written at a call (D52).
- **The host can cancel a paused task,** ending it at its pause, while the script's other tasks carry on (D54).
- **A failed check or a limit in any task stops the whole script,** all its tasks, since a task stopped halfway may
  have left shared names half-changed (D54).
- **A script runs one thing at a time;** there's no parallelism inside it (D49).

## Limits

Each script gets a step budget and a memory cap, set by the host (D14):
- **A call into the script that runs past its step budget stops there,** at the same place on every machine. The
  budget counts each run between pauses, so each resume starts a fresh one (D53).
- **A script that would hold more than its cap stops** the same way. The cap covers the whole script, all its tasks
  together (D53).
- **Both count only the copies that really happen,** so a copy no name needs (D186) costs no steps and no memory.
- **The host gets control back, told why,** and decides what happens next. A stopped script never crashes the host.

**Not decided:** what a step is, the limits' defaults, and how the host is told; the building session proposes them
(D14).
