# Wax's benchmark results

Written by `wax-bench report` (see `bench/run.sh`). The benchmarks are D57's and D184's, run by D58's rules: every benchmark in every kind, every number saying its kind, and every answer checked before its time counts.

## Setup

- **Machine:** Apple M5, 10 cores, 24 GB.
- **System:** macOS 27.3 (27.3.0).
- **Wax:** this repository, built by `rustc 1.96.1 (31fca3adb 2026-06-26)`, release profile (optimised, link-time optimisation, one code unit).
- **Luau:** `0.736.0`, its interpreter, with native code generation off (the default of the `luau` command).
- **LuaJIT:** `LuaJIT 2.1.1787165859 -- Copyright (C) 2005-2026 Mike Pall. https://luajit.org/`, with `-joff` (its interpreter alone, a bar for goal 1 by D142) and without (its JIT on, for reference). It runs the Luau programs as they are, which are plain Lua.
- **Node:** `v24.16.0`, with `--jitless` (only Ignition, V8's bytecode interpreter) and without (V8's JITs on).
- **Java:** `openjdk version "26.0.2.1" 2026-08-18`, with `-Xint` (HotSpot's bytecode interpreter alone) and without (its JITs on, warmed up 30 times), for reference. Each program is compiled by `javac` first, outside its timing.
- **Python:** `Python 3.14.7`, with `gmpy2` `2.3.2` (on GMP), in `target/bench-python`, which `bench/run.sh` makes; Python's `decimal` is on libmpdec `4.0.1`.
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 3.02 3.04 3.00 }` before, `{ 3.02 2.88 2.91 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 30.53 ms | 71.11 ms | **met**: Wax takes 43% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 58.35 ms | 77.74 ms | **met**: Wax takes 75% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 20.41 ms | 29.43 ms | **met**: Wax takes 69% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 104.67 ms | 221.29 ms | **met**: Wax takes 47% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 28.59 ms | 32.80 ms | **met**: Wax takes 87% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 371.08 µs | 161.38 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 114.30 ms | 148.84 ms | **met**: Wax takes 77% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.23 ms | 3.94 ms | **met**: Wax takes 57% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 20 ns | 37 ns | **met**: Wax takes 55% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 187 ns | 205 ns | **met**: Wax takes 91% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 5.26 µs | 5.39 µs | **met**: Wax takes 98% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 30.53 ms | 33.89 ms | **met**: Wax takes 90% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 58.35 ms | 109.64 ms | **met**: Wax takes 53% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 20.41 ms | 50.25 ms | **met**: Wax takes 41% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 104.67 ms | 178.21 ms | **met**: Wax takes 59% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 28.59 ms | 32.94 ms | **met**: Wax takes 87% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 371.08 µs | 42.45 ms | **met**: Wax takes 0.9% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 114.30 ms | 147.71 ms | **met**: Wax takes 77% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.23 ms | 3.16 ms | **met**: Wax takes 70% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 20 ns | 30 ns | **met**: Wax takes 69% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 187 ns | 195 ns | **met**: Wax takes 96% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 5.26 µs | 1.93 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 599 ns | 302 ns | **met**: Wax takes 198% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 153 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 42.03 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 11 ns | a Rust door: 7 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.5× a Rust door's time |
| D155. Faster than Python's built-ins | `Int`: 3000 factorial, 9,131 digits | 1.39 ms | 1.65 ms | **met**: Wax takes 84% of its time |
| D155. Faster than Python's built-ins | `Int`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.49 ms | 1.59 ms | **met**: Wax takes 93% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 118.96 ms | 177.97 ms | **met**: Wax takes 67% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 69.56 ms | 90.17 ms | **met**: Wax takes 77% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | ? | ? | not measured |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | ? | ? | not measured |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 30.53 ms | 95.41 ms | **met**: Wax takes 32% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 58.35 ms | 194.54 ms | **met**: Wax takes 30% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 28.59 ms | 55.91 ms | **met**: Wax takes 51% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 371.08 µs | 548.88 µs | **met**: Wax takes 68% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 20 ns | host call 44 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |
| 4. A 10,000-line script loads in under 100 ms | a generated script of 9996 lines | 5.88 ms best of 10 | 100 ms | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 30.53 ms | 93.69 ms | 71.11 ms | 33% |
| n-body, 100,000 steps | 58.35 ms | 69.59 ms | 77.74 ms | 84% |
| spectral-norm, size 200 | 20.41 ms | 29.63 ms | 29.43 ms | 69% |
| fannkuch-redux, 9 | 104.67 ms | 140.84 ms | 221.29 ms | 74% |
| word count, 500,000 words | 28.59 ms | 818.60 ms | 32.80 ms | 3.5% |
| text building, 20,000 joins | 371.08 µs | 124.83 ms | 161.38 ms | 0.3% |
| binary-trees, depth 14 | 114.30 ms | 162.35 ms | 148.84 ms | 70% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 84.76 ms | 1.89 ms | 83.31 ms | 100.90 ms | 3.0 MB | 363 B | 907.67 µs cold, 458 ns warm; 2.68 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 211.32 ms | 5.02 ms | 208.24 ms | 206.02 ms | 4.6 MB | 339 B | 5.40 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 94.88 ms | 704.32 µs | 94.07 ms | 93.47 ms | 1.7 MB | 339 B | 2.45 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 46.24 ms | 324.00 µs | 45.61 ms | 47.36 ms | 2.0 MB | 339 B | 2.42 ms as a whole process |  |
| Node `--jitless` | Purpose | 331.66 ms | 2.18 ms | 327.74 ms | 330.19 ms | 43.3 MB | 362 B | 18.91 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 125.51 ms | 332.92 µs | 125.13 ms | 131.78 ms | 49.4 MB | 362 B | 18.79 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 124.76 ms | 539.56 µs | 124.18 ms | 126.07 ms | 49.2 MB | 362 B | 19.50 ms as a whole process |  |
| Java `-Xint` | Purpose | 201.04 ms | 1.59 ms | 199.49 ms | 208.62 ms | 35.7 MB | 373 B | 17.62 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 43.23 ms | 245.87 µs | 42.90 ms | 46.09 ms | 39.1 MB | 373 B | 17.68 ms as a whole process |  |
| Wax | Normal | 30.53 ms | 258.89 µs | 30.04 ms | 30.36 ms | 2.9 MB | 153 B | 105.17 µs cold, 333 ns warm; 2.59 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 71.11 ms | 211.31 µs | 70.82 ms | 71.79 ms | 4.6 MB | 143 B | 5.07 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 33.89 ms | 157.76 µs | 33.68 ms | 33.91 ms | 1.7 MB | 143 B | 2.37 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.96 ms | 38.62 µs | 7.92 ms | 8.17 ms | 2.0 MB | 143 B | 2.46 ms as a whole process |  |
| Node `--jitless` | Normal | 95.41 ms | 873.80 µs | 94.33 ms | 93.80 ms | 43.2 MB | 137 B | 19.33 ms as a whole process |  |
| Node (JIT), from cold | Normal | 10.61 ms | 398.05 µs | 10.10 ms | 11.10 ms | 48.5 MB | 137 B | 19.29 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 9.62 ms | 68.49 µs | 9.48 ms | 10.68 ms | 48.6 MB | 137 B | 19.42 ms as a whole process |  |
| Java `-Xint` | Normal | 93.69 ms | 1.43 ms | 91.94 ms | 101.53 ms | 35.5 MB | 153 B | 17.36 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.37 ms | 68.47 µs | 3.29 ms | 3.78 ms | 38.9 MB | 153 B | 20.39 ms as a whole process |  |
| Wax | Ceil.source | 33.81 ms | 398.29 µs | 33.46 ms | 34.45 ms | 2.9 MB | 153 B | 114.29 µs cold, 333 ns warm; 2.93 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 35.62 ms | 572.04 µs | 34.64 ms | 55.41 ms | 2.9 MB | 153 B | 1.33 ms cold, 750 ns warm; 2.55 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 29.21 ms | 297.37 µs | 28.57 ms | 48.13 ms | 2.5 MB | 153 B | 1.07 ms cold, 583 ns warm; 2.63 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 29.33 ms | 424.47 µs | 28.59 ms | 42.04 ms | 2.4 MB | 153 B | 714.29 µs cold, 458 ns warm; 2.52 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 71.70 ms | 2.61 ms | 70.27 ms | 73.42 ms | 4.6 MB | 143 B | 5.04 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.68 ms | 97.70 µs | 33.52 ms | 33.63 ms | 1.7 MB | 143 B | 2.44 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 6.97 ms | 10.45 µs | 6.95 ms | 7.14 ms | 2.0 MB | 143 B | 2.29 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 94.75 ms | 4.95 ms | 91.38 ms | 93.39 ms | 43.2 MB | 137 B | 22.37 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 10.70 ms | 180.83 µs | 10.53 ms | 12.07 ms | 48.6 MB | 137 B | 21.04 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 11.10 ms | 192.71 µs | 10.84 ms | 11.19 ms | 48.6 MB | 137 B | 21.58 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 93.44 ms | 2.37 ms | 90.13 ms | 108.33 ms | 35.5 MB | 153 B | 18.20 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.41 ms | 67.77 µs | 3.36 ms | 4.22 ms | 38.9 MB | 153 B | 19.54 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 50.70 ms | 2.76 ms | 48.49 ms | 54.87 ms | 2.9 MB | 527 B | 166.00 µs cold, 375 ns warm; 2.72 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 95.46 ms | 421.07 µs | 94.63 ms | 94.01 ms | 4.6 MB | 433 B | 5.04 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 86.92 ms | 1.61 ms | 85.32 ms | 82.14 ms | 1.7 MB | 433 B | 2.77 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 7.52 ms | 35.65 µs | 7.48 ms | 7.60 ms | 1.8 MB | 433 B | 2.49 ms as a whole process |  |
| Node `--jitless` | Purpose | 341.41 ms | 89.56 ms | 272.66 ms | 276.77 ms | 46.3 MB | 460 B | 25.93 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 21.66 ms | 733.33 µs | 20.70 ms | 23.90 ms | 50.4 MB | 460 B | 20.35 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 19.71 ms | 451.88 µs | 18.85 ms | 19.95 ms | 50.2 MB | 460 B | 21.89 ms as a whole process |  |
| Java `-Xint` | Purpose | 108.85 ms | 2.00 ms | 107.10 ms | 122.43 ms | 35.5 MB | 522 B | 19.58 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 6.79 ms | 147.27 µs | 6.63 ms | 24.01 ms | 39.0 MB | 522 B | 19.96 ms as a whole process |  |
| Wax | Normal | 58.35 ms | 1.11 ms | 56.95 ms | 59.99 ms | 3.5 MB | 3.4 KB | 350.38 µs cold, 458 ns warm; 3.00 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 77.74 ms | 1.27 ms | 76.65 ms | 74.84 ms | 4.6 MB | 3.0 KB | 5.42 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 109.64 ms | 25.89 ms | 84.11 ms | 79.23 ms | 1.7 MB | 3.0 KB | 2.70 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.86 ms | 27.61 µs | 5.84 ms | 6.08 ms | 2.0 MB | 3.0 KB | 2.93 ms as a whole process |  |
| Node `--jitless` | Normal | 194.54 ms | 2.83 ms | 189.73 ms | 199.79 ms | 48.1 MB | 3.1 KB | 21.10 ms as a whole process |  |
| Node (JIT), from cold | Normal | 4.03 ms | 54.53 µs | 3.97 ms | 6.14 ms | 52.0 MB | 3.1 KB | 19.74 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 4.17 ms | 19.86 µs | 4.15 ms | 5.82 ms | 51.8 MB | 3.1 KB | 20.17 ms as a whole process |  |
| Java `-Xint` | Normal | 69.59 ms | 2.39 ms | 67.77 ms | 76.02 ms | 35.5 MB | 3.4 KB | 19.51 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 4.37 ms | 171.31 µs | 4.23 ms | 10.46 ms | 40.7 MB | 3.4 KB | 23.87 ms as a whole process |  |
| Wax | Ceil.source | 57.04 ms | 4.16 ms | 52.89 ms | 62.61 ms | 3.4 MB | 3.4 KB | 385.17 µs cold, 500 ns warm; 3.27 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 54.51 ms | 1.53 ms | 51.90 ms | 61.27 ms | 3.4 MB | 3.4 KB | 390.83 µs cold, 375 ns warm; 2.88 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 44.19 ms | 214.29 µs | 43.77 ms | 42.79 ms | 3.1 MB | 3.4 KB | 376.88 µs cold, 250 ns warm; 2.79 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 42.94 ms | 212.80 µs | 42.44 ms | 41.89 ms | 3.0 MB | 3.4 KB | 334.29 µs cold, 333 ns warm; 2.95 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 88.28 ms | 7.48 ms | 77.96 ms | 74.84 ms | 4.6 MB | 3.0 KB | 7.12 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 86.50 ms | 2.71 ms | 83.40 ms | 89.70 ms | 1.7 MB | 3.0 KB | 2.95 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 6.09 ms | 20.72 µs | 6.07 ms | 6.30 ms | 2.0 MB | 3.0 KB | 2.93 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 215.53 ms | 29.68 ms | 192.17 ms | 240.70 ms | 47.9 MB | 3.1 KB | 21.30 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 4.30 ms | 22.25 µs | 4.27 ms | 6.23 ms | 52.0 MB | 3.1 KB | 20.15 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 4.16 ms | 15.04 µs | 4.13 ms | 5.83 ms | 51.8 MB | 3.1 KB | 19.52 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 68.70 ms | 2.61 ms | 65.41 ms | 75.50 ms | 35.5 MB | 3.4 KB | 19.36 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 4.33 ms | 85.46 µs | 4.26 ms | 10.60 ms | 40.6 MB | 3.4 KB | 22.10 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 15.97 ms | 513.64 µs | 15.45 ms | 17.14 ms | 3.0 MB | 381 B | 153.25 µs cold, 333 ns warm; 2.94 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 50.82 ms | 349.98 µs | 50.33 ms | 50.31 ms | 4.6 MB | 366 B | 5.54 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 83.01 ms | 235.23 µs | 82.45 ms | 85.71 ms | 1.7 MB | 366 B | 2.74 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 23.91 ms | 290.72 µs | 23.68 ms | 25.21 ms | 1.9 MB | 366 B | 2.46 ms as a whole process |  |
| Node `--jitless` | Purpose | 410.89 ms | 20.27 ms | 384.30 ms | 404.92 ms | 48.4 MB | 398 B | 19.43 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 37.45 ms | 40.94 ms | 17.03 ms | 20.88 ms | 52.6 MB | 398 B | 20.48 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 17.09 ms | 287.61 µs | 16.71 ms | 19.58 ms | 55.3 MB | 398 B | 20.24 ms as a whole process |  |
| Java `-Xint` | Purpose | 83.15 ms | 1.12 ms | 80.40 ms | 96.03 ms | 35.6 MB | 426 B | 18.77 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.93 ms | 148.99 µs | 9.73 ms | 16.06 ms | 39.3 MB | 426 B | 18.38 ms as a whole process |  |
| Wax | Normal | 20.41 ms | 280.47 µs | 19.89 ms | 20.23 ms | 3.2 MB | 1.1 KB | 183.46 µs cold, 291 ns warm; 2.67 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 29.43 ms | 605.50 µs | 28.74 ms | 27.97 ms | 4.6 MB | 981 B | 5.12 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 50.25 ms | 1.15 ms | 48.73 ms | 49.97 ms | 1.8 MB | 981 B | 2.27 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.57 ms | 12.80 µs | 1.55 ms | 1.76 ms | 2.0 MB | 981 B | 2.50 ms as a whole process |  |
| Node `--jitless` | Normal | 67.58 ms | 1.28 ms | 66.47 ms | 65.58 ms | 48.3 MB | 1.0 KB | 19.52 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.67 ms | 225.60 µs | 1.54 ms | 3.60 ms | 52.9 MB | 1.0 KB | 18.95 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.66 ms | 12.18 µs | 1.64 ms | 3.36 ms | 52.8 MB | 1.0 KB | 19.36 ms as a whole process |  |
| Java `-Xint` | Normal | 29.63 ms | 529.52 µs | 28.83 ms | 31.37 ms | 36.4 MB | 1.1 KB | 17.86 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 839.73 µs | 87.05 µs | 806.29 µs | 5.96 ms | 41.5 MB | 1.1 KB | 20.11 ms as a whole process |  |
| Wax | Ceil.source | 20.58 ms | 361.40 µs | 20.24 ms | 21.83 ms | 3.2 MB | 1.1 KB | 202.92 µs cold, 291 ns warm; 2.79 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 19.25 ms | 343.26 µs | 18.90 ms | 19.54 ms | 3.2 MB | 1.1 KB | 190.29 µs cold, 375 ns warm; 2.63 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 20.26 ms | 202.08 µs | 19.75 ms | 19.96 ms | 2.7 MB | 1.1 KB | 143.25 µs cold, 209 ns warm; 2.61 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 20.32 ms | 140.68 µs | 19.97 ms | 20.34 ms | 2.8 MB | 1.1 KB | 147.21 µs cold, 209 ns warm; 2.65 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 29.11 ms | 725.28 µs | 28.62 ms | 27.82 ms | 4.6 MB | 981 B | 4.91 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 47.91 ms | 293.24 µs | 47.58 ms | 46.74 ms | 1.8 MB | 981 B | 2.42 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.59 ms | 24.97 µs | 1.56 ms | 1.78 ms | 2.0 MB | 981 B | 2.30 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 66.71 ms | 699.20 µs | 66.13 ms | 65.57 ms | 48.2 MB | 1.0 KB | 19.73 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.67 ms | 183.05 µs | 1.54 ms | 3.60 ms | 52.8 MB | 1.0 KB | 18.41 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.66 ms | 27.58 µs | 1.62 ms | 3.71 ms | 52.7 MB | 1.0 KB | 19.23 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 28.78 ms | 363.82 µs | 27.95 ms | 30.84 ms | 36.3 MB | 1.1 KB | 17.92 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 833.68 µs | 60.11 µs | 806.29 µs | 5.78 ms | 41.8 MB | 1.1 KB | 20.43 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Int` maths. Purpose isolates reversing a list of 16 integers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 91.21 ms | 4.31 ms | 86.10 ms | 90.82 ms | 2.9 MB | 580 B | 137.21 µs cold, 333 ns warm; 2.91 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 92.85 ms | 2.51 ms | 90.12 ms | 101.89 ms | 4.6 MB | 518 B | 5.08 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 57.95 ms | 1.28 ms | 56.07 ms | 53.41 ms | 1.7 MB | 518 B | 2.58 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.66 ms | 35.14 µs | 6.58 ms | 6.64 ms | 2.0 MB | 518 B | 2.49 ms as a whole process |  |
| Node `--jitless` | Purpose | 163.86 ms | 1.93 ms | 160.28 ms | 161.40 ms | 43.2 MB | 563 B | 21.45 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 4.10 ms | 26.73 µs | 4.07 ms | 5.34 ms | 49.3 MB | 563 B | 19.89 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 4.00 ms | 100.76 µs | 3.89 ms | 4.76 ms | 49.4 MB | 563 B | 20.75 ms as a whole process |  |
| Java `-Xint` | Purpose | 90.74 ms | 2.52 ms | 88.01 ms | 102.04 ms | 35.5 MB | 573 B | 18.21 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 4.05 ms | 66.80 µs | 3.98 ms | 7.55 ms | 39.1 MB | 573 B | 20.54 ms as a whole process |  |
| Wax | Normal | 104.67 ms | 2.02 ms | 102.81 ms | 116.44 ms | 3.1 MB | 1.8 KB | 296.33 µs cold, 416 ns warm; 2.89 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 221.29 ms | 2.45 ms | 215.04 ms | 219.93 ms | 4.6 MB | 1.7 KB | 5.20 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 178.21 ms | 15.41 ms | 149.59 ms | 150.44 ms | 1.7 MB | 1.7 KB | 3.29 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 59.33 ms | 2.09 ms | 56.54 ms | 60.71 ms | 2.1 MB | 1.7 KB | 2.82 ms as a whole process |  |
| Node `--jitless` | Normal | 191.38 ms | 24.41 ms | 174.72 ms | 181.42 ms | 45.4 MB | 1.7 KB | 21.42 ms as a whole process |  |
| Node (JIT), from cold | Normal | 16.68 ms | 372.32 µs | 16.39 ms | 17.84 ms | 51.9 MB | 1.7 KB | 22.64 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 15.47 ms | 269.18 µs | 15.24 ms | 18.42 ms | 52.1 MB | 1.7 KB | 19.71 ms as a whole process |  |
| Java `-Xint` | Normal | 140.84 ms | 2.03 ms | 139.18 ms | 148.07 ms | 48.1 MB | 1.7 KB | 21.10 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 14.17 ms | 154.79 µs | 13.82 ms | 24.99 ms | 72.4 MB | 1.7 KB | 21.55 ms as a whole process |  |
| Wax | Ceil.source | 112.84 ms | 4.57 ms | 107.90 ms | 131.26 ms | 3.1 MB | 1.8 KB | 225.88 µs cold, 417 ns warm; 2.87 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 103.88 ms | 542.80 µs | 103.07 ms | 105.63 ms | 3.2 MB | 1.8 KB | 190.83 µs cold, 375 ns warm; 2.86 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 107.03 ms | 2.50 ms | 104.96 ms | 105.91 ms | 2.8 MB | 1.8 KB | 152.54 µs cold, 208 ns warm; 3.05 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 111.04 ms | 2.06 ms | 107.97 ms | 113.76 ms | 2.8 MB | 1.8 KB | 165.58 µs cold, 208 ns warm; 2.75 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 231.56 ms | 8.65 ms | 215.92 ms | 221.29 ms | 4.6 MB | 1.7 KB | 5.45 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 147.82 ms | 5.75 ms | 144.87 ms | 154.53 ms | 1.7 MB | 1.7 KB | 2.39 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 49.16 ms | 408.62 µs | 48.49 ms | 49.08 ms | 2.1 MB | 1.7 KB | 2.41 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 166.60 ms | 2.88 ms | 159.86 ms | 158.12 ms | 45.4 MB | 1.7 KB | 19.47 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.97 ms | 108.24 µs | 14.79 ms | 16.52 ms | 51.9 MB | 1.7 KB | 19.53 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.80 ms | 40.71 µs | 14.70 ms | 16.38 ms | 52.1 MB | 1.7 KB | 18.66 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 133.30 ms | 1.90 ms | 131.36 ms | 143.80 ms | 48.2 MB | 1.7 KB | 19.83 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 13.85 ms | 365.66 µs | 13.37 ms | 25.83 ms | 79.2 MB | 1.7 KB | 18.46 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 60.50 ms | 1.33 ms | 58.22 ms | 63.38 ms | 3.5 MB | 489 B | 136.62 µs cold, 459 ns warm; 2.71 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 66.27 ms | 608.26 µs | 65.31 ms | 66.93 ms | 4.6 MB | 540 B | 5.29 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 36.79 ms | 311.68 µs | 36.19 ms | 37.40 ms | 1.9 MB | 540 B | 2.43 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 4.89 ms | 38.63 µs | 4.84 ms | 5.36 ms | 2.1 MB | 540 B | 2.46 ms as a whole process |  |
| Node `--jitless` | Purpose | 247.62 ms | 2.89 ms | 243.37 ms | 249.16 ms | 48.6 MB | 514 B | 19.76 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 90.73 ms | 25.09 ms | 68.99 ms | 89.07 ms | 52.7 MB | 514 B | 19.33 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 72.73 ms | 1.13 ms | 70.81 ms | 91.74 ms | 52.6 MB | 514 B | 19.91 ms as a whole process |  |
| Java `-Xint` | Purpose | 1983.13 ms | 159.52 ms | 1910.06 ms | 2028.43 ms | 50.8 MB | 588 B | 18.30 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 40.09 ms | 719.15 µs | 38.84 ms | 80.93 ms | 153.8 MB | 588 B | 20.61 ms as a whole process |  |
| Wax | Normal | 28.59 ms | 576.55 µs | 28.10 ms | 30.32 ms | 4.2 MB | 507 B | 153.25 µs cold, 417 ns warm; 2.74 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 32.80 ms | 597.93 µs | 31.64 ms | 33.22 ms | 5.8 MB | 478 B | 4.95 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 32.94 ms | 858.57 µs | 31.52 ms | 32.30 ms | 2.8 MB | 478 B | 2.45 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 13.40 ms | 673.80 µs | 12.63 ms | 13.07 ms | 3.1 MB | 478 B | 2.38 ms as a whole process |  |
| Node `--jitless` | Normal | 55.91 ms | 384.48 µs | 55.32 ms | 56.71 ms | 56.3 MB | 477 B | 19.10 ms as a whole process |  |
| Node (JIT), from cold | Normal | 36.57 ms | 316.14 µs | 36.17 ms | 37.14 ms | 62.4 MB | 477 B | 19.16 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 36.44 ms | 238.17 µs | 36.12 ms | 37.08 ms | 88.2 MB | 477 B | 19.46 ms as a whole process |  |
| Java `-Xint` | Normal | 818.60 ms | 4.41 ms | 812.57 ms | 881.04 ms | 51.1 MB | 527 B | 16.95 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 16.06 ms | 219.31 µs | 15.82 ms | 37.01 ms | 156.2 MB | 527 B | 19.44 ms as a whole process |  |
| Wax | Ceil.source | 28.54 ms | 111.45 µs | 28.30 ms | 29.69 ms | 4.2 MB | 507 B | 143.79 µs cold, 416 ns warm; 2.82 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 26.97 ms | 466.82 µs | 26.00 ms | 27.94 ms | 4.2 MB | 507 B | 147.08 µs cold, 417 ns warm; 2.75 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 24.33 ms | 330.72 µs | 23.91 ms | 24.16 ms | 3.9 MB | 507 B | 123.83 µs cold, 167 ns warm; 2.67 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 24.48 ms | 296.42 µs | 24.13 ms | 24.24 ms | 4.0 MB | 507 B | 114.08 µs cold, 250 ns warm; 2.64 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 31.64 ms | 342.08 µs | 31.24 ms | 31.59 ms | 5.8 MB | 478 B | 4.98 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 32.77 ms | 482.11 µs | 32.38 ms | 30.76 ms | 2.8 MB | 478 B | 2.49 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 13.26 ms | 717.74 µs | 12.36 ms | 13.10 ms | 3.1 MB | 478 B | 2.21 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 54.89 ms | 320.75 µs | 54.23 ms | 55.30 ms | 56.4 MB | 477 B | 19.81 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 36.46 ms | 247.34 µs | 36.15 ms | 37.33 ms | 62.5 MB | 477 B | 19.71 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 37.05 ms | 332.07 µs | 36.68 ms | 37.27 ms | 88.6 MB | 477 B | 20.18 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 806.90 ms | 2.83 ms | 801.83 ms | 873.69 ms | 48.7 MB | 527 B | 17.20 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 16.01 ms | 244.69 µs | 15.72 ms | 37.89 ms | 156.0 MB | 527 B | 19.72 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 329.26 µs | 6.04 µs | 324.79 µs | 360.04 µs | 3.2 MB | 211 B | 103.46 µs cold, 417 ns warm; 2.90 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 145.10 ms | 805.03 µs | 143.86 ms | 164.84 ms | 9.5 MB | 195 B | 5.11 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 32.38 ms | 224.65 µs | 32.18 ms | 31.31 ms | 3.3 MB | 195 B | 2.37 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 20.82 ms | 99.33 µs | 20.63 ms | 20.85 ms | 3.5 MB | 195 B | 2.55 ms as a whole process |  |
| Node `--jitless` | Purpose | 379.23 µs | 143.23 µs | 247.50 µs | 1.02 ms | 52.3 MB | 223 B | 19.02 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 217.29 µs | 150.01 µs | 91.21 µs | 887.92 µs | 57.6 MB | 223 B | 18.28 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 142.95 µs | 122.52 µs | 62.96 µs | 887.04 µs | 57.8 MB | 223 B | 18.97 ms as a whole process |  |
| Java `-Xint` | Purpose | 110.68 ms | 1.82 ms | 108.44 ms | 139.01 ms | 395.9 MB | 234 B | 18.64 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 34.88 ms | 1.31 ms | 33.93 ms | 61.04 ms | 1 GB | 234 B | 19.13 ms as a whole process |  |
| Wax | Normal | 371.08 µs | 11.45 µs | 360.75 µs | 398.96 µs | 3.4 MB | 180 B | 103.12 µs cold, 458 ns warm; 2.82 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 161.38 ms | 603.56 µs | 160.67 ms | 183.13 ms | 11.1 MB | 138 B | 4.77 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 42.45 ms | 407.41 µs | 41.88 ms | 41.58 ms | 4.6 MB | 138 B | 2.31 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.95 ms | 405.66 µs | 19.52 ms | 20.31 ms | 5.0 MB | 138 B | 2.38 ms as a whole process |  |
| Node `--jitless` | Normal | 548.88 µs | 381.59 µs | 281.33 µs | 1.22 ms | 61.5 MB | 155 B | 19.74 ms as a whole process |  |
| Node (JIT), from cold | Normal | 502.07 µs | 487.18 µs | 131.58 µs | 1.08 ms | 65.3 MB | 155 B | 19.76 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 287.40 µs | 338.51 µs | 127.62 µs | 1.09 ms | 69.3 MB | 155 B | 19.01 ms as a whole process |  |
| Java `-Xint` | Normal | 124.83 ms | 2.41 ms | 122.20 ms | 161.89 ms | 396.2 MB | 169 B | 19.09 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 42.11 ms | 1.19 ms | 40.79 ms | 71.26 ms | 1 GB | 169 B | 20.81 ms as a whole process |  |
| Wax | Ceil.source | 405.45 µs | 3.78 µs | 401.33 µs | 450.54 µs | 3.4 MB | 180 B | 112.50 µs cold, 459 ns warm; 3.04 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 434.72 µs | 14.42 µs | 410.54 µs | 449.54 µs | 3.3 MB | 180 B | 107.88 µs cold, 500 ns warm; 3.03 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 357.84 µs | 9.70 µs | 349.71 µs | 394.62 µs | 3.0 MB | 180 B | 92.50 µs cold, 417 ns warm; 2.83 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 338.28 µs | 1.63 µs | 335.46 µs | 365.12 µs | 3.0 MB | 180 B | 81.42 µs cold, 334 ns warm; 2.88 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 161.64 ms | 824.49 µs | 160.25 ms | 185.30 ms | 11.2 MB | 138 B | 4.96 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 41.84 ms | 637.55 µs | 41.13 ms | 41.35 ms | 4.7 MB | 138 B | 2.35 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.65 ms | 316.25 µs | 19.28 ms | 19.90 ms | 5.0 MB | 138 B | 2.46 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 531.05 µs | 345.28 µs | 297.04 µs | 1.15 ms | 61.3 MB | 155 B | 20.83 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 505.37 µs | 478.86 µs | 138.54 µs | 1.04 ms | 65.2 MB | 155 B | 19.49 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 287.09 µs | 324.39 µs | 129.33 µs | 1.05 ms | 69.4 MB | 155 B | 19.87 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 14.83 ms | 232.97 µs | 14.64 ms | 13.80 ms | 39.6 MB | 322 B | 30.88 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 169.14 µs | 104.11 µs | 123.25 µs | 2.30 ms | 50.8 MB | 322 B | 22.06 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 86.36 ms | 3.03 ms | 83.96 ms | 98.41 ms | 3.1 MB | 505 B | 162.67 µs cold, 459 ns warm; 2.56 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 104.85 ms | 1.43 ms | 102.41 ms | 100.47 ms | 4.6 MB | 411 B | 5.27 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 131.55 ms | 2.30 ms | 125.98 ms | 132.04 ms | 2.3 MB | 411 B | 2.72 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 104.06 ms | 3.37 ms | 98.44 ms | 107.13 ms | 2.7 MB | 411 B | 2.50 ms as a whole process |  |
| Node `--jitless` | Purpose | 82.75 ms | 1.56 ms | 80.77 ms | 82.75 ms | 59.5 MB | 444 B | 20.09 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 11.51 ms | 290.54 µs | 11.32 ms | 13.43 ms | 65.8 MB | 444 B | 21.01 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 12.07 ms | 845.21 µs | 11.56 ms | 13.75 ms | 114.8 MB | 444 B | 20.88 ms as a whole process |  |
| Java `-Xint` | Purpose | 168.26 ms | 19.20 ms | 150.42 ms | 185.80 ms | 67.0 MB | 595 B | 18.17 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 11.88 ms | 1.13 ms | 11.23 ms | 19.53 ms | 233.1 MB | 595 B | 20.28 ms as a whole process |  |
| Wax | Normal | 114.30 ms | 2.26 ms | 110.26 ms | 121.19 ms | 7.8 MB | 942 B | 178.00 µs cold, 291 ns warm; 2.69 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled |
| Luau (interpreter) | Normal | 148.84 ms | 1.70 ms | 146.70 ms | 148.58 ms | 41.8 MB | 799 B | 5.41 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 147.71 ms | 8.84 ms | 138.95 ms | 137.80 ms | 41.3 MB | 799 B | 3.29 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 102.12 ms | 14.03 ms | 92.80 ms | 129.00 ms | 42.8 MB | 799 B | 2.63 ms as a whole process |  |
| Node `--jitless` | Normal | 135.43 ms | 2.20 ms | 133.38 ms | 142.35 ms | 213.3 MB | 878 B | 20.84 ms as a whole process |  |
| Node (JIT), from cold | Normal | 16.41 ms | 891.79 µs | 15.56 ms | 18.13 ms | 129.7 MB | 878 B | 22.36 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 17.39 ms | 139.20 µs | 17.13 ms | 18.83 ms | 223.7 MB | 878 B | 25.61 ms as a whole process |  |
| Java `-Xint` | Normal | 162.35 ms | 1.55 ms | 160.71 ms | 213.89 ms | 83.8 MB | 1.0 KB | 17.11 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 10.80 ms | 275.06 µs | 10.57 ms | 20.34 ms | 515.1 MB | 1.0 KB | 20.43 ms as a whole process |  |
| Wax | Ceil.source | 107.77 ms | 1.89 ms | 105.60 ms | 117.67 ms | 7.8 MB | 942 B | 169.50 µs cold, 416 ns warm; 2.67 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 103.33 ms | 597.16 µs | 102.56 ms | 104.92 ms | 7.8 MB | 942 B | 156.96 µs cold, 333 ns warm; 2.80 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.program | 96.85 ms | 470.55 µs | 96.15 ms | 98.95 ms | 7.5 MB | 942 B | 147.46 µs cold, 250 ns warm; 2.79 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 100.41 ms | 849.42 µs | 98.87 ms | 100.24 ms | 7.5 MB | 942 B | 149.12 µs cold, 167 ns warm; 2.74 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 184.34 ms | 51.82 ms | 147.56 ms | 140.27 ms | 41.2 MB | 799 B | 5.47 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 183.40 ms | 54.98 ms | 141.96 ms | 140.67 ms | 42.5 MB | 799 B | 2.55 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 95.73 ms | 1.33 ms | 93.63 ms | 91.02 ms | 39.6 MB | 799 B | 2.58 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 127.29 ms | 3.07 ms | 124.07 ms | 130.82 ms | 213.2 MB | 878 B | 20.23 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 15.78 ms | 1.00 ms | 14.82 ms | 17.76 ms | 129.5 MB | 878 B | 20.57 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 17.32 ms | 328.99 µs | 16.48 ms | 18.53 ms | 224.1 MB | 878 B | 22.06 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 162.41 ms | 1.44 ms | 160.76 ms | 204.50 ms | 83.9 MB | 1.0 KB | 18.15 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 10.83 ms | 294.95 µs | 10.59 ms | 21.89 ms | 515.3 MB | 1.0 KB | 20.77 ms as a whole process | the Normal program stands in |

## The pandemic simulator (D184), Normal, with no goal

Tests: records, `match`, lists of lists, a door, random numbers and small float maths, together, as a game's scripts mix them. A town of 10,000 people, made from a seed, lives through 200 days of each of three germs. Each day people move on a 100 by 100 grid, the infected may pass the germ to people in their own and the eight cells around, at odds from its catchiness and the other person's immune system; the sick recover or get worse by their health, and may die by its deadliness, their health and their age; and immunity fades. The random numbers are the script's own, the same generator in both languages (Park and Miller's), so every engine plays the same epidemics. The answer is each day's count of healthy, infected, recovered and dead, all 600 days checked. D184 sets no goal: Luau's interpreter is the yardstick, and the rows are shown for reference. The Luau program runs on LuaJIT as it is; there's no JavaScript or Java version.

The germs, handed over by the host, through a door for Wax and by the driver for Luau:

| Germ | Catchiness | Days before symptoms | Deadliness | Days immunity lasts |
|---|---|---|---|---|
| flu | 0.3 | 2 | 0.002 | 365 |
| plague | 0.6 | 1 | 0.3 | 400 |
| cold | 0.25 | 1 | 0.0 | 30 |

How each epidemic plays out, from the checked answer:

| Germ | Most infected at once | Infected on days 50, 100, 150, 200 | Healthy, recovered and dead on day 200 |
|---|---|---|---|
| flu | 1,848 on day 26 | 523, 0, 0, 0 | 784, 9,189, 27 |
| plague | 1,553 on day 20 | 109, 1, 0, 0 | 560, 5,902, 3,538 |
| cold | 1,182 on day 75 | 653, 697, 796, 696 | 4,188, 5,116, 0 |

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Normal | 1211.06 ms | 68.13 ms | 1161.04 ms | 1168.60 ms | 7.1 MB | 5.7 KB | 494.25 µs cold, 583 ns warm; 3.01 ms as a whole process | 2.3 MB counted by Wax; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1335.60 ms | 13.17 ms | 1322.37 ms | 1330.88 ms | 21.9 MB | 5.0 KB | 5.28 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1534.10 ms | 18.25 ms | 1513.59 ms | 1511.01 ms | 14.1 MB | 5.0 KB | 2.53 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 600.65 ms | 10.04 ms | 588.51 ms | 619.65 ms | 19.2 MB | 5.0 KB | 2.75 ms as a whole process |  |

Wax takes 91% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 76.95 µs (±12.92 µs, least 67.50 µs) | 18.44 µs (±2.83 µs, least 15.79 µs) | 14.09 µs (±11.61 µs, least 8.29 µs) | 19 ns (±0 ns, least 18 ns) | 45 ns (±0 ns, least 45 ns) | 512 B | 4.5 MB | counted by Wax |
| Luau (interpreter) | Purpose | 11.93 µs (±2.26 µs, least 10.12 µs) | 18.37 µs (±687 ns, least 17.50 µs) | ? | 45 ns (±2 ns, least 42 ns) | 22 ns (±1 ns, least 21 ns) | 3.0 KB | 4.6 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 3.70 µs (±483 ns, least 3.00 µs) | 6.50 µs (±1.08 µs, least 5.00 µs) | 1.80 µs (±632 ns, least 1.00 µs) | 23 ns (±1 ns, least 22 ns) | 15 ns (±1 ns, least 14 ns) | 1.2 KB | 1.7 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 4.10 µs (±316 ns, least 4.00 µs) | 6.10 µs (±994 ns, least 5.00 µs) | 1.10 µs (±568 ns, least 0 ns) | 14 ns (±0 ns, least 13 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| Node `--jitless` | Purpose | 34.65 µs (±7.25 µs, least 20.46 µs) | 64.68 µs (±75.39 µs, least 37.71 µs) | ? | 62 ns (±1 ns, least 60 ns) | 32 ns (±0 ns, least 31 ns) | 0 B | 45.6 MB | the engine's own heap |
| Node (JIT) | Purpose | 30.14 µs (±6.64 µs, least 20.33 µs) | 39.85 µs (±1.82 µs, least 37.42 µs) | ? | 9 ns (±0 ns, least 9 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 52.9 MB | the engine's own heap |
| Wax | Normal | 5.26 µs (±112 ns, least 5.04 µs) | 187 ns (±10 ns, least 173 ns) | 599 ns (±15 ns, least 576 ns) | 20 ns (±1 ns, least 20 ns) | 44 ns (±1 ns, least 43 ns) | 512 B | 10.1 MB | counted by Wax |
| Luau (interpreter) | Normal | 5.39 µs (±453 ns, least 5.03 µs) | 205 ns (±7 ns, least 189 ns) | ? | 37 ns (±1 ns, least 36 ns) | 19 ns (±1 ns, least 18 ns) | 2.0 KB | 6.0 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.93 µs (±54 ns, least 1.85 µs) | 195 ns (±7 ns, least 183 ns) | 302 ns (±17 ns, least 282 ns) | 30 ns (±1 ns, least 28 ns) | 16 ns (±1 ns, least 14 ns) | 1.0 KB | 5.0 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.93 µs (±48 ns, least 1.85 µs) | 387 ns (±39 ns, least 353 ns) | 492 ns (±93 ns, least 255 ns) | 105 ns (±4 ns, least 99 ns) | 115 ns (±13 ns, least 107 ns) | 1.0 KB | 5.8 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.18 µs (±31 ns, least 1.12 µs) | 692 ns (±23 ns, least 666 ns) | ? | 53 ns (±2 ns, least 50 ns) | 25 ns (±1 ns, least 24 ns) | 643 B | 48.7 MB | the engine's own heap |
| Node (JIT) | Normal | 1.18 µs (±44 ns, least 1.09 µs) | 673 ns (±22 ns, least 635 ns) | ? | 22 ns (±0 ns, least 22 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 55.8 MB | the engine's own heap |
| Wax | Ceil.source | 5.29 µs (±113 ns, least 5.16 µs) | 200 ns (±20 ns, least 177 ns) | 602 ns (±14 ns, least 582 ns) | 21 ns (±1 ns, least 20 ns) | 44 ns (±2 ns, least 43 ns) | 512 B | 10.1 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 5.26 µs (±97 ns, least 5.02 µs) | 192 ns (±15 ns, least 178 ns) | 621 ns (±12 ns, least 610 ns) | 20 ns (±1 ns, least 20 ns) | 45 ns (±1 ns, least 43 ns) | 512 B | 10.1 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 4.47 µs (±28 ns, least 4.43 µs) | 185 ns (±15 ns, least 169 ns) | 523 ns (±13 ns, least 503 ns) | 19 ns (±1 ns, least 18 ns) | 41 ns (±1 ns, least 40 ns) | 512 B | 9.8 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 4.50 µs (±99 ns, least 4.29 µs) | 193 ns (±14 ns, least 173 ns) | 522 ns (±14 ns, least 502 ns) | 19 ns (±0 ns, least 18 ns) | 42 ns (±0 ns, least 41 ns) | 512 B | 9.7 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 5.41 µs (±231 ns, least 4.98 µs) | 202 ns (±13 ns, least 186 ns) | ? | 36 ns (±1 ns, least 34 ns) | 19 ns (±1 ns, least 18 ns) | 2.0 KB | 6.0 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.91 µs (±45 ns, least 1.84 µs) | 191 ns (±9 ns, least 178 ns) | 303 ns (±10 ns, least 287 ns) | 29 ns (±1 ns, least 28 ns) | 16 ns (±1 ns, least 14 ns) | 1.0 KB | 5.0 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.90 µs (±34 ns, least 1.86 µs) | 395 ns (±52 ns, least 347 ns) | 511 ns (±92 ns, least 250 ns) | 103 ns (±4 ns, least 96 ns) | 112 ns (±12 ns, least 104 ns) | 1.0 KB | 5.8 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.16 µs (±20 ns, least 1.11 µs) | 712 ns (±22 ns, least 678 ns) | ? | 53 ns (±1 ns, least 52 ns) | 25 ns (±1 ns, least 24 ns) | 643 B | 48.6 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.14 µs (±34 ns, least 1.09 µs) | 691 ns (±38 ns, least 631 ns) | ? | 23 ns (±1 ns, least 22 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 55.9 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 32.46 ms | 34.85 ms (+7.4%) |
| n-body, 100,000 steps | 53.86 ms | 49.59 ms (-7.9%) |
| spectral-norm, size 200 | 19.18 ms | 18.91 ms (-1.4%) |
| fannkuch-redux, 9 | 105.39 ms | 102.07 ms (-3.1%) |
| word count, 500,000 words | 27.37 ms | 27.69 ms (+1.2%) |
| text building, 20,000 joins | 350.45 µs | 366.29 µs (+4.5%) |
| binary-trees, depth 14 | 108.30 ms | 108.26 ms (-0.0%) |

## The big number types, one operation at a time (Purpose)

The fixed set of the big-number speed job: each type's operations on numbers of each size, over and over, with the same programs in Wax (`bench/programs/bignum.TYPE.wax`), in Python (`bignum.TYPE.py`, with `int`, or `decimal` set to decimal128's rules for `Decimal` and with room for every digit for `HugeDecimal`) and, for `Int`, in `gmpy2` for reference. Sizes are in digits; a `Decimal` holds 34 at most. Python is the bar; `gmpy2` has no target.

| Type | Operation | Digits | Wax mean | Wax least | Python mean | Python least | `gmpy2` mean | Wax's share of Python's time |
|---|---|---|---|---|---|---|---|---|
| `Int` | adding | 18 | 11.91 ms | 10.80 ms | 50.85 ms | 50.03 ms | 64.89 ms | 23% |
| `Int` | adding | 300 | 78.25 ms | 77.34 ms | 57.00 ms | 56.58 ms | 38.23 ms | 137% |
| `Int` | adding | 3000 | 77.75 ms | 77.25 ms | 92.13 ms | 91.84 ms | 21.55 ms | 84% |
| `Int` | multiplying | 18 | 75.02 ms | 71.14 ms | 97.77 ms | 92.14 ms | 84.66 ms | 77% |
| `Int` | multiplying | 300 | 88.77 ms | 87.92 ms | 94.13 ms | 92.79 ms | 13.94 ms | 94% |
| `Int` | multiplying | 3000 | 53.88 ms | 53.55 ms | 56.32 ms | 56.07 ms | 5.80 ms | 96% |
| `Int` | dividing | 18 | 130.97 ms | 130.36 ms | 165.94 ms | 165.53 ms | 110.44 ms | 79% |
| `Int` | dividing | 300 | 159.50 ms | 158.56 ms | 197.18 ms | 196.93 ms | 32.13 ms | 81% |
| `Int` | dividing | 3000 | 128.36 ms | 128.20 ms | 130.90 ms | 130.63 ms | 11.98 ms | 98% |
| `Int` | powers | 18 | 21.38 ms | 20.97 ms | 168.44 ms | 162.11 ms | 189.22 ms | 13% |
| `Int` | powers | 300 | 41.70 ms | 40.68 ms | 42.01 ms | 41.56 ms | 14.29 ms | 99% |
| `Int` | powers | 3000 | 21.54 ms | 21.35 ms | 17.36 ms | 17.15 ms | 2.34 ms | 124% |
| `Int` | showing as text | 18 | 144.45 ms | 142.98 ms | 175.13 ms | 165.67 ms | 224.59 ms | 82% |
| `Int` | showing as text | 300 | 121.76 ms | 121.32 ms | 115.52 ms | 115.11 ms | 69.73 ms | 105% |
| `Int` | showing as text | 3000 | 79.82 ms | 79.33 ms | 124.32 ms | 123.93 ms | 15.48 ms | 64% |
| `Decimal` | adding | 6 | 62.45 ms | 62.23 ms | 63.99 ms | 62.66 ms | – | 98% |
| `Decimal` | adding | 34 | 66.34 ms | 66.03 ms | 72.84 ms | 71.53 ms | – | 91% |
| `Decimal` | multiplying | 6 | 31.92 ms | 31.67 ms | 38.17 ms | 37.45 ms | – | 84% |
| `Decimal` | multiplying | 34 | 55.25 ms | 54.96 ms | 53.58 ms | 52.66 ms | – | 103% |
| `Decimal` | dividing | 6 | 76.62 ms | 75.67 ms | 58.67 ms | 56.43 ms | – | 131% |
| `Decimal` | dividing | 34 | 93.89 ms | 93.25 ms | 120.01 ms | 116.58 ms | – | 78% |
| `Decimal` | powers | 6 | 86.06 ms | 85.04 ms | 114.97 ms | 113.41 ms | – | 75% |
| `Decimal` | powers | 34 | 201.24 ms | 200.68 ms | 190.93 ms | 182.96 ms | – | 105% |
| `Decimal` | showing as text | 6 | 40.33 ms | 39.89 ms | 46.11 ms | 44.48 ms | – | 87% |
| `Decimal` | showing as text | 34 | 69.18 ms | 68.65 ms | 72.83 ms | 72.49 ms | – | 95% |
| `HugeDecimal` | every operation | | not run: how a `HugeDecimal` is written as a type isn't decided | | | | | |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `Int`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `Int` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `Int`: 3000 factorial, 9,131 digits | 1.39 ms | 6.39 µs | 1.38 ms | 3.6 MB | 1.65 ms | 1.63 ms | 326.20 µs |
| `Int`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.49 ms | 18.32 µs | 1.46 ms | 3.5 MB | 1.59 ms | 1.56 ms | 1.14 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 118.96 ms | 393.08 µs | 118.52 ms | 3.0 MB | 177.97 ms | 176.33 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 69.56 ms | 397.16 µs | 68.93 ms | 3.0 MB | 90.17 ms | 89.15 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | not run: how a `HugeDecimal` is written as a type isn't decided | | | | | | |
| `HugeDecimal`: the money sums, kept exactly | not run: how a `HugeDecimal` is written as a type isn't decided | | | | | | |
| the money sums in `Float`s, as a yardstick | 11.52 ms | 374.00 µs | 10.85 ms | 2.9 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two integers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 11 ns | |
| Wax | Rust | 7 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
