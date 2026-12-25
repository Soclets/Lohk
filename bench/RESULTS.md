# Lohk's benchmark results

Written by `lohk-bench report` (see `bench/run.sh`). The benchmarks are D57's and D184's, run by D58's rules: every benchmark in every kind, every number saying its kind, and every answer checked before its time counts.

## Setup

- **Machine:** Apple M5, 10 cores, 24 GB.
- **System:** macOS 27.3 (27.3.0).
- **Lohk:** this repository, built by `rustc 1.96.1 (31fca3adb 2026-06-26)`, release profile (optimised, link-time optimisation, one code unit).
- **Luau:** `0.751`, the newest, at its highest level, `-O2` (D264): its interpreter, with native code generation off.
- **LuaJIT:** `LuaJIT 2.1.1787165859 -- Copyright (C) 2005-2026 Mike Pall. https://luajit.org/`, with `-joff` (its interpreter alone, a bar for goal 1 by D142) and without (its JIT on, for reference). It runs the Luau programs as they are, which are plain Lua.
- **Node:** `v24.16.0`, with `--jitless` (only Ignition, V8's bytecode interpreter) and without (V8's JITs on).
- **Java:** `openjdk version "26.0.2.1" 2026-08-18`, with `-Xint` (HotSpot's bytecode interpreter alone) and without (its JITs on, warmed up 30 times), for reference. Each program is compiled by `javac` first, outside its timing.
- **Python:** `Python 3.14.7`, with `gmpy2` `2.3.2` (on GMP), in `target/bench-python`, which `bench/run.sh` makes; Python's `decimal` is on libmpdec `4.0.1`.
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 3.77 4.13 3.89 }` before, `{ 2.06 2.53 3.15 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Lohk (cold, then warm, when Lohk reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Lohk's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Lohk | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 31.30 ms | 67.96 ms | **met**: Lohk takes 46% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 51.83 ms | 68.66 ms | **met**: Lohk takes 75% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 15.49 ms | 16.94 ms | **met**: Lohk takes 91% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 97.82 ms | 213.20 ms | **met**: Lohk takes 46% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 24.64 ms | 31.04 ms | **met**: Lohk takes 79% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 328.44 µs | 161.22 ms | **met**: Lohk takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 102.52 ms | 127.58 ms | **met**: Lohk takes 80% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.07 ms | 4.15 ms | **met**: Lohk takes 50% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 19 ns | 40 ns | **met**: Lohk takes 48% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 168 ns | 201 ns | **met**: Lohk takes 84% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 5.07 µs | 5.40 µs | **met**: Lohk takes 94% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 31.30 ms | 33.92 ms | **met**: Lohk takes 92% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 51.83 ms | 71.56 ms | **met**: Lohk takes 72% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 15.49 ms | 44.62 ms | **met**: Lohk takes 35% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 97.82 ms | 147.82 ms | **met**: Lohk takes 66% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 24.64 ms | 31.94 ms | **met**: Lohk takes 77% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 328.44 µs | 41.46 ms | **met**: Lohk takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 102.52 ms | 128.17 ms | **met**: Lohk takes 80% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.07 ms | 2.95 ms | **met**: Lohk takes 70% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 19 ns | 28 ns | **met**: Lohk takes 69% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 168 ns | 180 ns | **met**: Lohk takes 93% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 5.07 µs | 1.80 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 553 ns | 285 ns | **met**: Lohk takes 194% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.lohkc` file, reusing what was verified | 130 ns | | for reference, no target |
| D171. Checking a `.lohkc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 39.64 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 11 ns | a Rust door: 7 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.5× a Rust door's time |
| D155. Faster than Python's built-ins | `Int`: 3000 factorial, 9,131 digits | 1.34 ms | 1.59 ms | **met**: Lohk takes 84% of its time |
| D155. Faster than Python's built-ins | `Int`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.42 ms | 1.53 ms | **met**: Lohk takes 93% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 69.70 ms | 164.05 ms | **met**: Lohk takes 42% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 57.03 ms | 81.85 ms | **met**: Lohk takes 70% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 40,000 years of 5% interest, growing to 850 digits | 4.40 ms | 10.89 ms | **met**: Lohk takes 40% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 31.30 ms | 96.91 ms | **met**: Lohk takes 32% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 51.83 ms | 175.15 ms | **met**: Lohk takes 30% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 24.64 ms | 52.09 ms | **met**: Lohk takes 47% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 328.44 µs | 517.17 µs | **met**: Lohk takes 64% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 19 ns | host call 42 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |
| 4. A 10,000-line script loads in under 100 ms | a generated script of 9996 lines | 5.77 ms best of 10 | 100 ms | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Lohk | Java `-Xint` | Luau (interpreter) | Lohk's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 31.30 ms | 92.23 ms | 67.96 ms | 34% |
| n-body, 100,000 steps | 51.83 ms | 61.11 ms | 68.66 ms | 85% |
| spectral-norm, size 200 | 15.49 ms | 26.77 ms | 16.94 ms | 58% |
| fannkuch-redux, 9 | 97.82 ms | 128.27 ms | 213.20 ms | 76% |
| word count, 500,000 words | 24.64 ms | 813.63 ms | 31.04 ms | 3.0% |
| text building, 20,000 joins | 328.44 µs | 114.62 ms | 161.22 ms | 0.3% |
| binary-trees, depth 14 | 102.52 ms | 161.34 ms | 127.58 ms | 64% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Lohk | Purpose | 90.32 ms | 1.71 ms | 88.50 ms | 110.89 ms | 3.0 MB | 373 B | 1.02 ms cold, 459 ns warm; 2.60 ms as a whole process | 32.0 KB counted by Lohk; 176 B compiled |
| Luau (interpreter) | Purpose | 200.96 ms | 665.61 µs | 199.69 ms | 204.75 ms | 3.6 MB | 339 B | 2.89 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 97.88 ms | 2.06 ms | 94.32 ms | 96.01 ms | 1.6 MB | 339 B | 2.44 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 45.48 ms | 1.54 ms | 44.05 ms | 46.30 ms | 1.9 MB | 339 B | 2.37 ms as a whole process |  |
| Node `--jitless` | Purpose | 321.84 ms | 570.55 µs | 321.11 ms | 322.96 ms | 43.5 MB | 362 B | 19.70 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 126.00 ms | 86.40 µs | 125.89 ms | 126.55 ms | 49.2 MB | 362 B | 18.77 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 125.90 ms | 93.08 µs | 125.77 ms | 126.53 ms | 49.2 MB | 362 B | 18.47 ms as a whole process |  |
| Java `-Xint` | Purpose | 203.72 ms | 2.66 ms | 199.15 ms | 200.77 ms | 36.8 MB | 373 B | 16.64 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 45.57 ms | 701.67 µs | 45.16 ms | 45.52 ms | 40.2 MB | 373 B | 17.48 ms as a whole process |  |
| Lohk | Normal | 31.30 ms | 253.28 µs | 30.82 ms | 30.25 ms | 2.9 MB | 163 B | 101.25 µs cold, 292 ns warm; 2.66 ms as a whole process | 2.0 KB counted by Lohk; 88 B compiled |
| Luau (interpreter) | Normal | 67.96 ms | 143.04 µs | 67.72 ms | 68.48 ms | 3.2 MB | 143 B | 2.71 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 33.92 ms | 55.29 µs | 33.79 ms | 33.80 ms | 1.6 MB | 143 B | 2.47 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.50 ms | 12.87 µs | 7.49 ms | 7.92 ms | 1.9 MB | 143 B | 2.41 ms as a whole process |  |
| Node `--jitless` | Normal | 96.91 ms | 1.82 ms | 95.04 ms | 96.12 ms | 43.3 MB | 137 B | 18.81 ms as a whole process |  |
| Node (JIT), from cold | Normal | 9.91 ms | 707.21 µs | 9.49 ms | 10.32 ms | 48.5 MB | 137 B | 20.16 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 9.49 ms | 132.11 µs | 9.34 ms | 9.76 ms | 48.6 MB | 137 B | 18.45 ms as a whole process |  |
| Java `-Xint` | Normal | 92.23 ms | 180.29 µs | 91.96 ms | 90.05 ms | 36.5 MB | 153 B | 16.79 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 2.94 ms | 57.99 µs | 2.90 ms | 3.21 ms | 40.1 MB | 153 B | 17.38 ms as a whole process |  |
| Lohk | Ceil.source | 31.69 ms | 262.45 µs | 31.23 ms | 30.84 ms | 2.9 MB | 163 B | 103.29 µs cold, 250 ns warm; 2.67 ms as a whole process | 2.0 KB counted by Lohk; 88 B compiled; the Normal program stands in |
| Lohk | Ceil.machine | 29.63 ms | 445.96 µs | 28.75 ms | 47.65 ms | 2.9 MB | 163 B | 1.25 ms cold, 625 ns warm; 2.51 ms as a whole process | 2.0 KB counted by Lohk; 88 B compiled; the Normal program stands in |
| Lohk | Ceil.program | 28.85 ms | 860.46 µs | 27.94 ms | 48.96 ms | 2.5 MB | 163 B | 1.21 ms cold, 833 ns warm; 2.49 ms as a whole process | 2.0 KB counted by Lohk; 88 B compiled; the Normal program stands in |
| Lohk | Ceil.machine.program | 28.78 ms | 625.64 µs | 28.30 ms | 48.32 ms | 2.5 MB | 163 B | 949.17 µs cold, 416 ns warm; 2.52 ms as a whole process | 2.0 KB counted by Lohk; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 69.53 ms | 244.93 µs | 69.17 ms | 70.85 ms | 3.2 MB | 143 B | 2.61 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.83 ms | 93.49 µs | 33.69 ms | 33.77 ms | 1.6 MB | 143 B | 2.39 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.15 ms | 45.11 µs | 7.07 ms | 7.37 ms | 1.9 MB | 143 B | 2.43 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 93.11 ms | 641.17 µs | 92.10 ms | 92.99 ms | 43.3 MB | 137 B | 18.96 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 10.00 ms | 775.20 µs | 9.34 ms | 10.87 ms | 48.6 MB | 137 B | 18.50 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 9.41 ms | 68.66 µs | 9.35 ms | 9.96 ms | 48.7 MB | 137 B | 18.54 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 92.70 ms | 742.84 µs | 91.29 ms | 90.79 ms | 36.5 MB | 153 B | 16.87 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.91 ms | 45.13 µs | 2.89 ms | 3.20 ms | 40.1 MB | 153 B | 17.52 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: `BinRat` maths, records. Purpose isolates `BinRat` maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Lohk | Purpose | 49.77 ms | 589.89 µs | 48.98 ms | 50.48 ms | 3.0 MB | 548 B | 145.75 µs cold, 250 ns warm; 2.65 ms as a whole process | 512 B counted by Lohk; 232 B compiled |
| Luau (interpreter) | Purpose | 93.01 ms | 313.07 µs | 92.63 ms | 92.84 ms | 3.2 MB | 433 B | 2.84 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 76.54 ms | 311.25 µs | 76.10 ms | 76.17 ms | 1.6 MB | 433 B | 2.33 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.75 ms | 28.42 µs | 6.71 ms | 6.76 ms | 1.8 MB | 433 B | 2.36 ms as a whole process |  |
| Node `--jitless` | Purpose | 244.65 ms | 1.04 ms | 243.08 ms | 244.89 ms | 46.5 MB | 460 B | 18.52 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 19.14 ms | 68.68 µs | 19.07 ms | 19.32 ms | 50.7 MB | 460 B | 19.64 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 19.05 ms | 65.18 µs | 18.90 ms | 19.12 ms | 50.3 MB | 460 B | 19.73 ms as a whole process |  |
| Java `-Xint` | Purpose | 96.50 ms | 828.77 µs | 95.67 ms | 96.29 ms | 36.5 MB | 522 B | 16.83 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 6.19 ms | 82.37 µs | 6.08 ms | 15.93 ms | 40.2 MB | 522 B | 17.45 ms as a whole process |  |
| Lohk | Normal | 51.83 ms | 415.45 µs | 51.22 ms | 53.17 ms | 3.6 MB | 3.6 KB | 345.08 µs cold, 416 ns warm; 2.73 ms as a whole process | 2.0 KB counted by Lohk; 1.8 KB compiled |
| Luau (interpreter) | Normal | 68.66 ms | 199.68 µs | 68.35 ms | 68.72 ms | 3.4 MB | 3.0 KB | 2.95 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 71.56 ms | 320.40 µs | 71.04 ms | 71.64 ms | 1.6 MB | 3.0 KB | 2.42 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.21 ms | 28.19 µs | 5.15 ms | 5.42 ms | 1.9 MB | 3.0 KB | 2.35 ms as a whole process |  |
| Node `--jitless` | Normal | 175.15 ms | 3.42 ms | 171.46 ms | 179.01 ms | 48.2 MB | 3.1 KB | 18.77 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.87 ms | 25.92 µs | 3.83 ms | 6.29 ms | 52.2 MB | 3.1 KB | 18.55 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.87 ms | 40.28 µs | 3.83 ms | 5.69 ms | 52.0 MB | 3.1 KB | 18.40 ms as a whole process |  |
| Java `-Xint` | Normal | 61.11 ms | 133.55 µs | 60.92 ms | 63.74 ms | 36.6 MB | 3.4 KB | 16.95 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.49 ms | 61.90 µs | 3.42 ms | 5.46 ms | 41.7 MB | 3.4 KB | 17.13 ms as a whole process |  |
| Lohk | Ceil.source | 48.43 ms | 188.47 µs | 48.21 ms | 49.11 ms | 3.5 MB | 3.6 KB | 292.54 µs cold, 292 ns warm; 2.92 ms as a whole process | 2.0 KB counted by Lohk; 1.8 KB compiled |
| Lohk | Ceil.machine | 47.38 ms | 277.16 µs | 46.94 ms | 49.50 ms | 3.4 MB | 3.6 KB | 331.92 µs cold, 291 ns warm; 2.85 ms as a whole process | 2.0 KB counted by Lohk; 1.8 KB compiled |
| Lohk | Ceil.program | 40.01 ms | 117.19 µs | 39.85 ms | 39.85 ms | 3.2 MB | 3.6 KB | 366.88 µs cold, 292 ns warm; 2.73 ms as a whole process | 2.0 KB counted by Lohk; 1.8 KB compiled |
| Lohk | Ceil.machine.program | 39.70 ms | 62.40 µs | 39.61 ms | 39.76 ms | 3.1 MB | 3.6 KB | 350.17 µs cold, 292 ns warm; 2.74 ms as a whole process | 2.0 KB counted by Lohk; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 68.99 ms | 129.99 µs | 68.80 ms | 69.07 ms | 3.4 MB | 3.0 KB | 2.89 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 71.46 ms | 348.15 µs | 71.02 ms | 70.86 ms | 1.6 MB | 3.0 KB | 2.54 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.19 ms | 22.42 µs | 5.14 ms | 5.38 ms | 1.9 MB | 3.0 KB | 2.40 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 177.10 ms | 3.83 ms | 172.73 ms | 180.89 ms | 48.1 MB | 3.1 KB | 18.86 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.86 ms | 15.20 µs | 3.83 ms | 5.58 ms | 52.0 MB | 3.1 KB | 18.72 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.98 ms | 94.20 µs | 3.83 ms | 5.66 ms | 51.8 MB | 3.1 KB | 19.07 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 62.56 ms | 283.88 µs | 62.24 ms | 64.64 ms | 36.6 MB | 3.4 KB | 16.78 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.48 ms | 61.87 µs | 3.39 ms | 5.58 ms | 41.6 MB | 3.4 KB | 17.36 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, `BinRat`s. Purpose isolates a loop over a list of 1,000 `BinRat`s, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Lohk | Purpose | 13.80 ms | 63.04 µs | 13.69 ms | 13.76 ms | 3.1 MB | 392 B | 136.00 µs cold, 250 ns warm; 2.63 ms as a whole process | 8.5 KB counted by Lohk; 216 B compiled |
| Luau (interpreter) | Purpose | 44.04 ms | 220.65 µs | 43.84 ms | 43.69 ms | 3.4 MB | 366 B | 2.63 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 76.87 ms | 32.40 µs | 76.83 ms | 76.87 ms | 1.7 MB | 366 B | 2.53 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 23.05 ms | 83.69 µs | 22.92 ms | 23.30 ms | 1.9 MB | 366 B | 2.42 ms as a whole process |  |
| Node `--jitless` | Purpose | 363.15 ms | 5.31 ms | 358.34 ms | 367.55 ms | 48.5 MB | 398 B | 19.24 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 34.86 ms | 36.94 ms | 15.52 ms | 22.16 ms | 52.7 MB | 398 B | 18.70 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 14.35 ms | 49.57 µs | 14.27 ms | 19.19 ms | 55.4 MB | 398 B | 18.33 ms as a whole process |  |
| Java `-Xint` | Purpose | 76.07 ms | 915.54 µs | 74.93 ms | 76.07 ms | 36.7 MB | 426 B | 16.87 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.86 ms | 287.99 µs | 9.60 ms | 12.45 ms | 40.4 MB | 426 B | 17.40 ms as a whole process |  |
| Lohk | Normal | 15.49 ms | 181.73 µs | 15.21 ms | 15.34 ms | 3.3 MB | 1.2 KB | 201.67 µs cold, 333 ns warm; 2.58 ms as a whole process | 9.2 KB counted by Lohk; 944 B compiled |
| Luau (interpreter) | Normal | 16.94 ms | 184.33 µs | 16.72 ms | 16.78 ms | 3.4 MB | 981 B | 2.82 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 44.62 ms | 604.32 µs | 43.96 ms | 44.29 ms | 1.7 MB | 981 B | 2.25 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.53 ms | 15.58 µs | 1.51 ms | 1.75 ms | 2.0 MB | 981 B | 2.21 ms as a whole process |  |
| Node `--jitless` | Normal | 63.31 ms | 387.68 µs | 62.64 ms | 63.01 ms | 48.5 MB | 1.0 KB | 18.65 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.68 ms | 289.63 µs | 1.51 ms | 3.22 ms | 52.9 MB | 1.0 KB | 18.86 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.61 ms | 39.48 µs | 1.57 ms | 3.53 ms | 52.8 MB | 1.0 KB | 18.91 ms as a whole process |  |
| Java `-Xint` | Normal | 26.77 ms | 291.96 µs | 26.22 ms | 26.97 ms | 37.5 MB | 1.1 KB | 16.77 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 679.83 µs | 53.97 µs | 653.38 µs | 4.61 ms | 42.7 MB | 1.1 KB | 17.35 ms as a whole process |  |
| Lohk | Ceil.source | 14.92 ms | 242.92 µs | 14.56 ms | 15.16 ms | 3.3 MB | 1.2 KB | 181.00 µs cold, 333 ns warm; 2.67 ms as a whole process | 9.2 KB counted by Lohk; 944 B compiled; the Normal program stands in |
| Lohk | Ceil.machine | 14.64 ms | 113.04 µs | 14.50 ms | 14.82 ms | 3.3 MB | 1.2 KB | 181.29 µs cold, 250 ns warm; 2.62 ms as a whole process | 9.2 KB counted by Lohk; 944 B compiled; the Normal program stands in |
| Lohk | Ceil.program | 15.53 ms | 42.16 µs | 15.47 ms | 15.51 ms | 2.9 MB | 1.2 KB | 156.58 µs cold, 208 ns warm; 2.58 ms as a whole process | 9.2 KB counted by Lohk; 944 B compiled; the Normal program stands in |
| Lohk | Ceil.machine.program | 16.03 ms | 191.22 µs | 15.58 ms | 15.96 ms | 2.9 MB | 1.2 KB | 164.54 µs cold, 166 ns warm; 2.72 ms as a whole process | 9.2 KB counted by Lohk; 944 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 16.82 ms | 224.35 µs | 16.52 ms | 16.76 ms | 3.5 MB | 981 B | 2.64 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 46.69 ms | 532.07 µs | 45.84 ms | 44.60 ms | 1.7 MB | 981 B | 2.56 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.53 ms | 17.40 µs | 1.51 ms | 1.71 ms | 1.9 MB | 981 B | 2.33 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 63.09 ms | 461.14 µs | 62.37 ms | 64.40 ms | 48.3 MB | 1.0 KB | 19.40 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.62 ms | 219.10 µs | 1.47 ms | 3.63 ms | 52.9 MB | 1.0 KB | 19.00 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.64 ms | 16.44 µs | 1.61 ms | 3.91 ms | 52.7 MB | 1.0 KB | 18.55 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 27.31 ms | 158.10 µs | 27.15 ms | 27.30 ms | 37.5 MB | 1.1 KB | 16.87 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 677.73 µs | 44.79 µs | 656.75 µs | 4.44 ms | 42.8 MB | 1.1 KB | 17.54 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Int` maths. Purpose isolates reversing a list of 16 integers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Lohk | Purpose | 78.58 ms | 218.22 µs | 78.12 ms | 78.11 ms | 3.0 MB | 585 B | 122.75 µs cold, 292 ns warm; 2.69 ms as a whole process | 688 B counted by Lohk; 280 B compiled |
| Luau (interpreter) | Purpose | 91.94 ms | 1.31 ms | 90.81 ms | 92.77 ms | 3.2 MB | 518 B | 2.90 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 52.29 ms | 225.67 µs | 51.80 ms | 53.25 ms | 1.6 MB | 518 B | 2.32 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.30 ms | 289.03 µs | 6.15 ms | 6.32 ms | 1.9 MB | 518 B | 2.30 ms as a whole process |  |
| Node `--jitless` | Purpose | 142.09 ms | 1.00 ms | 140.85 ms | 144.88 ms | 43.5 MB | 563 B | 18.44 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.67 ms | 44.72 µs | 3.62 ms | 4.45 ms | 49.3 MB | 563 B | 19.02 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.64 ms | 29.90 µs | 3.62 ms | 4.48 ms | 49.4 MB | 563 B | 19.07 ms as a whole process |  |
| Java `-Xint` | Purpose | 87.73 ms | 1.26 ms | 85.95 ms | 87.80 ms | 36.6 MB | 573 B | 16.76 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.46 ms | 64.72 µs | 3.42 ms | 5.78 ms | 40.1 MB | 573 B | 17.32 ms as a whole process |  |
| Lohk | Normal | 97.82 ms | 154.95 µs | 97.60 ms | 98.20 ms | 3.2 MB | 1.8 KB | 180.25 µs cold, 333 ns warm; 2.62 ms as a whole process | 984 B counted by Lohk; 664 B compiled |
| Luau (interpreter) | Normal | 213.20 ms | 2.06 ms | 207.43 ms | 213.31 ms | 3.3 MB | 1.7 KB | 2.94 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 147.82 ms | 380.87 µs | 147.12 ms | 145.89 ms | 1.7 MB | 1.7 KB | 2.35 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 48.46 ms | 192.88 µs | 48.08 ms | 49.01 ms | 2.0 MB | 1.7 KB | 2.42 ms as a whole process |  |
| Node `--jitless` | Normal | 158.05 ms | 655.26 µs | 157.45 ms | 160.26 ms | 45.3 MB | 1.7 KB | 19.29 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.03 ms | 90.93 µs | 13.85 ms | 15.36 ms | 52.0 MB | 1.7 KB | 18.91 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 14.27 ms | 112.16 µs | 14.07 ms | 15.79 ms | 52.2 MB | 1.7 KB | 18.43 ms as a whole process |  |
| Java `-Xint` | Normal | 128.27 ms | 1.00 ms | 126.84 ms | 129.29 ms | 49.4 MB | 1.7 KB | 16.65 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.58 ms | 177.47 µs | 12.24 ms | 20.47 ms | 80.5 MB | 1.7 KB | 17.42 ms as a whole process |  |
| Lohk | Ceil.source | 97.55 ms | 173.63 µs | 97.28 ms | 97.55 ms | 3.2 MB | 1.8 KB | 183.71 µs cold, 417 ns warm; 2.61 ms as a whole process | 984 B counted by Lohk; 664 B compiled; the Normal program stands in |
| Lohk | Ceil.machine | 98.50 ms | 98.37 µs | 98.36 ms | 98.13 ms | 3.2 MB | 1.8 KB | 178.38 µs cold, 250 ns warm; 2.67 ms as a whole process | 984 B counted by Lohk; 664 B compiled; the Normal program stands in |
| Lohk | Ceil.program | 102.22 ms | 111.84 µs | 102.07 ms | 102.14 ms | 2.8 MB | 1.8 KB | 154.58 µs cold, 208 ns warm; 2.66 ms as a whole process | 984 B counted by Lohk; 664 B compiled; the Normal program stands in |
| Lohk | Ceil.machine.program | 101.75 ms | 437.92 µs | 101.32 ms | 101.47 ms | 2.8 MB | 1.8 KB | 147.33 µs cold, 208 ns warm; 2.65 ms as a whole process | 984 B counted by Lohk; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 213.36 ms | 1.87 ms | 208.10 ms | 214.37 ms | 3.3 MB | 1.7 KB | 2.80 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 147.48 ms | 734.02 µs | 146.44 ms | 145.36 ms | 1.7 MB | 1.7 KB | 2.33 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 49.18 ms | 176.00 µs | 48.88 ms | 49.48 ms | 2.0 MB | 1.7 KB | 2.47 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 153.99 ms | 952.66 µs | 152.92 ms | 156.15 ms | 45.4 MB | 1.7 KB | 18.97 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.18 ms | 92.05 µs | 13.99 ms | 15.70 ms | 51.9 MB | 1.7 KB | 19.01 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.57 ms | 88.60 µs | 14.44 ms | 16.17 ms | 52.2 MB | 1.7 KB | 18.89 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 127.39 ms | 824.21 µs | 126.25 ms | 129.69 ms | 49.4 MB | 1.7 KB | 16.75 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.79 ms | 188.21 µs | 12.48 ms | 18.27 ms | 80.5 MB | 1.7 KB | 17.60 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Lohk | Purpose | 58.41 ms | 969.87 µs | 56.99 ms | 58.10 ms | 3.6 MB | 494 B | 129.25 µs cold, 542 ns warm; 2.53 ms as a whole process | 162.0 KB counted by Lohk; 328 B compiled |
| Luau (interpreter) | Purpose | 59.44 ms | 172.52 µs | 59.29 ms | 60.10 ms | 3.6 MB | 540 B | 2.87 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 29.47 ms | 93.85 µs | 29.30 ms | 29.09 ms | 1.9 MB | 540 B | 2.36 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 5.03 ms | 76.89 µs | 4.93 ms | 5.19 ms | 2.0 MB | 540 B | 2.41 ms as a whole process |  |
| Node `--jitless` | Purpose | 236.58 ms | 1.15 ms | 234.83 ms | 236.97 ms | 48.7 MB | 514 B | 18.79 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 79.27 ms | 20.51 ms | 63.05 ms | 88.42 ms | 52.5 MB | 514 B | 18.25 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 64.97 ms | 255.76 µs | 64.67 ms | 87.31 ms | 52.8 MB | 514 B | 18.67 ms as a whole process |  |
| Java `-Xint` | Purpose | 1932.15 ms | 5.43 ms | 1924.02 ms | 1933.45 ms | 51.8 MB | 588 B | 16.56 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 36.54 ms | 1.15 ms | 34.87 ms | 62.10 ms | 155.0 MB | 588 B | 17.24 ms as a whole process |  |
| Lohk | Normal | 24.64 ms | 110.40 µs | 24.45 ms | 24.78 ms | 4.3 MB | 512 B | 129.25 µs cold, 375 ns warm; 2.70 ms as a whole process | 625.5 KB counted by Lohk; 280 B compiled |
| Luau (interpreter) | Normal | 31.04 ms | 100.98 µs | 30.83 ms | 31.08 ms | 5.5 MB | 478 B | 2.74 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 31.94 ms | 768.90 µs | 30.03 ms | 30.75 ms | 2.8 MB | 478 B | 2.42 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.46 ms | 488.92 µs | 11.42 ms | 11.95 ms | 3.1 MB | 478 B | 2.33 ms as a whole process |  |
| Node `--jitless` | Normal | 52.09 ms | 286.31 µs | 51.71 ms | 56.97 ms | 56.6 MB | 477 B | 19.30 ms as a whole process |  |
| Node (JIT), from cold | Normal | 35.45 ms | 260.82 µs | 34.84 ms | 36.46 ms | 62.4 MB | 477 B | 19.51 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 35.30 ms | 306.05 µs | 35.10 ms | 35.64 ms | 88.2 MB | 477 B | 18.47 ms as a whole process |  |
| Java `-Xint` | Normal | 813.63 ms | 1.59 ms | 811.35 ms | 812.04 ms | 52.3 MB | 527 B | 16.50 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 14.82 ms | 172.69 µs | 14.57 ms | 32.03 ms | 157.7 MB | 527 B | 17.29 ms as a whole process |  |
| Lohk | Ceil.source | 24.70 ms | 142.41 µs | 24.43 ms | 24.37 ms | 4.3 MB | 512 B | 129.00 µs cold, 416 ns warm; 2.65 ms as a whole process | 625.5 KB counted by Lohk; 280 B compiled; the Normal program stands in |
| Lohk | Ceil.machine | 24.72 ms | 161.77 µs | 24.42 ms | 24.82 ms | 4.3 MB | 512 B | 128.83 µs cold, 334 ns warm; 2.64 ms as a whole process | 625.5 KB counted by Lohk; 280 B compiled; the Normal program stands in |
| Lohk | Ceil.program | 22.57 ms | 82.59 µs | 22.47 ms | 22.78 ms | 4.1 MB | 512 B | 121.58 µs cold, 250 ns warm; 2.47 ms as a whole process | 625.5 KB counted by Lohk; 280 B compiled; the Normal program stands in |
| Lohk | Ceil.machine.program | 22.65 ms | 192.19 µs | 22.23 ms | 22.87 ms | 4.1 MB | 512 B | 147.38 µs cold, 292 ns warm; 2.65 ms as a whole process | 625.5 KB counted by Lohk; 280 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 31.37 ms | 144.15 µs | 31.18 ms | 31.48 ms | 5.5 MB | 478 B | 2.76 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 31.43 ms | 394.97 µs | 30.69 ms | 30.19 ms | 2.8 MB | 478 B | 2.27 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.15 ms | 366.71 µs | 11.72 ms | 13.21 ms | 3.1 MB | 478 B | 2.43 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 50.90 ms | 219.21 µs | 50.53 ms | 52.95 ms | 56.7 MB | 477 B | 18.79 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 35.70 ms | 220.52 µs | 35.42 ms | 36.42 ms | 62.4 MB | 477 B | 18.67 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 35.49 ms | 192.39 µs | 35.24 ms | 35.76 ms | 88.1 MB | 477 B | 18.46 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 811.89 ms | 9.00 ms | 802.79 ms | 810.09 ms | 52.2 MB | 527 B | 16.67 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 14.66 ms | 175.41 µs | 14.47 ms | 31.96 ms | 157.6 MB | 527 B | 17.24 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Lohk | Purpose | 280.35 µs | 4.83 µs | 276.58 µs | 318.42 µs | 3.3 MB | 216 B | 94.50 µs cold, 417 ns warm; 2.48 ms as a whole process | 64.6 KB counted by Lohk; 96 B compiled |
| Luau (interpreter) | Purpose | 143.59 ms | 282.63 µs | 143.12 ms | 145.22 ms | 9.2 MB | 195 B | 2.76 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 33.05 ms | 105.17 µs | 32.84 ms | 31.28 ms | 3.2 MB | 195 B | 2.40 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 21.08 ms | 347.66 µs | 20.62 ms | 20.90 ms | 3.4 MB | 195 B | 2.36 ms as a whole process |  |
| Node `--jitless` | Purpose | 364.42 µs | 140.52 µs | 236.96 µs | 1.02 ms | 52.5 MB | 223 B | 18.67 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 219.25 µs | 150.92 µs | 90.46 µs | 880.08 µs | 57.8 MB | 223 B | 19.04 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 166.74 µs | 161.99 µs | 55.08 µs | 906.96 µs | 58.5 MB | 223 B | 18.58 ms as a whole process |  |
| Java `-Xint` | Purpose | 102.97 ms | 1.29 ms | 101.98 ms | 123.09 ms | 397.1 MB | 234 B | 16.59 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.33 ms | 235.45 µs | 26.10 ms | 49.62 ms | 1 GB | 234 B | 17.20 ms as a whole process |  |
| Lohk | Normal | 328.44 µs | 2.86 µs | 324.25 µs | 354.96 µs | 3.5 MB | 185 B | 122.29 µs cold, 417 ns warm; 2.54 ms as a whole process | 128.6 KB counted by Lohk; 80 B compiled |
| Luau (interpreter) | Normal | 161.22 ms | 275.46 µs | 160.77 ms | 162.82 ms | 11.6 MB | 138 B | 2.62 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 41.46 ms | 332.84 µs | 40.95 ms | 41.17 ms | 4.7 MB | 138 B | 2.39 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.39 ms | 157.24 µs | 19.28 ms | 19.47 ms | 4.8 MB | 138 B | 2.42 ms as a whole process |  |
| Node `--jitless` | Normal | 517.17 µs | 346.68 µs | 279.88 µs | 1.11 ms | 61.4 MB | 155 B | 18.57 ms as a whole process |  |
| Node (JIT), from cold | Normal | 483.67 µs | 468.76 µs | 124.42 µs | 1.09 ms | 65.2 MB | 155 B | 18.33 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 276.54 µs | 323.94 µs | 123.50 µs | 1.05 ms | 69.3 MB | 155 B | 18.55 ms as a whole process |  |
| Java `-Xint` | Normal | 114.62 ms | 622.00 µs | 114.05 ms | 136.95 ms | 397.2 MB | 169 B | 16.75 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 32.31 ms | 223.56 µs | 32.02 ms | 58.78 ms | 1 GB | 169 B | 17.28 ms as a whole process |  |
| Lohk | Ceil.source | 328.33 µs | 7.40 µs | 319.46 µs | 357.29 µs | 3.5 MB | 185 B | 101.38 µs cold, 416 ns warm; 2.58 ms as a whole process | 128.6 KB counted by Lohk; 80 B compiled; the Normal program stands in |
| Lohk | Ceil.machine | 356.86 µs | 6.61 µs | 349.62 µs | 389.50 µs | 3.5 MB | 185 B | 122.75 µs cold, 500 ns warm; 2.52 ms as a whole process | 128.6 KB counted by Lohk; 80 B compiled; the Normal program stands in |
| Lohk | Ceil.program | 294.94 µs | 2.94 µs | 291.29 µs | 314.29 µs | 3.1 MB | 185 B | 76.08 µs cold, 250 ns warm; 2.49 ms as a whole process | 128.6 KB counted by Lohk; 80 B compiled; the Normal program stands in |
| Lohk | Ceil.machine.program | 290.13 µs | 5.58 µs | 283.29 µs | 318.33 µs | 3.1 MB | 185 B | 96.71 µs cold, 333 ns warm; 2.49 ms as a whole process | 128.6 KB counted by Lohk; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 161.10 ms | 309.75 µs | 160.51 ms | 162.68 ms | 11.4 MB | 138 B | 2.81 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 42.89 ms | 441.26 µs | 42.13 ms | 41.38 ms | 4.6 MB | 138 B | 2.34 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.13 ms | 43.02 µs | 19.06 ms | 19.99 ms | 5.1 MB | 138 B | 2.40 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 493.52 µs | 334.88 µs | 266.50 µs | 1.11 ms | 61.4 MB | 155 B | 18.84 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 486.18 µs | 476.44 µs | 123.79 µs | 1.06 ms | 65.2 MB | 155 B | 19.27 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 280.05 µs | 324.78 µs | 124.79 µs | 1.05 ms | 69.4 MB | 155 B | 18.74 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 11.05 ms | 171.79 µs | 10.90 ms | 11.03 ms | 40.7 MB | 322 B | 16.67 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 109.41 µs | 67.70 µs | 80.04 µs | 1.48 ms | 52.0 MB | 322 B | 17.22 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Lohk | Purpose | 80.55 ms | 234.42 µs | 80.10 ms | 83.99 ms | 3.2 MB | 519 B | 123.38 µs cold, 250 ns warm; 2.48 ms as a whole process | 65.9 KB counted by Lohk; 216 B compiled |
| Luau (interpreter) | Purpose | 94.61 ms | 482.73 µs | 93.60 ms | 94.46 ms | 4.4 MB | 411 B | 2.71 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 117.54 ms | 1.36 ms | 114.26 ms | 117.88 ms | 2.3 MB | 411 B | 2.35 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 93.89 ms | 725.42 µs | 92.84 ms | 93.62 ms | 2.6 MB | 411 B | 2.37 ms as a whole process |  |
| Node `--jitless` | Purpose | 75.68 ms | 239.09 µs | 75.39 ms | 76.97 ms | 59.8 MB | 444 B | 18.83 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.42 ms | 295.57 µs | 10.11 ms | 12.90 ms | 65.7 MB | 444 B | 18.39 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.39 ms | 714.58 µs | 9.96 ms | 12.92 ms | 114.7 MB | 444 B | 18.96 ms as a whole process |  |
| Java `-Xint` | Purpose | 150.41 ms | 955.58 µs | 149.50 ms | 154.94 ms | 68.2 MB | 595 B | 16.65 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.15 ms | 165.06 µs | 10.01 ms | 15.18 ms | 399.8 MB | 595 B | 17.25 ms as a whole process |  |
| Lohk | Normal | 102.52 ms | 682.37 µs | 101.58 ms | 103.86 ms | 7.8 MB | 961 B | 155.04 µs cold, 291 ns warm; 2.63 ms as a whole process | 3.0 MB counted by Lohk; 608 B compiled |
| Luau (interpreter) | Normal | 127.58 ms | 821.54 µs | 126.32 ms | 127.39 ms | 26.7 MB | 799 B | 2.78 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 128.17 ms | 920.34 µs | 127.28 ms | 128.40 ms | 38.4 MB | 799 B | 2.42 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 80.41 ms | 840.36 µs | 78.71 ms | 79.16 ms | 41.7 MB | 799 B | 2.37 ms as a whole process |  |
| Node `--jitless` | Normal | 113.46 ms | 1.52 ms | 111.96 ms | 118.57 ms | 213.1 MB | 878 B | 18.94 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.23 ms | 883.06 µs | 13.39 ms | 17.11 ms | 129.4 MB | 878 B | 19.09 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.49 ms | 67.09 µs | 13.41 ms | 16.74 ms | 224.2 MB | 878 B | 18.91 ms as a whole process |  |
| Java `-Xint` | Normal | 161.34 ms | 563.82 µs | 160.92 ms | 163.95 ms | 85.0 MB | 1.0 KB | 16.74 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.79 ms | 334.98 µs | 9.50 ms | 17.29 ms | 516.3 MB | 1.0 KB | 17.46 ms as a whole process |  |
| Lohk | Ceil.source | 103.61 ms | 606.83 µs | 102.81 ms | 105.22 ms | 7.8 MB | 961 B | 155.67 µs cold, 250 ns warm; 2.62 ms as a whole process | 3.0 MB counted by Lohk; 608 B compiled; the Normal program stands in |
| Lohk | Ceil.machine | 98.29 ms | 713.53 µs | 97.25 ms | 98.37 ms | 7.8 MB | 961 B | 181.21 µs cold, 250 ns warm; 2.55 ms as a whole process | 3.0 MB counted by Lohk; 608 B compiled; the Normal program stands in |
| Lohk | Ceil.program | 91.41 ms | 257.23 µs | 91.01 ms | 92.08 ms | 7.5 MB | 961 B | 158.17 µs cold, 208 ns warm; 2.57 ms as a whole process | 3.0 MB counted by Lohk; 608 B compiled; the Normal program stands in |
| Lohk | Ceil.machine.program | 92.07 ms | 309.57 µs | 91.56 ms | 92.76 ms | 7.5 MB | 961 B | 158.92 µs cold, 208 ns warm; 2.62 ms as a whole process | 3.0 MB counted by Lohk; 608 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 127.10 ms | 514.44 µs | 126.50 ms | 126.91 ms | 26.9 MB | 799 B | 2.76 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 129.16 ms | 1.48 ms | 126.81 ms | 127.80 ms | 41.2 MB | 799 B | 2.45 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 81.27 ms | 1.07 ms | 79.88 ms | 80.88 ms | 43.0 MB | 799 B | 2.36 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 116.19 ms | 1.70 ms | 114.80 ms | 118.07 ms | 213.1 MB | 878 B | 18.71 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.23 ms | 877.86 µs | 13.36 ms | 16.92 ms | 129.6 MB | 878 B | 19.05 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.48 ms | 74.66 µs | 13.36 ms | 16.91 ms | 223.8 MB | 878 B | 18.94 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 160.18 ms | 692.07 µs | 158.82 ms | 163.56 ms | 85.1 MB | 1.0 KB | 16.62 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.71 ms | 271.01 µs | 9.51 ms | 16.99 ms | 516.3 MB | 1.0 KB | 17.19 ms as a whole process | the Normal program stands in |

## The pandemic simulator (D184), Normal, with no goal

Tests: records, `match`, lists of lists, a door, random numbers and small `BinRat` maths, together, as a game's scripts mix them. A town of 10,000 people, made from a seed, lives through 200 days of each of three germs. Each day people move on a 100 by 100 grid, the infected may pass the germ to people in their own and the eight cells around, at odds from its catchiness and the other person's immune system; the sick recover or get worse by their health, and may die by its deadliness, their health and their age; and immunity fades. The random numbers are the script's own, the same generator in both languages (Park and Miller's), so every engine plays the same epidemics. The answer is each day's count of healthy, infected, recovered and dead, all 600 days checked. D184 sets no goal: Luau's interpreter is the yardstick, and the rows are shown for reference. The Luau program runs on LuaJIT as it is; there's no JavaScript or Java version.

The germs, handed over by the host, through a door for Lohk and by the driver for Luau:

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
| Lohk | Normal | 1060.73 ms | 993.25 µs | 1058.84 ms | 1032.06 ms | 7.1 MB | 5.8 KB | 409.25 µs cold, 1.08 µs warm; 2.87 ms as a whole process | 2.3 MB counted by Lohk; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1267.11 ms | 3.01 ms | 1262.34 ms | 1277.72 ms | 22.3 MB | 5.0 KB | 2.92 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1457.14 ms | 20.72 ms | 1422.71 ms | 1397.43 ms | 13.5 MB | 5.0 KB | 2.53 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 551.19 ms | 9.47 ms | 539.65 ms | 554.25 ms | 19.2 MB | 5.0 KB | 2.30 ms as a whole process |  |

Lohk takes 84% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Lohk reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.lohkc` for Lohk and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Lohk frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Lohk | Purpose | 69.00 µs (±11.76 µs, least 60.29 µs) | 20.68 µs (±5.39 µs, least 14.67 µs) | 7.58 µs (±4.83 µs, least 5.54 µs) | 17 ns (±0 ns, least 17 ns) | 41 ns (±0 ns, least 40 ns) | 512 B | 4.6 MB | counted by Lohk |
| Luau (interpreter) | Purpose | 12.12 µs (±667 ns, least 11.12 µs) | 19.06 µs (±1.07 µs, least 17.54 µs) | ? | 39 ns (±1 ns, least 38 ns) | 14 ns (±0 ns, least 14 ns) | 2.0 KB | 3.4 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 3.80 µs (±422 ns, least 3.00 µs) | 7.70 µs (±1.25 µs, least 5.00 µs) | 1.30 µs (±483 ns, least 1.00 µs) | 22 ns (±1 ns, least 20 ns) | 14 ns (±1 ns, least 13 ns) | 1.2 KB | 1.6 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.30 µs (±483 ns, least 3.00 µs) | 6.70 µs (±1.89 µs, least 4.00 µs) | 800 ns (±632 ns, least 0 ns) | 13 ns (±0 ns, least 13 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| Node `--jitless` | Purpose | 35.13 µs (±5.07 µs, least 20.83 µs) | 38.34 µs (±2.82 µs, least 36.08 µs) | ? | 58 ns (±3 ns, least 56 ns) | 30 ns (±1 ns, least 29 ns) | 0 B | 45.7 MB | the engine's own heap |
| Node (JIT) | Purpose | 29.50 µs (±7.85 µs, least 18.54 µs) | 37.39 µs (±1.64 µs, least 36.12 µs) | ? | 9 ns (±0 ns, least 9 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.0 MB | the engine's own heap |
| Lohk | Normal | 5.07 µs (±66 ns, least 4.97 µs) | 168 ns (±5 ns, least 161 ns) | 553 ns (±10 ns, least 539 ns) | 19 ns (±0 ns, least 19 ns) | 42 ns (±0 ns, least 41 ns) | 512 B | 10.0 MB | counted by Lohk |
| Luau (interpreter) | Normal | 5.40 µs (±230 ns, least 5.20 µs) | 201 ns (±12 ns, least 188 ns) | ? | 40 ns (±1 ns, least 39 ns) | 17 ns (±0 ns, least 17 ns) | 2.0 KB | 6.1 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.80 µs (±29 ns, least 1.75 µs) | 180 ns (±8 ns, least 171 ns) | 285 ns (±8 ns, least 272 ns) | 28 ns (±1 ns, least 27 ns) | 16 ns (±3 ns, least 13 ns) | 1.0 KB | 4.9 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.84 µs (±39 ns, least 1.78 µs) | 363 ns (±37 ns, least 340 ns) | 444 ns (±113 ns, least 239 ns) | 93 ns (±2 ns, least 90 ns) | 109 ns (±13 ns, least 100 ns) | 1.0 KB | 5.7 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.13 µs (±17 ns, least 1.10 µs) | 669 ns (±18 ns, least 640 ns) | ? | 51 ns (±1 ns, least 50 ns) | 24 ns (±0 ns, least 23 ns) | 643 B | 48.6 MB | the engine's own heap |
| Node (JIT) | Normal | 1.11 µs (±30 ns, least 1.08 µs) | 658 ns (±15 ns, least 635 ns) | ? | 22 ns (±0 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 55.9 MB | the engine's own heap |
| Lohk | Ceil.source | 5.02 µs (±66 ns, least 4.94 µs) | 168 ns (±4 ns, least 162 ns) | 558 ns (±12 ns, least 543 ns) | 19 ns (±0 ns, least 19 ns) | 41 ns (±1 ns, least 41 ns) | 512 B | 10.1 MB | counted by Lohk; the Normal program stands in |
| Lohk | Ceil.machine | 5.04 µs (±68 ns, least 4.93 µs) | 171 ns (±9 ns, least 153 ns) | 541 ns (±10 ns, least 528 ns) | 19 ns (±0 ns, least 19 ns) | 42 ns (±0 ns, least 41 ns) | 512 B | 10.1 MB | counted by Lohk; the Normal program stands in |
| Lohk | Ceil.program | 4.34 µs (±68 ns, least 4.22 µs) | 160 ns (±7 ns, least 152 ns) | 493 ns (±9 ns, least 480 ns) | 18 ns (±0 ns, least 17 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 9.7 MB | counted by Lohk; the Normal program stands in |
| Lohk | Ceil.machine.program | 4.33 µs (±44 ns, least 4.26 µs) | 163 ns (±5 ns, least 156 ns) | 484 ns (±9 ns, least 471 ns) | 17 ns (±1 ns, least 17 ns) | 39 ns (±0 ns, least 38 ns) | 512 B | 9.7 MB | counted by Lohk; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 5.28 µs (±80 ns, least 5.18 µs) | 198 ns (±6 ns, least 187 ns) | ? | 39 ns (±1 ns, least 38 ns) | 17 ns (±0 ns, least 17 ns) | 2.0 KB | 6.1 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.78 µs (±11 ns, least 1.76 µs) | 179 ns (±5 ns, least 172 ns) | 286 ns (±10 ns, least 272 ns) | 27 ns (±1 ns, least 26 ns) | 16 ns (±3 ns, least 13 ns) | 1.0 KB | 4.9 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.81 µs (±23 ns, least 1.76 µs) | 362 ns (±15 ns, least 348 ns) | 454 ns (±108 ns, least 248 ns) | 93 ns (±1 ns, least 91 ns) | 107 ns (±14 ns, least 100 ns) | 1.0 KB | 5.7 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.15 µs (±31 ns, least 1.10 µs) | 671 ns (±22 ns, least 648 ns) | ? | 50 ns (±1 ns, least 48 ns) | 24 ns (±1 ns, least 23 ns) | 643 B | 48.7 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.13 µs (±19 ns, least 1.11 µs) | 674 ns (±14 ns, least 644 ns) | ? | 22 ns (±0 ns, least 22 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 55.8 MB | the engine's own heap; the Normal program stands in |

## What Lohk's checks cost (Purpose)

D58 asks for the cost of Lohk's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-BinRat-check |
|---|---|---|
| `fib(32)`, recursive | 31.56 ms | 29.95 ms (-5.1%) |
| n-body, 100,000 steps | 52.13 ms | 49.20 ms (-5.6%) |
| spectral-norm, size 200 | 15.15 ms | 14.77 ms (-2.5%) |
| fannkuch-redux, 9 | 99.05 ms | 101.64 ms (+2.6%) |
| word count, 500,000 words | 24.20 ms | 24.41 ms (+0.9%) |
| text building, 20,000 joins | 331.03 µs | 326.84 µs (-1.3%) |
| binary-trees, depth 14 | 103.02 ms | 103.61 ms (+0.6%) |

## The big number types, one operation at a time (Purpose)

The fixed set of the big-number speed job: each type's operations on numbers of each size, over and over, with the same programs in Lohk (`bench/programs/bignum.TYPE.lohk`), in Python (`bignum.TYPE.py`, with `int`, or `decimal` set to decimal128's rules for `Decimal`) and, for `Int`, in `gmpy2` for reference. Sizes are in digits; a `Decimal` holds 34 before it grows. Python is the bar; `gmpy2` has no target.

| Type | Operation | Digits | Lohk mean | Lohk least | Python mean | Python least | `gmpy2` mean | Lohk's share of Python's time |
|---|---|---|---|---|---|---|---|---|
| `Int` | adding | 18 | 7.26 ms | 6.74 ms | 46.18 ms | 45.79 ms | 59.83 ms | 16% |
| `Int` | adding | 300 | 73.46 ms | 73.38 ms | 54.35 ms | 54.20 ms | 35.28 ms | 135% |
| `Int` | adding | 3000 | 76.95 ms | 76.88 ms | 92.40 ms | 92.18 ms | 20.90 ms | 83% |
| `Int` | multiplying | 18 | 69.51 ms | 69.26 ms | 83.22 ms | 83.01 ms | 74.95 ms | 84% |
| `Int` | multiplying | 300 | 85.89 ms | 85.25 ms | 90.07 ms | 89.45 ms | 12.85 ms | 95% |
| `Int` | multiplying | 3000 | 52.75 ms | 52.59 ms | 54.00 ms | 53.87 ms | 5.42 ms | 98% |
| `Int` | dividing | 18 | 115.51 ms | 115.06 ms | 150.51 ms | 149.87 ms | 101.81 ms | 77% |
| `Int` | dividing | 300 | 156.68 ms | 156.28 ms | 196.39 ms | 195.98 ms | 32.21 ms | 80% |
| `Int` | dividing | 3000 | 127.94 ms | 127.61 ms | 130.60 ms | 130.32 ms | 12.00 ms | 98% |
| `Int` | powers | 18 | 22.33 ms | 21.61 ms | 154.42 ms | 153.44 ms | 177.00 ms | 14% |
| `Int` | powers | 300 | 38.48 ms | 38.30 ms | 39.91 ms | 39.31 ms | 13.26 ms | 96% |
| `Int` | powers | 3000 | 21.01 ms | 20.96 ms | 16.87 ms | 16.76 ms | 2.28 ms | 124% |
| `Int` | showing as text | 18 | 137.99 ms | 137.32 ms | 155.34 ms | 154.17 ms | 204.51 ms | 89% |
| `Int` | showing as text | 300 | 123.21 ms | 122.33 ms | 114.91 ms | 114.44 ms | 69.67 ms | 107% |
| `Int` | showing as text | 3000 | 79.36 ms | 79.13 ms | 127.63 ms | 127.47 ms | 15.49 ms | 62% |
| `Decimal` | adding | 6 | 35.82 ms | 35.56 ms | 66.44 ms | 65.06 ms | – | 54% |
| `Decimal` | adding | 34 | 36.38 ms | 36.30 ms | 64.91 ms | 64.21 ms | – | 56% |
| `Decimal` | multiplying | 6 | 19.97 ms | 19.87 ms | 46.97 ms | 42.19 ms | – | 43% |
| `Decimal` | multiplying | 34 | 34.49 ms | 34.12 ms | 50.68 ms | 49.65 ms | – | 68% |
| `Decimal` | dividing | 6 | 52.13 ms | 51.81 ms | 56.95 ms | 56.45 ms | – | 92% |
| `Decimal` | dividing | 34 | 61.20 ms | 60.67 ms | 115.96 ms | 114.73 ms | – | 53% |
| `Decimal` | powers | 6 | 66.47 ms | 66.13 ms | 105.28 ms | 104.04 ms | – | 63% |
| `Decimal` | powers | 34 | 179.86 ms | 179.62 ms | 184.32 ms | 184.01 ms | – | 98% |
| `Decimal` | showing as text | 6 | 37.58 ms | 37.34 ms | 42.18 ms | 41.28 ms | – | 89% |
| `Decimal` | showing as text | 34 | 65.96 ms | 65.39 ms | 69.70 ms | 69.48 ms | – | 95% |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `Int`, and `decimal` for `Decimal` (set to decimal128's rules, with `int` once it grows past them). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `Int` programs only. The `BinRat` row shows what exactness costs.

| Program | Lohk mean | Lohk deviation | Lohk least | Lohk peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `Int`: 3000 factorial, 9,131 digits | 1.34 ms | 10.25 µs | 1.34 ms | 3.6 MB | 1.59 ms | 1.58 ms | 306.05 µs |
| `Int`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.42 ms | 15.90 µs | 1.40 ms | 3.6 MB | 1.53 ms | 1.50 ms | 1.10 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 69.70 ms | 328.65 µs | 69.29 ms | 3.1 MB | 164.05 ms | 163.64 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 57.03 ms | 531.44 µs | 56.18 ms | 3.1 MB | 81.85 ms | 81.37 ms | – |
| `Decimal`: 40,000 years of 5% interest, growing to 850 digits | 4.40 ms | 32.01 µs | 4.37 ms | 3.4 MB | 10.89 ms | 10.88 ms | – |
| the money sums in `BinRat`s, as a yardstick | 9.19 ms | 110.80 µs | 9.10 ms | 2.9 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two integers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Lohk's door is written in C, through Lohk's C API (`crates/lohk-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Lohk's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Lohk | C | 11 ns | |
| Lohk | Rust | 7 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
