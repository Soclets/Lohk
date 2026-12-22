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
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 3.51 3.51 3.12 }` before, `{ 3.08 3.25 3.13 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 30.69 ms | 73.69 ms | **met**: Wax takes 42% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 51.51 ms | 72.14 ms | **met**: Wax takes 71% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 19.83 ms | 29.61 ms | **met**: Wax takes 67% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 105.70 ms | 221.48 ms | **met**: Wax takes 48% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 25.39 ms | 30.48 ms | **met**: Wax takes 83% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 330.58 µs | 164.49 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 106.73 ms | 169.88 ms | **met**: Wax takes 63% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.09 ms | 3.63 ms | **met**: Wax takes 57% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 19 ns | 34 ns | **met**: Wax takes 56% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 175 ns | 190 ns | **met**: Wax takes 93% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.86 µs | 5.00 µs | **met**: Wax takes 97% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 30.69 ms | 34.39 ms | **met**: Wax takes 89% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 51.51 ms | 76.06 ms | **met**: Wax takes 68% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 19.83 ms | 48.12 ms | **met**: Wax takes 41% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 105.70 ms | 153.26 ms | **met**: Wax takes 69% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 25.39 ms | 31.39 ms | **met**: Wax takes 81% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 330.58 µs | 42.51 ms | **met**: Wax takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 106.73 ms | 132.74 ms | **met**: Wax takes 80% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.09 ms | 2.97 ms | **met**: Wax takes 70% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 19 ns | 28 ns | **met**: Wax takes 68% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 175 ns | 182 ns | **met**: Wax takes 96% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.86 µs | 1.82 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 557 ns | 289 ns | **met**: Wax takes 193% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 147 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 39.87 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 10 ns | a Rust door: 7 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.4× a Rust door's time |
| D155. Faster than Python's built-ins | `Int`: 3000 factorial, 9,131 digits | 1.35 ms | 1.60 ms | **met**: Wax takes 84% of its time |
| D155. Faster than Python's built-ins | `Int`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.42 ms | 1.54 ms | **met**: Wax takes 92% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 99.62 ms | 165.27 ms | **met**: Wax takes 60% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 67.02 ms | 83.81 ms | **met**: Wax takes 80% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | ? | ? | not measured |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | ? | ? | not measured |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 30.69 ms | 95.13 ms | **met**: Wax takes 32% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 51.51 ms | 192.92 ms | **met**: Wax takes 27% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 25.39 ms | 51.53 ms | **met**: Wax takes 49% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 330.58 µs | 508.48 µs | **met**: Wax takes 65% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 19 ns | host call 42 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |
| 4. A 10,000-line script loads in under 100 ms | a generated script of 9996 lines | 5.83 ms best of 10 | 100 ms | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 30.69 ms | 91.26 ms | 73.69 ms | 34% |
| n-body, 100,000 steps | 51.51 ms | 65.40 ms | 72.14 ms | 79% |
| spectral-norm, size 200 | 19.83 ms | 27.46 ms | 29.61 ms | 72% |
| fannkuch-redux, 9 | 105.70 ms | 129.31 ms | 221.48 ms | 82% |
| word count, 500,000 words | 25.39 ms | 824.80 ms | 30.48 ms | 3.1% |
| text building, 20,000 joins | 330.58 µs | 116.66 ms | 164.49 ms | 0.3% |
| binary-trees, depth 14 | 106.73 ms | 163.13 ms | 169.88 ms | 65% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 92.19 ms | 2.31 ms | 88.52 ms | 114.97 ms | 3.0 MB | 363 B | 873.29 µs cold, 792 ns warm; 2.84 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 237.42 ms | 28.59 ms | 202.62 ms | 220.10 ms | 4.6 MB | 339 B | 5.03 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 99.18 ms | 3.08 ms | 93.31 ms | 97.97 ms | 1.7 MB | 339 B | 2.73 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 47.99 ms | 1.10 ms | 46.62 ms | 51.12 ms | 2.0 MB | 339 B | 2.64 ms as a whole process |  |
| Node `--jitless` | Purpose | 343.67 ms | 38.19 ms | 324.21 ms | 328.34 ms | 43.2 MB | 362 B | 18.91 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 127.13 ms | 3.13 ms | 124.68 ms | 130.66 ms | 49.5 MB | 362 B | 19.34 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 127.25 ms | 321.30 µs | 126.95 ms | 127.58 ms | 49.1 MB | 362 B | 19.36 ms as a whole process |  |
| Java `-Xint` | Purpose | 210.78 ms | 3.11 ms | 206.65 ms | 211.94 ms | 35.6 MB | 373 B | 17.45 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 45.51 ms | 173.91 µs | 45.15 ms | 45.84 ms | 39.0 MB | 373 B | 17.98 ms as a whole process |  |
| Wax | Normal | 30.69 ms | 340.22 µs | 30.03 ms | 30.80 ms | 2.9 MB | 153 B | 100.38 µs cold, 416 ns warm; 2.65 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 73.69 ms | 467.78 µs | 73.14 ms | 73.16 ms | 4.6 MB | 143 B | 5.05 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 34.39 ms | 303.85 µs | 34.06 ms | 34.31 ms | 1.7 MB | 143 B | 2.30 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 8.17 ms | 139.32 µs | 7.91 ms | 7.68 ms | 1.9 MB | 143 B | 2.36 ms as a whole process |  |
| Node `--jitless` | Normal | 95.13 ms | 566.66 µs | 94.44 ms | 102.26 ms | 43.1 MB | 137 B | 19.29 ms as a whole process |  |
| Node (JIT), from cold | Normal | 10.47 ms | 689.81 µs | 9.63 ms | 11.16 ms | 48.5 MB | 137 B | 19.84 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 10.58 ms | 501.11 µs | 10.10 ms | 10.78 ms | 48.5 MB | 137 B | 19.19 ms as a whole process |  |
| Java `-Xint` | Normal | 91.26 ms | 167.55 µs | 91.06 ms | 90.27 ms | 35.5 MB | 153 B | 17.40 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.06 ms | 248.28 µs | 2.92 ms | 3.30 ms | 39.0 MB | 153 B | 18.08 ms as a whole process |  |
| Wax | Ceil.source | 31.87 ms | 914.67 µs | 30.50 ms | 31.53 ms | 2.9 MB | 153 B | 101.50 µs cold, 375 ns warm; 2.65 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 35.88 ms | 223.59 µs | 35.50 ms | 56.17 ms | 2.9 MB | 153 B | 1.47 ms cold, 792 ns warm; 2.59 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 29.63 ms | 865.90 µs | 28.16 ms | 49.50 ms | 2.4 MB | 153 B | 799.92 µs cold, 791 ns warm; 2.65 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 31.39 ms | 571.65 µs | 30.69 ms | 43.28 ms | 2.4 MB | 153 B | 770.54 µs cold, 583 ns warm; 2.80 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 74.21 ms | 1.63 ms | 72.26 ms | 73.45 ms | 4.6 MB | 143 B | 4.85 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 34.37 ms | 413.76 µs | 33.93 ms | 34.92 ms | 1.7 MB | 143 B | 2.19 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.17 ms | 152.11 µs | 7.03 ms | 7.66 ms | 2.0 MB | 143 B | 2.34 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 95.68 ms | 470.04 µs | 95.02 ms | 94.95 ms | 43.3 MB | 137 B | 19.28 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 9.78 ms | 443.93 µs | 9.40 ms | 10.26 ms | 48.6 MB | 137 B | 19.77 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 10.24 ms | 320.37 µs | 9.83 ms | 10.45 ms | 48.6 MB | 137 B | 20.11 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 90.14 ms | 317.39 µs | 89.81 ms | 91.58 ms | 35.5 MB | 153 B | 17.27 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.20 ms | 80.00 µs | 3.08 ms | 3.27 ms | 38.9 MB | 153 B | 17.78 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 51.35 ms | 1.05 ms | 50.15 ms | 48.95 ms | 2.9 MB | 527 B | 157.46 µs cold, 292 ns warm; 2.66 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 96.14 ms | 2.28 ms | 92.11 ms | 96.40 ms | 4.6 MB | 433 B | 5.09 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 82.81 ms | 514.52 µs | 82.24 ms | 82.10 ms | 1.7 MB | 433 B | 2.47 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 7.28 ms | 35.72 µs | 7.22 ms | 7.32 ms | 1.8 MB | 433 B | 2.54 ms as a whole process |  |
| Node `--jitless` | Purpose | 263.83 ms | 2.86 ms | 259.81 ms | 263.67 ms | 46.2 MB | 460 B | 20.57 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 19.85 ms | 567.34 µs | 19.20 ms | 20.94 ms | 50.5 MB | 460 B | 19.50 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 19.39 ms | 121.57 µs | 19.22 ms | 19.40 ms | 50.4 MB | 460 B | 19.18 ms as a whole process |  |
| Java `-Xint` | Purpose | 101.02 ms | 3.90 ms | 96.73 ms | 105.72 ms | 35.5 MB | 522 B | 17.27 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 6.30 ms | 55.49 µs | 6.23 ms | 17.41 ms | 39.0 MB | 522 B | 18.12 ms as a whole process |  |
| Wax | Normal | 51.51 ms | 311.67 µs | 51.22 ms | 54.73 ms | 3.5 MB | 3.4 KB | 330.33 µs cold, 458 ns warm; 2.81 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 72.14 ms | 1.84 ms | 70.36 ms | 76.68 ms | 4.6 MB | 3.0 KB | 4.97 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 76.06 ms | 1.15 ms | 73.43 ms | 73.52 ms | 1.7 MB | 3.0 KB | 2.45 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.55 ms | 157.95 µs | 5.34 ms | 5.45 ms | 2.0 MB | 3.0 KB | 2.43 ms as a whole process |  |
| Node `--jitless` | Normal | 192.92 ms | 6.77 ms | 185.97 ms | 193.94 ms | 47.9 MB | 3.1 KB | 20.11 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.94 ms | 27.77 µs | 3.89 ms | 6.13 ms | 51.9 MB | 3.1 KB | 18.75 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 4.06 ms | 78.57 µs | 3.97 ms | 5.67 ms | 52.0 MB | 3.1 KB | 19.54 ms as a whole process |  |
| Java `-Xint` | Normal | 65.40 ms | 2.47 ms | 62.53 ms | 74.79 ms | 35.5 MB | 3.4 KB | 17.31 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.54 ms | 56.83 µs | 3.48 ms | 6.98 ms | 40.6 MB | 3.4 KB | 18.13 ms as a whole process |  |
| Wax | Ceil.source | 47.55 ms | 577.53 µs | 47.11 ms | 46.70 ms | 3.4 MB | 3.4 KB | 311.46 µs cold, 375 ns warm; 2.78 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 48.74 ms | 336.79 µs | 48.30 ms | 50.13 ms | 3.5 MB | 3.4 KB | 331.50 µs cold, 333 ns warm; 2.64 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 43.08 ms | 808.06 µs | 42.08 ms | 46.86 ms | 3.0 MB | 3.4 KB | 340.71 µs cold, 250 ns warm; 2.85 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 43.31 ms | 543.26 µs | 42.24 ms | 43.40 ms | 3.0 MB | 3.4 KB | 351.75 µs cold, 291 ns warm; 3.01 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 74.72 ms | 639.39 µs | 73.30 ms | 75.45 ms | 4.6 MB | 3.0 KB | 5.27 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 74.42 ms | 1.70 ms | 72.17 ms | 76.49 ms | 1.7 MB | 3.0 KB | 2.60 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.60 ms | 14.77 µs | 5.58 ms | 5.82 ms | 2.0 MB | 3.0 KB | 2.40 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 196.52 ms | 3.21 ms | 192.47 ms | 201.51 ms | 48.0 MB | 3.1 KB | 20.30 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 4.15 ms | 19.88 µs | 4.13 ms | 6.02 ms | 52.0 MB | 3.1 KB | 19.97 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.93 ms | 38.32 µs | 3.88 ms | 5.82 ms | 51.9 MB | 3.1 KB | 20.79 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 66.97 ms | 1.35 ms | 65.48 ms | 69.68 ms | 35.5 MB | 3.4 KB | 18.89 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.60 ms | 126.00 µs | 3.51 ms | 9.93 ms | 40.6 MB | 3.4 KB | 18.36 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 14.31 ms | 376.06 µs | 13.95 ms | 13.98 ms | 3.0 MB | 381 B | 130.75 µs cold, 334 ns warm; 2.76 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 48.13 ms | 1.00 ms | 46.48 ms | 47.58 ms | 4.6 MB | 366 B | 5.20 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 78.45 ms | 312.31 µs | 77.99 ms | 77.69 ms | 1.7 MB | 366 B | 2.56 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 23.70 ms | 135.52 µs | 23.49 ms | 23.49 ms | 1.9 MB | 366 B | 2.52 ms as a whole process |  |
| Node `--jitless` | Purpose | 398.28 ms | 10.93 ms | 382.24 ms | 392.65 ms | 48.5 MB | 398 B | 19.12 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 37.08 ms | 40.24 ms | 17.50 ms | 20.44 ms | 52.8 MB | 398 B | 19.07 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 15.65 ms | 272.00 µs | 15.44 ms | 19.50 ms | 55.2 MB | 398 B | 21.62 ms as a whole process |  |
| Java `-Xint` | Purpose | 82.68 ms | 1.72 ms | 79.98 ms | 84.13 ms | 35.5 MB | 426 B | 17.31 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.11 ms | 149.75 µs | 9.98 ms | 12.48 ms | 39.3 MB | 426 B | 18.19 ms as a whole process |  |
| Wax | Normal | 19.83 ms | 438.56 µs | 18.98 ms | 22.45 ms | 3.2 MB | 1.1 KB | 177.33 µs cold, 250 ns warm; 3.12 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 29.61 ms | 646.84 µs | 28.88 ms | 29.89 ms | 4.6 MB | 981 B | 5.72 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 48.12 ms | 1.22 ms | 46.23 ms | 51.20 ms | 1.8 MB | 981 B | 2.67 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.60 ms | 21.72 µs | 1.56 ms | 1.81 ms | 2.0 MB | 981 B | 2.43 ms as a whole process |  |
| Node `--jitless` | Normal | 73.83 ms | 9.99 ms | 67.04 ms | 67.31 ms | 48.2 MB | 1.0 KB | 21.48 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.72 ms | 262.06 µs | 1.55 ms | 3.84 ms | 52.8 MB | 1.0 KB | 21.21 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.66 ms | 29.42 µs | 1.60 ms | 3.63 ms | 52.8 MB | 1.0 KB | 21.14 ms as a whole process |  |
| Java `-Xint` | Normal | 27.46 ms | 614.51 µs | 26.78 ms | 28.15 ms | 36.2 MB | 1.1 KB | 17.97 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 1.25 ms | 446.98 µs | 679.17 µs | 5.70 ms | 41.7 MB | 1.1 KB | 20.41 ms as a whole process |  |
| Wax | Ceil.source | 18.86 ms | 1.15 ms | 17.90 ms | 18.53 ms | 3.2 MB | 1.1 KB | 175.71 µs cold, 333 ns warm; 2.75 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 21.11 ms | 1.56 ms | 18.72 ms | 18.85 ms | 3.2 MB | 1.1 KB | 174.83 µs cold, 208 ns warm; 3.17 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 21.47 ms | 282.46 µs | 21.13 ms | 22.10 ms | 2.8 MB | 1.1 KB | 146.46 µs cold, 209 ns warm; 2.98 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 23.55 ms | 4.94 ms | 21.11 ms | 21.03 ms | 2.8 MB | 1.1 KB | 154.21 µs cold, 250 ns warm; 2.99 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 33.97 ms | 4.36 ms | 29.99 ms | 30.83 ms | 4.6 MB | 981 B | 5.34 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 49.56 ms | 1.92 ms | 45.87 ms | 67.64 ms | 1.8 MB | 981 B | 2.53 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.57 ms | 41.57 µs | 1.54 ms | 1.81 ms | 2.0 MB | 981 B | 2.70 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 82.57 ms | 19.40 ms | 68.09 ms | 87.52 ms | 48.3 MB | 1.0 KB | 20.00 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.76 ms | 332.52 µs | 1.49 ms | 3.79 ms | 52.9 MB | 1.0 KB | 19.47 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.68 ms | 20.82 µs | 1.65 ms | 3.55 ms | 52.7 MB | 1.0 KB | 20.06 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 27.23 ms | 672.86 µs | 26.53 ms | 28.42 ms | 36.3 MB | 1.1 KB | 18.55 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 732.96 µs | 52.44 µs | 704.46 µs | 5.00 ms | 41.7 MB | 1.1 KB | 19.05 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Int` maths. Purpose isolates reversing a list of 16 integers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 84.60 ms | 2.80 ms | 81.37 ms | 82.30 ms | 2.9 MB | 580 B | 133.33 µs cold, 375 ns warm; 3.23 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 96.03 ms | 2.75 ms | 90.55 ms | 98.25 ms | 4.6 MB | 518 B | 5.17 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 59.74 ms | 1.52 ms | 58.24 ms | 60.67 ms | 1.7 MB | 518 B | 2.72 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.91 ms | 137.88 µs | 6.84 ms | 7.22 ms | 2.0 MB | 518 B | 2.60 ms as a whole process |  |
| Node `--jitless` | Purpose | 162.70 ms | 8.43 ms | 155.63 ms | 168.37 ms | 43.3 MB | 563 B | 21.00 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 4.09 ms | 254.87 µs | 3.89 ms | 5.04 ms | 49.3 MB | 563 B | 20.88 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 4.07 ms | 52.45 µs | 3.95 ms | 4.97 ms | 49.3 MB | 563 B | 20.00 ms as a whole process |  |
| Java `-Xint` | Purpose | 90.43 ms | 2.83 ms | 85.82 ms | 97.56 ms | 35.5 MB | 573 B | 18.61 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.86 ms | 155.58 µs | 3.46 ms | 6.45 ms | 39.0 MB | 573 B | 17.57 ms as a whole process |  |
| Wax | Normal | 105.70 ms | 2.58 ms | 100.66 ms | 100.48 ms | 3.1 MB | 1.8 KB | 182.42 µs cold, 458 ns warm; 2.76 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 221.48 ms | 8.65 ms | 208.88 ms | 214.20 ms | 4.6 MB | 1.7 KB | 5.41 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 153.26 ms | 4.13 ms | 147.63 ms | 161.20 ms | 1.7 MB | 1.7 KB | 2.54 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 52.83 ms | 1.02 ms | 51.77 ms | 49.29 ms | 2.1 MB | 1.7 KB | 2.36 ms as a whole process |  |
| Node `--jitless` | Normal | 167.74 ms | 4.73 ms | 157.33 ms | 165.35 ms | 45.3 MB | 1.7 KB | 21.14 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.36 ms | 125.31 µs | 14.15 ms | 16.27 ms | 52.0 MB | 1.7 KB | 18.62 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 16.70 ms | 1.07 ms | 15.24 ms | 16.14 ms | 52.0 MB | 1.7 KB | 20.93 ms as a whole process |  |
| Java `-Xint` | Normal | 129.31 ms | 3.57 ms | 125.98 ms | 135.63 ms | 48.3 MB | 1.7 KB | 18.59 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.77 ms | 155.91 µs | 12.40 ms | 17.98 ms | 72.0 MB | 1.7 KB | 18.52 ms as a whole process |  |
| Wax | Ceil.source | 104.41 ms | 2.06 ms | 100.65 ms | 101.35 ms | 3.1 MB | 1.8 KB | 205.42 µs cold, 334 ns warm; 2.82 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 101.71 ms | 2.31 ms | 99.88 ms | 102.34 ms | 3.2 MB | 1.8 KB | 186.58 µs cold, 417 ns warm; 2.89 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 108.53 ms | 620.63 µs | 108.00 ms | 108.59 ms | 2.8 MB | 1.8 KB | 151.25 µs cold, 208 ns warm; 2.78 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 107.38 ms | 3.52 ms | 102.89 ms | 107.15 ms | 2.8 MB | 1.8 KB | 166.38 µs cold, 250 ns warm; 2.91 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 224.68 ms | 12.90 ms | 218.82 ms | 225.89 ms | 4.6 MB | 1.7 KB | 5.18 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 149.21 ms | 331.89 µs | 148.49 ms | 146.76 ms | 1.7 MB | 1.7 KB | 2.31 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 48.55 ms | 183.56 µs | 48.30 ms | 47.97 ms | 2.1 MB | 1.7 KB | 2.54 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 161.01 ms | 2.86 ms | 157.71 ms | 159.37 ms | 45.3 MB | 1.7 KB | 19.28 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.69 ms | 105.88 µs | 14.56 ms | 16.13 ms | 52.0 MB | 1.7 KB | 18.90 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.80 ms | 112.05 µs | 14.58 ms | 16.47 ms | 52.1 MB | 1.7 KB | 19.31 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 127.29 ms | 280.89 µs | 126.89 ms | 129.59 ms | 48.2 MB | 1.7 KB | 16.85 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.81 ms | 203.03 µs | 12.50 ms | 19.97 ms | 79.2 MB | 1.7 KB | 17.45 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 62.36 ms | 1.09 ms | 60.62 ms | 60.17 ms | 3.5 MB | 489 B | 132.12 µs cold, 500 ns warm; 2.84 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 68.75 ms | 1.19 ms | 67.35 ms | 64.93 ms | 4.6 MB | 540 B | 5.38 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 37.84 ms | 989.25 µs | 36.37 ms | 38.44 ms | 1.9 MB | 540 B | 2.45 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 5.94 ms | 82.14 µs | 5.74 ms | 5.38 ms | 2.1 MB | 540 B | 2.40 ms as a whole process |  |
| Node `--jitless` | Purpose | 255.16 ms | 2.57 ms | 249.52 ms | 245.69 ms | 48.6 MB | 514 B | 21.73 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 93.00 ms | 24.41 ms | 67.97 ms | 92.69 ms | 52.6 MB | 514 B | 20.53 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 72.50 ms | 1.02 ms | 70.93 ms | 97.20 ms | 52.5 MB | 514 B | 19.49 ms as a whole process |  |
| Java `-Xint` | Purpose | 1953.98 ms | 49.17 ms | 1930.22 ms | 1950.34 ms | 48.3 MB | 588 B | 17.05 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 37.63 ms | 799.37 µs | 36.46 ms | 63.15 ms | 153.8 MB | 588 B | 17.41 ms as a whole process |  |
| Wax | Normal | 25.39 ms | 105.57 µs | 25.22 ms | 25.32 ms | 4.2 MB | 507 B | 128.71 µs cold, 417 ns warm; 2.51 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 30.48 ms | 254.40 µs | 30.09 ms | 30.14 ms | 5.8 MB | 478 B | 4.87 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 31.39 ms | 445.91 µs | 30.86 ms | 30.63 ms | 2.8 MB | 478 B | 2.27 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.20 ms | 885.56 µs | 11.24 ms | 11.61 ms | 3.1 MB | 478 B | 2.44 ms as a whole process |  |
| Node `--jitless` | Normal | 51.53 ms | 586.88 µs | 50.87 ms | 53.23 ms | 56.4 MB | 477 B | 18.97 ms as a whole process |  |
| Node (JIT), from cold | Normal | 35.70 ms | 451.00 µs | 35.12 ms | 36.44 ms | 62.5 MB | 477 B | 19.00 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 35.90 ms | 448.01 µs | 35.10 ms | 36.56 ms | 88.3 MB | 477 B | 18.85 ms as a whole process |  |
| Java `-Xint` | Normal | 824.80 ms | 4.18 ms | 819.52 ms | 822.04 ms | 51.2 MB | 527 B | 17.62 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 15.15 ms | 327.88 µs | 14.82 ms | 32.65 ms | 156.5 MB | 527 B | 18.01 ms as a whole process |  |
| Wax | Ceil.source | 25.81 ms | 112.15 µs | 25.67 ms | 25.57 ms | 4.2 MB | 507 B | 134.62 µs cold, 333 ns warm; 2.72 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 25.43 ms | 137.16 µs | 25.26 ms | 25.24 ms | 4.2 MB | 507 B | 129.25 µs cold, 333 ns warm; 2.62 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 23.40 ms | 176.13 µs | 23.12 ms | 23.32 ms | 4.0 MB | 507 B | 105.79 µs cold, 250 ns warm; 2.52 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 23.65 ms | 191.44 µs | 23.33 ms | 23.47 ms | 4.0 MB | 507 B | 97.33 µs cold, 208 ns warm; 2.75 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 30.87 ms | 426.74 µs | 30.18 ms | 30.48 ms | 5.8 MB | 478 B | 4.94 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 30.81 ms | 847.11 µs | 28.59 ms | 29.95 ms | 2.8 MB | 478 B | 2.24 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 13.30 ms | 866.31 µs | 12.01 ms | 12.19 ms | 3.1 MB | 478 B | 2.34 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 53.87 ms | 964.10 µs | 52.06 ms | 53.12 ms | 56.3 MB | 477 B | 20.64 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 35.65 ms | 332.96 µs | 35.20 ms | 36.34 ms | 62.4 MB | 477 B | 19.12 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 35.82 ms | 261.28 µs | 35.35 ms | 36.69 ms | 88.2 MB | 477 B | 19.08 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 822.49 ms | 8.28 ms | 813.71 ms | 831.90 ms | 51.2 MB | 527 B | 17.35 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 15.51 ms | 455.16 µs | 14.92 ms | 34.51 ms | 156.5 MB | 527 B | 18.23 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 294.65 µs | 7.16 µs | 287.38 µs | 310.92 µs | 3.2 MB | 211 B | 97.79 µs cold, 458 ns warm; 2.61 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 147.23 ms | 3.24 ms | 145.80 ms | 147.23 ms | 10.0 MB | 195 B | 5.02 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 33.41 ms | 164.87 µs | 33.21 ms | 31.43 ms | 3.3 MB | 195 B | 2.43 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 21.06 ms | 331.60 µs | 20.81 ms | 21.29 ms | 3.6 MB | 195 B | 2.31 ms as a whole process |  |
| Node `--jitless` | Purpose | 390.20 µs | 147.47 µs | 257.96 µs | 1.04 ms | 52.5 MB | 223 B | 21.21 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 216.23 µs | 149.76 µs | 83.46 µs | 898.83 µs | 57.8 MB | 223 B | 19.39 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 139.66 µs | 119.75 µs | 61.25 µs | 885.83 µs | 57.9 MB | 223 B | 19.13 ms as a whole process |  |
| Java `-Xint` | Purpose | 105.23 ms | 2.03 ms | 102.86 ms | 130.04 ms | 396.0 MB | 234 B | 17.50 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 27.22 ms | 1.07 ms | 26.33 ms | 53.93 ms | 1 GB | 234 B | 18.39 ms as a whole process |  |
| Wax | Normal | 330.58 µs | 7.21 µs | 323.04 µs | 343.92 µs | 3.4 MB | 180 B | 108.00 µs cold, 500 ns warm; 2.57 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 164.49 ms | 443.89 µs | 163.73 ms | 165.87 ms | 11.1 MB | 138 B | 5.04 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 42.51 ms | 409.04 µs | 42.04 ms | 41.93 ms | 4.9 MB | 138 B | 2.45 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.85 ms | 240.25 µs | 19.56 ms | 20.22 ms | 5.1 MB | 138 B | 2.37 ms as a whole process |  |
| Node `--jitless` | Normal | 508.48 µs | 325.93 µs | 266.83 µs | 1.18 ms | 61.2 MB | 155 B | 19.14 ms as a whole process |  |
| Node (JIT), from cold | Normal | 500.79 µs | 479.04 µs | 133.62 µs | 1.06 ms | 65.2 MB | 155 B | 19.40 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 280.24 µs | 320.75 µs | 123.67 µs | 1.11 ms | 69.3 MB | 155 B | 19.25 ms as a whole process |  |
| Java `-Xint` | Normal | 116.66 ms | 1.21 ms | 115.84 ms | 141.30 ms | 396.1 MB | 169 B | 17.31 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 32.88 ms | 351.31 µs | 32.59 ms | 61.20 ms | 1 GB | 169 B | 17.98 ms as a whole process |  |
| Wax | Ceil.source | 327.25 µs | 6.99 µs | 321.17 µs | 343.04 µs | 3.4 MB | 180 B | 114.88 µs cold, 417 ns warm; 2.58 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 351.19 µs | 8.54 µs | 342.25 µs | 385.12 µs | 3.4 MB | 180 B | 98.04 µs cold, 417 ns warm; 2.64 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 302.24 µs | 3.03 µs | 299.50 µs | 313.17 µs | 3.0 MB | 180 B | 73.54 µs cold, 291 ns warm; 2.59 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 300.32 µs | 6.41 µs | 291.67 µs | 315.83 µs | 3.0 MB | 180 B | 74.79 µs cold, 292 ns warm; 2.49 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 164.03 ms | 325.03 µs | 163.48 ms | 166.48 ms | 11.1 MB | 138 B | 4.87 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 42.14 ms | 359.00 µs | 41.67 ms | 42.41 ms | 4.7 MB | 138 B | 2.34 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.81 ms | 205.57 µs | 19.52 ms | 20.48 ms | 5.0 MB | 138 B | 2.37 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 507.77 µs | 343.86 µs | 275.71 µs | 1.15 ms | 61.4 MB | 155 B | 19.53 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 491.38 µs | 454.41 µs | 152.00 µs | 1.04 ms | 65.2 MB | 155 B | 19.32 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 277.72 µs | 321.65 µs | 125.29 µs | 1.02 ms | 69.3 MB | 155 B | 19.32 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 11.20 ms | 155.39 µs | 10.95 ms | 11.24 ms | 39.6 MB | 322 B | 17.41 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 116.72 µs | 77.43 µs | 82.54 µs | 1.46 ms | 50.9 MB | 322 B | 18.00 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 83.07 ms | 1.37 ms | 82.02 ms | 82.01 ms | 3.1 MB | 505 B | 144.62 µs cold, 333 ns warm; 2.58 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 101.48 ms | 2.25 ms | 96.72 ms | 96.10 ms | 4.6 MB | 411 B | 5.34 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 123.68 ms | 2.87 ms | 120.96 ms | 132.01 ms | 2.3 MB | 411 B | 2.60 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 99.19 ms | 2.72 ms | 96.05 ms | 96.56 ms | 2.7 MB | 411 B | 2.52 ms as a whole process |  |
| Node `--jitless` | Purpose | 78.29 ms | 1.35 ms | 76.62 ms | 80.02 ms | 59.6 MB | 444 B | 22.63 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 11.79 ms | 535.78 µs | 10.88 ms | 15.72 ms | 66.0 MB | 444 B | 21.61 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.65 ms | 681.76 µs | 10.10 ms | 13.53 ms | 114.8 MB | 444 B | 19.42 ms as a whole process |  |
| Java `-Xint` | Purpose | 149.14 ms | 4.15 ms | 143.26 ms | 153.16 ms | 67.2 MB | 595 B | 17.55 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.38 ms | 293.45 µs | 10.01 ms | 15.39 ms | 398.7 MB | 595 B | 22.31 ms as a whole process |  |
| Wax | Normal | 106.73 ms | 1.83 ms | 104.21 ms | 123.86 ms | 7.8 MB | 942 B | 185.88 µs cold, 334 ns warm; 3.01 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled |
| Luau (interpreter) | Normal | 169.88 ms | 30.83 ms | 146.48 ms | 136.17 ms | 41.4 MB | 799 B | 4.99 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 132.74 ms | 2.33 ms | 129.10 ms | 130.05 ms | 41.3 MB | 799 B | 2.40 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 81.60 ms | 1.23 ms | 79.86 ms | 82.04 ms | 43.8 MB | 799 B | 2.39 ms as a whole process |  |
| Node `--jitless` | Normal | 120.03 ms | 2.73 ms | 115.33 ms | 114.52 ms | 213.1 MB | 878 B | 19.49 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.57 ms | 866.71 µs | 13.49 ms | 17.51 ms | 129.9 MB | 878 B | 19.37 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 15.11 ms | 350.42 µs | 14.77 ms | 17.27 ms | 224.3 MB | 878 B | 20.98 ms as a whole process |  |
| Java `-Xint` | Normal | 163.13 ms | 1.74 ms | 161.45 ms | 168.64 ms | 83.8 MB | 1.0 KB | 17.72 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.92 ms | 323.17 µs | 9.66 ms | 17.61 ms | 515.2 MB | 1.0 KB | 18.28 ms as a whole process |  |
| Wax | Ceil.source | 109.72 ms | 3.27 ms | 103.32 ms | 114.91 ms | 7.8 MB | 942 B | 160.79 µs cold, 292 ns warm; 2.84 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 105.41 ms | 1.25 ms | 104.26 ms | 108.08 ms | 7.8 MB | 942 B | 169.46 µs cold, 250 ns warm; 2.93 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.program | 99.19 ms | 1.49 ms | 97.13 ms | 99.08 ms | 7.5 MB | 942 B | 145.67 µs cold, 208 ns warm; 2.75 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 98.32 ms | 3.53 ms | 93.23 ms | 100.41 ms | 7.5 MB | 942 B | 147.83 µs cold, 250 ns warm; 2.59 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 140.98 ms | 2.69 ms | 136.35 ms | 136.79 ms | 44.1 MB | 799 B | 5.24 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 137.64 ms | 1.91 ms | 135.12 ms | 135.10 ms | 41.8 MB | 799 B | 2.58 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 93.11 ms | 9.39 ms | 85.38 ms | 86.09 ms | 40.4 MB | 799 B | 3.30 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 143.14 ms | 28.82 ms | 125.65 ms | 129.85 ms | 213.3 MB | 878 B | 21.92 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 15.52 ms | 940.81 µs | 14.53 ms | 18.49 ms | 129.7 MB | 878 B | 19.75 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.82 ms | 104.65 µs | 14.72 ms | 17.87 ms | 224.5 MB | 878 B | 20.71 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 162.15 ms | 3.65 ms | 159.66 ms | 181.12 ms | 83.8 MB | 1.0 KB | 17.07 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 10.23 ms | 411.54 µs | 9.73 ms | 18.95 ms | 515.0 MB | 1.0 KB | 18.05 ms as a whole process | the Normal program stands in |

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
| Wax | Normal | 1128.81 ms | 37.16 ms | 1090.83 ms | 1064.16 ms | 7.1 MB | 5.7 KB | 412.25 µs cold, 625 ns warm; 3.18 ms as a whole process | 2.3 MB counted by Wax; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1299.74 ms | 18.19 ms | 1288.14 ms | 1293.97 ms | 22.2 MB | 5.0 KB | 5.55 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1450.01 ms | 10.23 ms | 1435.57 ms | 1532.99 ms | 14.1 MB | 5.0 KB | 2.39 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 561.61 ms | 10.08 ms | 546.11 ms | 561.38 ms | 19.4 MB | 5.0 KB | 2.48 ms as a whole process |  |

Wax takes 87% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 67.27 µs (±8.50 µs, least 59.67 µs) | 19.72 µs (±5.26 µs, least 14.75 µs) | 12.89 µs (±11.38 µs, least 8.38 µs) | 18 ns (±0 ns, least 18 ns) | 42 ns (±0 ns, least 42 ns) | 512 B | 4.5 MB | counted by Wax |
| Luau (interpreter) | Purpose | 10.60 µs (±1.15 µs, least 8.75 µs) | 17.65 µs (±2.34 µs, least 15.54 µs) | ? | 41 ns (±1 ns, least 39 ns) | 20 ns (±2 ns, least 19 ns) | 3.0 KB | 4.6 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 3.70 µs (±675 ns, least 3.00 µs) | 6.70 µs (±1.16 µs, least 5.00 µs) | 1.10 µs (±568 ns, least 0 ns) | 22 ns (±1 ns, least 21 ns) | 14 ns (±2 ns, least 11 ns) | 1.2 KB | 1.7 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.80 µs (±632 ns, least 3.00 µs) | 7.20 µs (±2.10 µs, least 4.00 µs) | 1.10 µs (±568 ns, least 0 ns) | 13 ns (±0 ns, least 12 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| Node `--jitless` | Purpose | 30.81 µs (±8.17 µs, least 21.04 µs) | 63.52 µs (±77.66 µs, least 37.50 µs) | ? | 57 ns (±1 ns, least 55 ns) | 30 ns (±1 ns, least 29 ns) | 0 B | 45.7 MB | the engine's own heap |
| Node (JIT) | Purpose | 33.63 µs (±5.37 µs, least 18.58 µs) | 37.82 µs (±1.84 µs, least 35.21 µs) | ? | 9 ns (±0 ns, least 8 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.0 MB | the engine's own heap |
| Wax | Normal | 4.86 µs (±63 ns, least 4.76 µs) | 175 ns (±4 ns, least 171 ns) | 557 ns (±11 ns, least 542 ns) | 19 ns (±0 ns, least 19 ns) | 42 ns (±0 ns, least 42 ns) | 512 B | 10.1 MB | counted by Wax |
| Luau (interpreter) | Normal | 5.00 µs (±193 ns, least 4.71 µs) | 190 ns (±7 ns, least 180 ns) | ? | 34 ns (±1 ns, least 33 ns) | 18 ns (±1 ns, least 17 ns) | 2.0 KB | 6.0 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.82 µs (±25 ns, least 1.79 µs) | 182 ns (±9 ns, least 173 ns) | 289 ns (±10 ns, least 273 ns) | 28 ns (±1 ns, least 27 ns) | 16 ns (±2 ns, least 13 ns) | 1.0 KB | 5.0 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.86 µs (±24 ns, least 1.83 µs) | 367 ns (±12 ns, least 350 ns) | 500 ns (±88 ns, least 251 ns) | 100 ns (±3 ns, least 95 ns) | 110 ns (±13 ns, least 101 ns) | 1.0 KB | 5.8 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.16 µs (±22 ns, least 1.12 µs) | 674 ns (±26 ns, least 640 ns) | ? | 51 ns (±1 ns, least 50 ns) | 24 ns (±0 ns, least 23 ns) | 643 B | 48.6 MB | the engine's own heap |
| Node (JIT) | Normal | 1.10 µs (±26 ns, least 1.06 µs) | 677 ns (±27 ns, least 645 ns) | ? | 22 ns (±0 ns, least 22 ns) | 7 ns (±0 ns, least 6 ns) | 643 B | 55.8 MB | the engine's own heap |
| Wax | Ceil.source | 4.88 µs (±41 ns, least 4.83 µs) | 185 ns (±11 ns, least 168 ns) | 559 ns (±16 ns, least 543 ns) | 19 ns (±0 ns, least 19 ns) | 42 ns (±0 ns, least 41 ns) | 512 B | 10.1 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.91 µs (±85 ns, least 4.76 µs) | 184 ns (±9 ns, least 175 ns) | 579 ns (±18 ns, least 553 ns) | 20 ns (±1 ns, least 19 ns) | 43 ns (±0 ns, least 42 ns) | 512 B | 10.1 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 4.17 µs (±51 ns, least 4.10 µs) | 167 ns (±7 ns, least 158 ns) | 497 ns (±18 ns, least 469 ns) | 18 ns (±1 ns, least 17 ns) | 39 ns (±0 ns, least 39 ns) | 512 B | 9.8 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 4.21 µs (±56 ns, least 4.13 µs) | 170 ns (±12 ns, least 158 ns) | 491 ns (±12 ns, least 477 ns) | 18 ns (±0 ns, least 17 ns) | 39 ns (±0 ns, least 39 ns) | 512 B | 9.8 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 4.98 µs (±120 ns, least 4.79 µs) | 195 ns (±16 ns, least 175 ns) | ? | 34 ns (±1 ns, least 33 ns) | 18 ns (±0 ns, least 17 ns) | 2.0 KB | 6.0 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.84 µs (±26 ns, least 1.81 µs) | 182 ns (±4 ns, least 175 ns) | 283 ns (±9 ns, least 271 ns) | 28 ns (±0 ns, least 27 ns) | 15 ns (±2 ns, least 13 ns) | 1.0 KB | 5.0 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.85 µs (±24 ns, least 1.81 µs) | 369 ns (±16 ns, least 349 ns) | 439 ns (±128 ns, least 250 ns) | 100 ns (±3 ns, least 96 ns) | 117 ns (±19 ns, least 103 ns) | 1.0 KB | 5.8 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.16 µs (±20 ns, least 1.12 µs) | 678 ns (±23 ns, least 650 ns) | ? | 51 ns (±1 ns, least 48 ns) | 24 ns (±1 ns, least 23 ns) | 643 B | 48.6 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.10 µs (±26 ns, least 1.06 µs) | 676 ns (±19 ns, least 653 ns) | ? | 22 ns (±0 ns, least 21 ns) | 6 ns (±1 ns, least 6 ns) | 643 B | 55.8 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 30.29 ms | 35.29 ms (+16.5%) |
| n-body, 100,000 steps | 51.99 ms | 49.69 ms (-4.4%) |
| spectral-norm, size 200 | 17.78 ms | 17.96 ms (+1.0%) |
| fannkuch-redux, 9 | 100.06 ms | 97.33 ms (-2.7%) |
| word count, 500,000 words | 25.56 ms | 25.49 ms (-0.3%) |
| text building, 20,000 joins | 333.67 µs | 331.38 µs (-0.7%) |
| binary-trees, depth 14 | 103.90 ms | 103.19 ms (-0.7%) |

## The big number types, one operation at a time (Purpose)

The fixed set of the big-number speed job: each type's operations on numbers of each size, over and over, with the same programs in Wax (`bench/programs/bignum.TYPE.wax`), in Python (`bignum.TYPE.py`, with `int`, or `decimal` set to decimal128's rules for `Decimal` and with room for every digit for `HugeDecimal`) and, for `Int`, in `gmpy2` for reference. Sizes are in digits; a `Decimal` holds 34 at most. Python is the bar; `gmpy2` has no target.

| Type | Operation | Digits | Wax mean | Wax least | Python mean | Python least | `gmpy2` mean | Wax's share of Python's time |
|---|---|---|---|---|---|---|---|---|
| `Int` | adding | 18 | 9.00 ms | 7.34 ms | 47.80 ms | 47.07 ms | 60.49 ms | 19% |
| `Int` | adding | 300 | 73.57 ms | 73.17 ms | 54.14 ms | 53.98 ms | 37.02 ms | 136% |
| `Int` | adding | 3000 | 77.42 ms | 77.28 ms | 92.82 ms | 92.62 ms | 20.76 ms | 83% |
| `Int` | multiplying | 18 | 70.57 ms | 69.45 ms | 83.83 ms | 83.45 ms | 79.13 ms | 84% |
| `Int` | multiplying | 300 | 84.99 ms | 84.72 ms | 89.58 ms | 89.26 ms | 12.90 ms | 95% |
| `Int` | multiplying | 3000 | 52.91 ms | 52.71 ms | 54.28 ms | 54.03 ms | 5.46 ms | 97% |
| `Int` | dividing | 18 | 122.97 ms | 120.90 ms | 159.36 ms | 155.32 ms | 100.85 ms | 77% |
| `Int` | dividing | 300 | 156.61 ms | 156.35 ms | 198.21 ms | 197.48 ms | 32.30 ms | 79% |
| `Int` | dividing | 3000 | 128.63 ms | 128.17 ms | 131.73 ms | 131.55 ms | 11.98 ms | 98% |
| `Int` | powers | 18 | 22.09 ms | 21.83 ms | 157.38 ms | 154.48 ms | 182.72 ms | 14% |
| `Int` | powers | 300 | 39.16 ms | 38.77 ms | 38.86 ms | 38.75 ms | 13.31 ms | 101% |
| `Int` | powers | 3000 | 20.83 ms | 20.68 ms | 16.63 ms | 16.55 ms | 2.28 ms | 125% |
| `Int` | showing as text | 18 | 135.15 ms | 134.64 ms | 156.84 ms | 155.32 ms | 209.26 ms | 86% |
| `Int` | showing as text | 300 | 122.33 ms | 122.07 ms | 115.93 ms | 115.06 ms | 70.35 ms | 106% |
| `Int` | showing as text | 3000 | 79.59 ms | 79.43 ms | 129.05 ms | 128.81 ms | 15.60 ms | 62% |
| `Decimal` | adding | 6 | 35.96 ms | 35.68 ms | 67.03 ms | 65.97 ms | – | 54% |
| `Decimal` | adding | 34 | 36.58 ms | 36.37 ms | 66.09 ms | 65.03 ms | – | 55% |
| `Decimal` | multiplying | 6 | 19.03 ms | 18.90 ms | 34.46 ms | 34.09 ms | – | 55% |
| `Decimal` | multiplying | 34 | 37.81 ms | 37.49 ms | 50.66 ms | 49.72 ms | – | 75% |
| `Decimal` | dividing | 6 | 56.56 ms | 55.73 ms | 57.26 ms | 56.94 ms | – | 99% |
| `Decimal` | dividing | 34 | 71.70 ms | 71.38 ms | 114.49 ms | 112.96 ms | – | 63% |
| `Decimal` | powers | 6 | 78.68 ms | 78.34 ms | 105.94 ms | 103.12 ms | – | 74% |
| `Decimal` | powers | 34 | 194.31 ms | 193.85 ms | 185.90 ms | 185.71 ms | – | 105% |
| `Decimal` | showing as text | 6 | 37.58 ms | 37.39 ms | 43.12 ms | 41.75 ms | – | 87% |
| `Decimal` | showing as text | 34 | 67.61 ms | 66.97 ms | 70.00 ms | 69.58 ms | – | 97% |
| `HugeDecimal` | every operation | | not run: how a `HugeDecimal` is written as a type isn't decided | | | | | |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `Int`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `Int` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `Int`: 3000 factorial, 9,131 digits | 1.35 ms | 12.26 µs | 1.34 ms | 3.5 MB | 1.60 ms | 1.58 ms | 307.17 µs |
| `Int`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.42 ms | 13.91 µs | 1.41 ms | 3.4 MB | 1.54 ms | 1.51 ms | 1.09 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 99.62 ms | 232.38 µs | 99.33 ms | 3.0 MB | 165.27 ms | 164.82 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 67.02 ms | 195.88 µs | 66.72 ms | 3.0 MB | 83.81 ms | 82.44 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | not run: how a `HugeDecimal` is written as a type isn't decided | | | | | | |
| `HugeDecimal`: the money sums, kept exactly | not run: how a `HugeDecimal` is written as a type isn't decided | | | | | | |
| the money sums in `Float`s, as a yardstick | 10.48 ms | 134.97 µs | 10.28 ms | 2.9 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two integers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 10 ns | |
| Wax | Rust | 7 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
