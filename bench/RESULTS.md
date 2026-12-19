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
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 2.99 2.89 2.59 }` before, `{ 1.96 2.27 2.41 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 33.40 ms | 70.89 ms | **met**: Wax takes 47% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 53.91 ms | 69.09 ms | **met**: Wax takes 78% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 18.08 ms | 27.39 ms | **met**: Wax takes 66% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 100.53 ms | 209.71 ms | **met**: Wax takes 48% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 27.63 ms | 30.51 ms | **met**: Wax takes 91% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 345.52 µs | 163.52 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 105.75 ms | 161.70 ms | **met**: Wax takes 65% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.33 ms | 3.54 ms | **met**: Wax takes 66% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 22 ns | 33 ns | **met**: Wax takes 64% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 180 ns | 187 ns | **met**: Wax takes 96% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.73 µs | 4.82 µs | **met**: Wax takes 98% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 33.40 ms | 33.68 ms | **met**: Wax takes 99% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 53.91 ms | 72.47 ms | **met**: Wax takes 74% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 18.08 ms | 43.81 ms | **met**: Wax takes 41% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 100.53 ms | 147.41 ms | **met**: Wax takes 68% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 27.63 ms | 31.29 ms | **met**: Wax takes 88% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 345.52 µs | 42.57 ms | **met**: Wax takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 105.75 ms | 128.59 ms | **met**: Wax takes 82% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.33 ms | 2.89 ms | **met**: Wax takes 81% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 22 ns | 27 ns | **met**: Wax takes 79% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 180 ns | 182 ns | **met**: Wax takes 99% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.73 µs | 1.77 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 540 ns | 282 ns | **met**: Wax takes 192% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 142 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 39.45 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 11 ns | a Rust door: 9 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.3× a Rust door's time |
| D155. Faster than Python's built-ins | `HugeInt`: 3000 factorial, 9,131 digits | 1.32 ms | 1.58 ms | **met**: Wax takes 84% of its time |
| D155. Faster than Python's built-ins | `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.37 ms | 1.52 ms | **met**: Wax takes 91% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 117.82 ms | 164.11 ms | **met**: Wax takes 72% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 66.16 ms | 91.42 ms | **met**: Wax takes 72% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 405.55 µs | 912.96 µs | **met**: Wax takes 44% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | 81.00 ms | 165.46 ms | **met**: Wax takes 49% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 33.40 ms | 96.94 ms | **met**: Wax takes 34% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 53.91 ms | 175.84 ms | **met**: Wax takes 31% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 27.63 ms | 50.75 ms | **met**: Wax takes 54% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 345.52 µs | 543.47 µs | **met**: Wax takes 64% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 22 ns | host call 41 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |
| 4. A 10,000-line script loads in under 100 ms | a generated script of 9996 lines | 6.15 ms best of 10 | 100 ms | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 33.40 ms | 89.15 ms | 70.89 ms | 37% |
| n-body, 100,000 steps | 53.91 ms | 61.90 ms | 69.09 ms | 87% |
| spectral-norm, size 200 | 18.08 ms | 26.43 ms | 27.39 ms | 68% |
| fannkuch-redux, 9 | 100.53 ms | 125.68 ms | 209.71 ms | 80% |
| word count, 500,000 words | 27.63 ms | 813.82 ms | 30.51 ms | 3.4% |
| text building, 20,000 joins | 345.52 µs | 116.28 ms | 163.52 ms | 0.3% |
| binary-trees, depth 14 | 105.75 ms | 160.88 ms | 161.70 ms | 66% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 89.31 ms | 996.70 µs | 87.98 ms | 111.15 ms | 3.0 MB | 375 B | 1.21 ms cold, 1.04 µs warm; 2.54 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 199.28 ms | 1.17 ms | 197.23 ms | 202.00 ms | 4.6 MB | 339 B | 5.13 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 91.29 ms | 1.94 ms | 89.07 ms | 90.06 ms | 1.7 MB | 339 B | 2.36 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 44.62 ms | 351.64 µs | 44.23 ms | 45.97 ms | 2.0 MB | 339 B | 2.46 ms as a whole process |  |
| Node `--jitless` | Purpose | 332.41 ms | 2.29 ms | 329.93 ms | 331.83 ms | 43.4 MB | 362 B | 18.81 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 125.70 ms | 657.76 µs | 125.08 ms | 129.47 ms | 49.4 MB | 362 B | 19.21 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 139.83 ms | 12.22 ms | 127.50 ms | 125.09 ms | 49.2 MB | 362 B | 20.12 ms as a whole process |  |
| Java `-Xint` | Purpose | 205.28 ms | 3.41 ms | 199.45 ms | 214.95 ms | 37.8 MB | 373 B | 19.07 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 43.30 ms | 230.04 µs | 42.99 ms | 47.28 ms | 41.1 MB | 373 B | 17.55 ms as a whole process |  |
| Wax | Normal | 33.40 ms | 356.96 µs | 33.00 ms | 32.66 ms | 2.9 MB | 163 B | 97.50 µs cold, 292 ns warm; 2.54 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 70.89 ms | 345.22 µs | 70.31 ms | 72.17 ms | 4.6 MB | 143 B | 4.65 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 33.68 ms | 442.47 µs | 33.11 ms | 33.34 ms | 1.7 MB | 143 B | 2.47 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.10 ms | 24.83 µs | 7.06 ms | 7.34 ms | 2.0 MB | 143 B | 2.53 ms as a whole process |  |
| Node `--jitless` | Normal | 96.94 ms | 211.50 µs | 96.61 ms | 97.24 ms | 43.4 MB | 137 B | 19.49 ms as a whole process |  |
| Node (JIT), from cold | Normal | 9.87 ms | 870.56 µs | 9.32 ms | 9.80 ms | 48.6 MB | 137 B | 19.72 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 9.60 ms | 119.23 µs | 9.50 ms | 10.80 ms | 48.7 MB | 137 B | 19.92 ms as a whole process |  |
| Java `-Xint` | Normal | 89.15 ms | 792.06 µs | 87.88 ms | 90.65 ms | 37.7 MB | 153 B | 17.44 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 2.93 ms | 48.21 µs | 2.88 ms | 3.21 ms | 41.0 MB | 153 B | 18.50 ms as a whole process |  |
| Wax | Ceil.source | 33.51 ms | 2.42 ms | 31.30 ms | 33.18 ms | 2.9 MB | 163 B | 100.00 µs cold, 208 ns warm; 2.75 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 30.21 ms | 1.04 ms | 28.63 ms | 45.75 ms | 2.9 MB | 163 B | 1.02 ms cold, 834 ns warm; 2.56 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 32.01 ms | 3.18 ms | 29.51 ms | 43.24 ms | 2.4 MB | 163 B | 648.88 µs cold, 375 ns warm; 2.51 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 32.67 ms | 4.86 ms | 30.17 ms | 57.61 ms | 2.5 MB | 163 B | 867.04 µs cold, 667 ns warm; 3.14 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 70.31 ms | 765.65 µs | 69.62 ms | 71.40 ms | 4.6 MB | 143 B | 5.04 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.60 ms | 96.06 µs | 33.44 ms | 33.84 ms | 1.7 MB | 143 B | 2.26 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.27 ms | 53.73 µs | 7.20 ms | 7.54 ms | 2.0 MB | 143 B | 2.45 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 94.82 ms | 986.87 µs | 92.63 ms | 93.57 ms | 43.4 MB | 137 B | 18.35 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 9.87 ms | 705.53 µs | 9.35 ms | 11.39 ms | 48.6 MB | 137 B | 18.33 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 9.43 ms | 132.12 µs | 9.30 ms | 11.41 ms | 48.7 MB | 137 B | 18.51 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 90.80 ms | 4.65 ms | 88.11 ms | 86.87 ms | 37.6 MB | 153 B | 16.70 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.97 ms | 42.37 µs | 2.92 ms | 3.25 ms | 41.1 MB | 153 B | 17.36 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 50.57 ms | 1.19 ms | 48.51 ms | 54.12 ms | 2.9 MB | 539 B | 159.79 µs cold, 250 ns warm; 2.61 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 91.19 ms | 384.30 µs | 90.76 ms | 90.57 ms | 4.6 MB | 433 B | 5.00 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 76.50 ms | 528.68 µs | 76.04 ms | 76.45 ms | 1.7 MB | 433 B | 2.46 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.73 ms | 38.10 µs | 6.68 ms | 6.74 ms | 1.9 MB | 433 B | 2.35 ms as a whole process |  |
| Node `--jitless` | Purpose | 240.22 ms | 818.29 µs | 239.32 ms | 242.28 ms | 46.5 MB | 460 B | 18.97 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 18.85 ms | 109.84 µs | 18.67 ms | 19.18 ms | 50.5 MB | 460 B | 18.32 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 18.93 ms | 199.30 µs | 18.61 ms | 19.20 ms | 50.3 MB | 460 B | 18.88 ms as a whole process |  |
| Java `-Xint` | Purpose | 96.61 ms | 1.26 ms | 94.90 ms | 97.25 ms | 37.7 MB | 522 B | 18.28 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 6.16 ms | 88.57 µs | 6.04 ms | 16.32 ms | 41.3 MB | 522 B | 18.67 ms as a whole process |  |
| Wax | Normal | 53.91 ms | 370.06 µs | 53.40 ms | 56.01 ms | 3.6 MB | 3.5 KB | 325.38 µs cold, 291 ns warm; 2.83 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 69.09 ms | 243.38 µs | 68.82 ms | 70.17 ms | 4.6 MB | 3.0 KB | 5.08 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 72.47 ms | 587.69 µs | 71.36 ms | 70.88 ms | 1.7 MB | 3.0 KB | 2.43 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.21 ms | 40.97 µs | 5.15 ms | 5.33 ms | 2.0 MB | 3.0 KB | 2.57 ms as a whole process |  |
| Node `--jitless` | Normal | 175.84 ms | 3.90 ms | 171.22 ms | 181.69 ms | 48.2 MB | 3.1 KB | 19.26 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.86 ms | 27.92 µs | 3.83 ms | 6.07 ms | 52.1 MB | 3.1 KB | 18.67 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.85 ms | 21.02 µs | 3.83 ms | 5.70 ms | 51.8 MB | 3.1 KB | 19.09 ms as a whole process |  |
| Java `-Xint` | Normal | 61.90 ms | 1.93 ms | 60.30 ms | 60.72 ms | 37.7 MB | 3.4 KB | 16.96 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.48 ms | 58.09 µs | 3.43 ms | 8.84 ms | 43.0 MB | 3.4 KB | 17.17 ms as a whole process |  |
| Wax | Ceil.source | 47.62 ms | 356.63 µs | 47.16 ms | 50.94 ms | 3.5 MB | 3.5 KB | 299.08 µs cold, 291 ns warm; 2.75 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 49.64 ms | 484.98 µs | 49.12 ms | 50.90 ms | 3.5 MB | 3.5 KB | 354.00 µs cold, 417 ns warm; 2.79 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 42.51 ms | 311.62 µs | 42.08 ms | 43.24 ms | 3.0 MB | 3.5 KB | 327.17 µs cold, 208 ns warm; 2.76 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 42.21 ms | 222.55 µs | 41.92 ms | 43.43 ms | 3.1 MB | 3.5 KB | 337.88 µs cold, 209 ns warm; 2.84 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 69.62 ms | 408.41 µs | 69.14 ms | 70.16 ms | 4.6 MB | 3.0 KB | 5.06 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 72.59 ms | 437.77 µs | 72.00 ms | 71.98 ms | 1.7 MB | 3.0 KB | 2.39 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.24 ms | 37.14 µs | 5.19 ms | 5.38 ms | 2.0 MB | 3.0 KB | 2.40 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 173.64 ms | 4.00 ms | 168.87 ms | 217.40 ms | 48.2 MB | 3.1 KB | 18.71 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.86 ms | 37.06 µs | 3.82 ms | 5.63 ms | 52.1 MB | 3.1 KB | 18.16 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.83 ms | 14.44 µs | 3.82 ms | 5.69 ms | 52.1 MB | 3.1 KB | 19.05 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 60.47 ms | 168.96 µs | 60.20 ms | 61.74 ms | 37.7 MB | 3.4 KB | 16.48 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.49 ms | 73.37 µs | 3.40 ms | 7.62 ms | 42.9 MB | 3.4 KB | 17.05 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 13.93 ms | 26.53 µs | 13.88 ms | 13.94 ms | 3.0 MB | 400 B | 116.38 µs cold, 208 ns warm; 2.63 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 45.04 ms | 261.52 µs | 44.67 ms | 44.76 ms | 4.6 MB | 366 B | 5.12 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 83.50 ms | 13.23 ms | 77.77 ms | 77.90 ms | 1.8 MB | 366 B | 2.73 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 24.18 ms | 156.43 µs | 23.90 ms | 24.46 ms | 2.0 MB | 366 B | 2.60 ms as a whole process |  |
| Node `--jitless` | Purpose | 374.43 ms | 17.87 ms | 360.11 ms | 396.44 ms | 48.7 MB | 398 B | 18.54 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 34.41 ms | 36.94 ms | 15.53 ms | 21.33 ms | 52.8 MB | 398 B | 18.41 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 14.29 ms | 51.40 µs | 14.24 ms | 21.28 ms | 55.3 MB | 398 B | 18.42 ms as a whole process |  |
| Java `-Xint` | Purpose | 77.02 ms | 1.34 ms | 74.48 ms | 75.39 ms | 37.9 MB | 426 B | 17.09 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.77 ms | 130.68 µs | 9.53 ms | 12.34 ms | 41.6 MB | 426 B | 17.96 ms as a whole process |  |
| Wax | Normal | 18.08 ms | 375.24 µs | 17.51 ms | 17.88 ms | 3.2 MB | 1.2 KB | 181.00 µs cold, 250 ns warm; 2.59 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 27.39 ms | 548.18 µs | 26.63 ms | 26.88 ms | 4.6 MB | 981 B | 4.90 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 43.81 ms | 473.68 µs | 43.18 ms | 44.26 ms | 1.8 MB | 981 B | 2.41 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.53 ms | 16.94 µs | 1.51 ms | 1.67 ms | 2.0 MB | 981 B | 2.45 ms as a whole process |  |
| Node `--jitless` | Normal | 63.02 ms | 393.53 µs | 62.39 ms | 62.79 ms | 48.4 MB | 1.0 KB | 19.05 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.59 ms | 166.19 µs | 1.45 ms | 3.67 ms | 52.6 MB | 1.0 KB | 19.35 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.61 ms | 12.42 µs | 1.60 ms | 3.66 ms | 52.9 MB | 1.0 KB | 18.88 ms as a whole process |  |
| Java `-Xint` | Normal | 26.43 ms | 422.89 µs | 25.92 ms | 26.70 ms | 38.6 MB | 1.1 KB | 16.72 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 675.06 µs | 47.05 µs | 653.38 µs | 4.44 ms | 44.0 MB | 1.1 KB | 17.40 ms as a whole process |  |
| Wax | Ceil.source | 18.21 ms | 511.97 µs | 17.43 ms | 17.92 ms | 3.2 MB | 1.2 KB | 180.62 µs cold, 250 ns warm; 2.54 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 18.31 ms | 488.09 µs | 17.54 ms | 18.04 ms | 3.2 MB | 1.2 KB | 178.46 µs cold, 250 ns warm; 2.58 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 19.07 ms | 111.41 µs | 18.92 ms | 20.51 ms | 2.8 MB | 1.2 KB | 146.67 µs cold, 208 ns warm; 2.58 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 19.20 ms | 241.74 µs | 18.96 ms | 19.12 ms | 2.9 MB | 1.2 KB | 143.58 µs cold, 166 ns warm; 2.60 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 27.24 ms | 520.48 µs | 26.44 ms | 27.52 ms | 4.6 MB | 981 B | 4.97 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 46.42 ms | 980.44 µs | 45.21 ms | 46.12 ms | 1.8 MB | 981 B | 2.47 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.54 ms | 34.57 µs | 1.51 ms | 1.69 ms | 2.0 MB | 981 B | 2.24 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 65.14 ms | 4.03 ms | 61.84 ms | 64.82 ms | 48.5 MB | 1.0 KB | 18.51 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.63 ms | 206.05 µs | 1.49 ms | 3.58 ms | 52.9 MB | 1.0 KB | 18.13 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.72 ms | 127.02 µs | 1.62 ms | 3.29 ms | 52.9 MB | 1.0 KB | 19.49 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 26.78 ms | 562.53 µs | 26.19 ms | 27.29 ms | 38.5 MB | 1.1 KB | 17.04 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 684.43 µs | 61.34 µs | 653.33 µs | 4.43 ms | 44.1 MB | 1.1 KB | 17.46 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Int` maths. Purpose isolates reversing a list of 16 integers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 76.20 ms | 275.97 µs | 75.72 ms | 76.99 ms | 3.0 MB | 602 B | 125.58 µs cold, 291 ns warm; 2.66 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 89.04 ms | 1.12 ms | 87.76 ms | 91.37 ms | 4.6 MB | 518 B | 5.06 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 53.06 ms | 769.97 µs | 51.10 ms | 53.11 ms | 1.7 MB | 518 B | 2.32 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.42 ms | 361.21 µs | 6.14 ms | 6.22 ms | 2.0 MB | 518 B | 2.46 ms as a whole process |  |
| Node `--jitless` | Purpose | 146.86 ms | 767.65 µs | 145.98 ms | 147.90 ms | 43.5 MB | 563 B | 20.47 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.69 ms | 40.07 µs | 3.64 ms | 4.91 ms | 49.3 MB | 563 B | 19.60 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.70 ms | 72.04 µs | 3.62 ms | 4.51 ms | 49.5 MB | 563 B | 19.94 ms as a whole process |  |
| Java `-Xint` | Purpose | 86.03 ms | 1.22 ms | 84.04 ms | 88.94 ms | 37.6 MB | 573 B | 16.99 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.47 ms | 107.29 µs | 3.20 ms | 5.85 ms | 41.1 MB | 573 B | 19.01 ms as a whole process |  |
| Wax | Normal | 100.53 ms | 873.99 µs | 99.33 ms | 99.76 ms | 3.2 MB | 1.8 KB | 175.17 µs cold, 292 ns warm; 2.64 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 209.71 ms | 1.71 ms | 205.54 ms | 213.23 ms | 4.6 MB | 1.7 KB | 5.32 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 147.41 ms | 1.35 ms | 146.41 ms | 147.74 ms | 1.8 MB | 1.7 KB | 2.43 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 48.95 ms | 303.55 µs | 48.20 ms | 49.38 ms | 2.1 MB | 1.7 KB | 2.33 ms as a whole process |  |
| Node `--jitless` | Normal | 182.20 ms | 22.94 ms | 157.62 ms | 164.34 ms | 45.5 MB | 1.7 KB | 19.92 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.75 ms | 53.57 µs | 14.70 ms | 16.17 ms | 51.9 MB | 1.7 KB | 18.82 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 14.29 ms | 366.12 µs | 13.97 ms | 15.61 ms | 52.2 MB | 1.7 KB | 19.05 ms as a whole process |  |
| Java `-Xint` | Normal | 125.68 ms | 986.52 µs | 124.59 ms | 128.71 ms | 50.4 MB | 1.7 KB | 17.73 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.56 ms | 71.24 µs | 12.46 ms | 17.80 ms | 74.3 MB | 1.7 KB | 18.01 ms as a whole process |  |
| Wax | Ceil.source | 100.52 ms | 5.44 ms | 97.31 ms | 101.90 ms | 3.2 MB | 1.8 KB | 184.04 µs cold, 250 ns warm; 2.85 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 96.94 ms | 814.07 µs | 95.81 ms | 97.43 ms | 3.2 MB | 1.8 KB | 171.79 µs cold, 250 ns warm; 2.75 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 103.11 ms | 356.82 µs | 102.41 ms | 103.72 ms | 2.8 MB | 1.8 KB | 153.58 µs cold, 208 ns warm; 2.74 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 103.75 ms | 446.35 µs | 103.17 ms | 104.28 ms | 2.9 MB | 1.8 KB | 154.25 µs cold, 209 ns warm; 2.73 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 211.73 ms | 3.53 ms | 206.18 ms | 210.34 ms | 4.6 MB | 1.7 KB | 5.09 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 150.39 ms | 8.02 ms | 146.03 ms | 145.35 ms | 1.8 MB | 1.7 KB | 2.40 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 48.29 ms | 395.97 µs | 47.68 ms | 48.17 ms | 2.1 MB | 1.7 KB | 2.56 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 152.41 ms | 1.02 ms | 151.10 ms | 156.31 ms | 45.5 MB | 1.7 KB | 19.06 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.09 ms | 138.88 µs | 13.88 ms | 15.54 ms | 52.1 MB | 1.7 KB | 19.05 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.15 ms | 38.40 µs | 14.08 ms | 15.50 ms | 52.2 MB | 1.7 KB | 18.80 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 124.16 ms | 730.85 µs | 123.34 ms | 128.57 ms | 50.4 MB | 1.7 KB | 16.86 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.87 ms | 463.68 µs | 12.61 ms | 18.35 ms | 81.5 MB | 1.7 KB | 17.30 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 57.72 ms | 1.01 ms | 56.30 ms | 57.96 ms | 3.5 MB | 533 B | 130.04 µs cold, 416 ns warm; 2.62 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 61.77 ms | 222.61 µs | 61.46 ms | 62.19 ms | 4.6 MB | 540 B | 4.85 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 33.72 ms | 1.67 ms | 31.32 ms | 33.77 ms | 2.0 MB | 540 B | 2.43 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 4.52 ms | 31.10 µs | 4.46 ms | 4.56 ms | 2.1 MB | 540 B | 2.33 ms as a whole process |  |
| Node `--jitless` | Purpose | 236.36 ms | 1.68 ms | 234.42 ms | 240.68 ms | 48.8 MB | 514 B | 18.59 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 88.10 ms | 25.12 ms | 65.14 ms | 91.39 ms | 52.7 MB | 514 B | 18.59 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 62.98 ms | 792.22 µs | 61.71 ms | 86.85 ms | 52.9 MB | 514 B | 19.16 ms as a whole process |  |
| Java `-Xint` | Purpose | 1927.90 ms | 41.81 ms | 1885.13 ms | 1918.27 ms | 53.1 MB | 588 B | 17.48 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 35.45 ms | 548.97 µs | 34.69 ms | 63.31 ms | 156.0 MB | 588 B | 18.68 ms as a whole process |  |
| Wax | Normal | 27.63 ms | 229.15 µs | 27.41 ms | 27.53 ms | 4.2 MB | 554 B | 141.67 µs cold, 417 ns warm; 2.84 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 30.51 ms | 1.22 ms | 29.68 ms | 34.65 ms | 5.8 MB | 478 B | 5.04 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 31.29 ms | 357.03 µs | 30.49 ms | 31.83 ms | 2.8 MB | 478 B | 2.34 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.54 ms | 467.88 µs | 12.02 ms | 12.27 ms | 3.2 MB | 478 B | 2.47 ms as a whole process |  |
| Node `--jitless` | Normal | 50.75 ms | 419.26 µs | 50.23 ms | 51.40 ms | 56.6 MB | 477 B | 19.18 ms as a whole process |  |
| Node (JIT), from cold | Normal | 35.01 ms | 456.78 µs | 34.44 ms | 35.65 ms | 62.5 MB | 477 B | 18.67 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 35.33 ms | 328.34 µs | 34.93 ms | 35.52 ms | 88.0 MB | 477 B | 18.41 ms as a whole process |  |
| Java `-Xint` | Normal | 813.82 ms | 4.97 ms | 804.60 ms | 822.40 ms | 53.4 MB | 527 B | 17.06 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 14.83 ms | 186.73 µs | 14.57 ms | 32.64 ms | 158.8 MB | 527 B | 17.46 ms as a whole process |  |
| Wax | Ceil.source | 24.71 ms | 240.03 µs | 24.34 ms | 24.79 ms | 4.2 MB | 554 B | 129.71 µs cold, 375 ns warm; 2.54 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 24.73 ms | 108.00 µs | 24.55 ms | 24.73 ms | 4.2 MB | 554 B | 124.25 µs cold, 333 ns warm; 2.64 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 22.02 ms | 93.30 µs | 21.90 ms | 22.48 ms | 4.0 MB | 554 B | 120.38 µs cold, 167 ns warm; 2.51 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 22.05 ms | 168.15 µs | 21.83 ms | 21.33 ms | 3.9 MB | 554 B | 103.92 µs cold, 166 ns warm; 2.60 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 29.93 ms | 189.58 µs | 29.74 ms | 29.80 ms | 5.8 MB | 478 B | 5.22 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.31 ms | 6.88 ms | 30.04 ms | 32.10 ms | 2.8 MB | 478 B | 2.44 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.50 ms | 314.54 µs | 11.98 ms | 13.19 ms | 3.2 MB | 478 B | 2.34 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 51.31 ms | 579.53 µs | 50.82 ms | 52.24 ms | 56.5 MB | 477 B | 18.51 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 34.70 ms | 280.68 µs | 34.49 ms | 35.18 ms | 62.5 MB | 477 B | 19.52 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 35.01 ms | 361.30 µs | 34.51 ms | 35.08 ms | 88.0 MB | 477 B | 18.97 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 810.07 ms | 5.03 ms | 804.58 ms | 819.35 ms | 53.3 MB | 527 B | 16.54 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 14.84 ms | 212.91 µs | 14.54 ms | 32.52 ms | 158.7 MB | 527 B | 18.05 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 293.90 µs | 3.84 µs | 289.12 µs | 334.67 µs | 3.2 MB | 218 B | 116.38 µs cold, 292 ns warm; 2.54 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 143.95 ms | 593.70 µs | 143.01 ms | 145.85 ms | 10.3 MB | 195 B | 4.95 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 32.53 ms | 160.01 µs | 32.30 ms | 31.28 ms | 3.3 MB | 195 B | 2.47 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 20.81 ms | 212.07 µs | 20.61 ms | 20.74 ms | 3.5 MB | 195 B | 2.34 ms as a whole process |  |
| Node `--jitless` | Purpose | 361.28 µs | 145.83 µs | 233.00 µs | 1.05 ms | 52.5 MB | 223 B | 18.12 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 217.99 µs | 151.38 µs | 85.83 µs | 909.54 µs | 57.7 MB | 223 B | 18.54 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 151.32 µs | 127.31 µs | 69.79 µs | 912.83 µs | 57.9 MB | 223 B | 18.55 ms as a whole process |  |
| Java `-Xint` | Purpose | 101.94 ms | 454.43 µs | 101.40 ms | 126.83 ms | 398.1 MB | 234 B | 16.32 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.44 ms | 226.64 µs | 26.14 ms | 53.66 ms | 1 GB | 234 B | 19.49 ms as a whole process |  |
| Wax | Normal | 345.52 µs | 13.36 µs | 333.79 µs | 405.08 µs | 3.4 MB | 189 B | 95.17 µs cold, 500 ns warm; 2.72 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 163.52 ms | 686.19 µs | 162.84 ms | 167.11 ms | 12.6 MB | 138 B | 5.77 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 42.57 ms | 529.95 µs | 41.73 ms | 55.74 ms | 4.7 MB | 138 B | 2.36 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.74 ms | 340.78 µs | 19.31 ms | 20.47 ms | 5.1 MB | 138 B | 2.50 ms as a whole process |  |
| Node `--jitless` | Normal | 543.47 µs | 379.92 µs | 274.29 µs | 1.29 ms | 61.5 MB | 155 B | 19.39 ms as a whole process |  |
| Node (JIT), from cold | Normal | 507.38 µs | 481.49 µs | 134.29 µs | 1.43 ms | 65.0 MB | 155 B | 19.15 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 306.06 µs | 331.68 µs | 131.88 µs | 1.14 ms | 69.4 MB | 155 B | 19.57 ms as a whole process |  |
| Java `-Xint` | Normal | 116.28 ms | 519.83 µs | 115.48 ms | 140.50 ms | 398.4 MB | 169 B | 17.63 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 40.52 ms | 5.91 ms | 33.32 ms | 62.50 ms | 1 GB | 169 B | 19.08 ms as a whole process |  |
| Wax | Ceil.source | 395.20 µs | 99.64 µs | 338.38 µs | 360.38 µs | 3.4 MB | 189 B | 93.67 µs cold, 333 ns warm; 2.78 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 342.52 µs | 7.37 µs | 336.04 µs | 363.46 µs | 3.4 MB | 189 B | 91.08 µs cold, 250 ns warm; 2.56 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 281.87 µs | 1.77 µs | 278.62 µs | 316.46 µs | 3.0 MB | 189 B | 87.71 µs cold, 250 ns warm; 2.56 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 278.07 µs | 4.61 µs | 272.88 µs | 315.33 µs | 3.0 MB | 189 B | 73.46 µs cold, 292 ns warm; 2.53 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 167.71 ms | 3.73 ms | 164.45 ms | 167.89 ms | 12.7 MB | 138 B | 5.11 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 42.29 ms | 599.30 µs | 41.58 ms | 43.26 ms | 4.9 MB | 138 B | 2.43 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.94 ms | 270.35 µs | 19.59 ms | 20.39 ms | 5.0 MB | 138 B | 2.65 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 534.57 µs | 372.18 µs | 282.62 µs | 1.12 ms | 61.5 MB | 155 B | 18.89 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 498.16 µs | 467.38 µs | 123.42 µs | 1.08 ms | 65.3 MB | 155 B | 19.26 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 291.12 µs | 330.72 µs | 129.50 µs | 1.08 ms | 69.3 MB | 155 B | 19.41 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 11.16 ms | 221.27 µs | 10.86 ms | 11.10 ms | 41.9 MB | 322 B | 18.20 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 117.35 µs | 80.21 µs | 82.17 µs | 1.47 ms | 53.0 MB | 322 B | 19.11 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 80.74 ms | 393.89 µs | 80.09 ms | 81.67 ms | 3.2 MB | 525 B | 163.04 µs cold, 250 ns warm; 2.57 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 94.23 ms | 237.47 µs | 93.90 ms | 94.40 ms | 4.6 MB | 411 B | 5.08 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 119.59 ms | 1.54 ms | 115.52 ms | 118.80 ms | 2.4 MB | 411 B | 2.46 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 95.33 ms | 634.52 µs | 94.36 ms | 95.76 ms | 2.7 MB | 411 B | 2.57 ms as a whole process |  |
| Node `--jitless` | Purpose | 76.36 ms | 459.69 µs | 75.62 ms | 81.62 ms | 59.7 MB | 444 B | 18.74 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.53 ms | 258.27 µs | 10.20 ms | 13.07 ms | 65.8 MB | 444 B | 18.94 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.43 ms | 733.05 µs | 9.96 ms | 13.00 ms | 114.8 MB | 444 B | 19.36 ms as a whole process |  |
| Java `-Xint` | Purpose | 151.99 ms | 1.22 ms | 149.34 ms | 152.06 ms | 69.3 MB | 595 B | 17.53 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.24 ms | 308.42 µs | 10.00 ms | 15.44 ms | 401.0 MB | 595 B | 18.53 ms as a whole process |  |
| Wax | Normal | 105.75 ms | 604.28 µs | 105.08 ms | 106.54 ms | 7.8 MB | 977 B | 152.00 µs cold, 292 ns warm; 2.61 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled |
| Luau (interpreter) | Normal | 161.70 ms | 37.16 ms | 134.47 ms | 135.73 ms | 44.7 MB | 799 B | 5.15 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 128.59 ms | 1.36 ms | 126.46 ms | 130.72 ms | 38.3 MB | 799 B | 2.44 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 87.03 ms | 8.90 ms | 81.59 ms | 81.89 ms | 44.0 MB | 799 B | 2.60 ms as a whole process |  |
| Node `--jitless` | Normal | 113.64 ms | 2.52 ms | 110.64 ms | 115.77 ms | 213.4 MB | 878 B | 18.54 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.11 ms | 941.65 µs | 13.19 ms | 17.33 ms | 129.7 MB | 878 B | 18.35 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.21 ms | 46.72 µs | 13.13 ms | 16.75 ms | 223.9 MB | 878 B | 17.99 ms as a whole process |  |
| Java `-Xint` | Normal | 160.88 ms | 907.16 µs | 159.35 ms | 163.82 ms | 86.1 MB | 1.0 KB | 17.51 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.76 ms | 295.60 µs | 9.55 ms | 17.37 ms | 517.6 MB | 1.0 KB | 17.48 ms as a whole process |  |
| Wax | Ceil.source | 104.33 ms | 734.00 µs | 103.29 ms | 105.33 ms | 7.8 MB | 977 B | 161.33 µs cold, 250 ns warm; 2.45 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 98.17 ms | 652.25 µs | 97.48 ms | 99.36 ms | 7.8 MB | 977 B | 146.12 µs cold, 375 ns warm; 2.59 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.program | 101.61 ms | 581.28 µs | 100.58 ms | 104.38 ms | 7.5 MB | 977 B | 140.42 µs cold, 208 ns warm; 2.69 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 101.42 ms | 504.04 µs | 100.53 ms | 104.25 ms | 7.5 MB | 977 B | 120.46 µs cold, 208 ns warm; 2.60 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 134.06 ms | 1.95 ms | 130.69 ms | 133.09 ms | 39.6 MB | 799 B | 5.16 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 128.08 ms | 1.40 ms | 125.49 ms | 128.00 ms | 41.4 MB | 799 B | 2.46 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 83.81 ms | 989.52 µs | 81.80 ms | 82.54 ms | 44.3 MB | 799 B | 2.44 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 114.24 ms | 2.11 ms | 112.52 ms | 116.79 ms | 213.4 MB | 878 B | 18.91 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.29 ms | 1.03 ms | 13.41 ms | 17.36 ms | 129.5 MB | 878 B | 18.85 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.42 ms | 86.34 µs | 13.32 ms | 17.00 ms | 224.1 MB | 878 B | 19.07 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 158.57 ms | 1.34 ms | 156.94 ms | 165.09 ms | 86.2 MB | 1.0 KB | 16.63 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.68 ms | 275.16 µs | 9.43 ms | 17.39 ms | 517.5 MB | 1.0 KB | 17.69 ms as a whole process | the Normal program stands in |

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
| Wax | Normal | 1074.08 ms | 5.83 ms | 1065.09 ms | 1044.34 ms | 7.1 MB | 5.9 KB | 389.58 µs cold, 1.08 µs warm; 2.90 ms as a whole process | 2.3 MB counted by Wax; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1305.94 ms | 25.50 ms | 1275.58 ms | 1265.31 ms | 24.4 MB | 5.0 KB | 5.22 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1482.09 ms | 15.33 ms | 1453.35 ms | 1443.21 ms | 14.1 MB | 5.0 KB | 2.42 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 591.31 ms | 39.01 ms | 557.58 ms | 544.84 ms | 18.4 MB | 5.0 KB | 2.49 ms as a whole process |  |

Wax takes 82% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 75.22 µs (±7.18 µs, least 64.62 µs) | 19.76 µs (±3.15 µs, least 16.46 µs) | 11.73 µs (±8.91 µs, least 7.79 µs) | 20 ns (±0 ns, least 20 ns) | 41 ns (±0 ns, least 41 ns) | 512 B | 4.4 MB | counted by Wax |
| Luau (interpreter) | Purpose | 9.48 µs (±612 ns, least 8.75 µs) | 17.76 µs (±499 ns, least 16.88 µs) | ? | 41 ns (±1 ns, least 39 ns) | 20 ns (±2 ns, least 18 ns) | 3.0 KB | 4.6 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 3.70 µs (±483 ns, least 3.00 µs) | 5.70 µs (±483 ns, least 5.00 µs) | 1.30 µs (±483 ns, least 1.00 µs) | 21 ns (±1 ns, least 19 ns) | 16 ns (±2 ns, least 12 ns) | 1.2 KB | 1.7 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.80 µs (±632 ns, least 3.00 µs) | 5.70 µs (±675 ns, least 5.00 µs) | 1.10 µs (±316 ns, least 1.00 µs) | 13 ns (±0 ns, least 13 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 2.0 MB | the engine's own heap |
| Node `--jitless` | Purpose | 37.32 µs (±5.70 µs, least 25.29 µs) | 80.71 µs (±127.03 µs, least 36.00 µs) | ? | 56 ns (±1 ns, least 54 ns) | 30 ns (±1 ns, least 29 ns) | 0 B | 45.8 MB | the engine's own heap |
| Node (JIT) | Purpose | 30.39 µs (±7.77 µs, least 18.75 µs) | 37.43 µs (±2.10 µs, least 35.75 µs) | ? | 9 ns (±1 ns, least 8 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.2 MB | the engine's own heap |
| Wax | Normal | 4.73 µs (±27 ns, least 4.66 µs) | 180 ns (±17 ns, least 160 ns) | 540 ns (±7 ns, least 530 ns) | 22 ns (±1 ns, least 21 ns) | 41 ns (±0 ns, least 41 ns) | 512 B | 10.0 MB | counted by Wax |
| Luau (interpreter) | Normal | 4.82 µs (±163 ns, least 4.66 µs) | 187 ns (±6 ns, least 180 ns) | ? | 33 ns (±1 ns, least 33 ns) | 18 ns (±1 ns, least 17 ns) | 2.0 KB | 6.1 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.77 µs (±15 ns, least 1.75 µs) | 182 ns (±5 ns, least 174 ns) | 282 ns (±5 ns, least 273 ns) | 27 ns (±1 ns, least 26 ns) | 15 ns (±1 ns, least 13 ns) | 1.0 KB | 5.0 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.80 µs (±17 ns, least 1.78 µs) | 364 ns (±30 ns, least 341 ns) | 457 ns (±107 ns, least 251 ns) | 96 ns (±4 ns, least 91 ns) | 109 ns (±18 ns, least 99 ns) | 1.0 KB | 5.8 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.14 µs (±21 ns, least 1.09 µs) | 669 ns (±25 ns, least 642 ns) | ? | 50 ns (±1 ns, least 48 ns) | 23 ns (±0 ns, least 23 ns) | 643 B | 48.7 MB | the engine's own heap |
| Node (JIT) | Normal | 1.10 µs (±17 ns, least 1.07 µs) | 665 ns (±24 ns, least 634 ns) | ? | 21 ns (±0 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 55.9 MB | the engine's own heap |
| Wax | Ceil.source | 4.77 µs (±66 ns, least 4.67 µs) | 175 ns (±9 ns, least 156 ns) | 538 ns (±8 ns, least 527 ns) | 21 ns (±0 ns, least 21 ns) | 41 ns (±1 ns, least 41 ns) | 512 B | 10.0 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.78 µs (±24 ns, least 4.74 µs) | 171 ns (±5 ns, least 164 ns) | 548 ns (±13 ns, least 533 ns) | 22 ns (±1 ns, least 21 ns) | 42 ns (±0 ns, least 42 ns) | 512 B | 9.9 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 4.06 µs (±22 ns, least 4.03 µs) | 159 ns (±7 ns, least 149 ns) | 475 ns (±11 ns, least 455 ns) | 18 ns (±0 ns, least 18 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 9.6 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 4.16 µs (±125 ns, least 4.06 µs) | 169 ns (±13 ns, least 148 ns) | 480 ns (±19 ns, least 459 ns) | 18 ns (±1 ns, least 18 ns) | 38 ns (±1 ns, least 37 ns) | 512 B | 9.6 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 4.86 µs (±165 ns, least 4.73 µs) | 185 ns (±6 ns, least 175 ns) | ? | 34 ns (±2 ns, least 33 ns) | 17 ns (±0 ns, least 17 ns) | 2.0 KB | 6.1 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.78 µs (±14 ns, least 1.76 µs) | 184 ns (±7 ns, least 173 ns) | 280 ns (±7 ns, least 269 ns) | 27 ns (±1 ns, least 26 ns) | 16 ns (±3 ns, least 13 ns) | 1.0 KB | 5.0 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.80 µs (±18 ns, least 1.77 µs) | 373 ns (±45 ns, least 331 ns) | 444 ns (±109 ns, least 254 ns) | 105 ns (±8 ns, least 94 ns) | 116 ns (±17 ns, least 103 ns) | 1.0 KB | 5.8 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.13 µs (±19 ns, least 1.10 µs) | 657 ns (±17 ns, least 634 ns) | ? | 49 ns (±1 ns, least 48 ns) | 24 ns (±1 ns, least 23 ns) | 643 B | 48.7 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.09 µs (±27 ns, least 1.06 µs) | 661 ns (±23 ns, least 634 ns) | ? | 21 ns (±1 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.0 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 32.62 ms | 33.00 ms (+1.1%) |
| n-body, 100,000 steps | 52.95 ms | 48.33 ms (-8.7%) |
| spectral-norm, size 200 | 17.57 ms | 16.62 ms (-5.4%) |
| fannkuch-redux, 9 | 97.61 ms | 97.66 ms (+0.1%) |
| word count, 500,000 words | 24.62 ms | 24.66 ms (+0.2%) |
| text building, 20,000 joins | 336.86 µs | 335.20 µs (-0.5%) |
| binary-trees, depth 14 | 103.16 ms | 102.15 ms (-1.0%) |

## The big number types, one operation at a time (Purpose)

The fixed set of the big-number speed job: each type's operations on numbers of each size, over and over, with the same programs in Wax (`bench/programs/bignum.TYPE.wax`), in Python (`bignum.TYPE.py`, with `int`, or `decimal` set to decimal128's rules for `Decimal` and with room for every digit for `HugeDecimal`) and, for `HugeInt`, in `gmpy2` for reference. Sizes are in digits; a `Decimal` holds 34 at most. Python is the bar; `gmpy2` has no target.

| Type | Operation | Digits | Wax mean | Wax least | Python mean | Python least | `gmpy2` mean | Wax's share of Python's time |
|---|---|---|---|---|---|---|---|---|
| `HugeInt` | adding | 18 | 88.23 ms | 87.52 ms | 47.28 ms | 46.61 ms | 59.60 ms | 187% |
| `HugeInt` | adding | 300 | 98.25 ms | 96.35 ms | 56.10 ms | 55.97 ms | 35.71 ms | 175% |
| `HugeInt` | adding | 3000 | 88.35 ms | 88.18 ms | 91.80 ms | 91.57 ms | 21.33 ms | 96% |
| `HugeInt` | multiplying | 18 | 90.01 ms | 89.22 ms | 83.46 ms | 82.83 ms | 77.76 ms | 108% |
| `HugeInt` | multiplying | 300 | 85.17 ms | 84.62 ms | 89.64 ms | 89.13 ms | 12.89 ms | 95% |
| `HugeInt` | multiplying | 3000 | 53.14 ms | 52.38 ms | 54.04 ms | 53.87 ms | 5.43 ms | 98% |
| `HugeInt` | dividing | 18 | 129.09 ms | 127.98 ms | 154.48 ms | 147.30 ms | 105.72 ms | 84% |
| `HugeInt` | dividing | 300 | 157.68 ms | 157.15 ms | 202.24 ms | 195.95 ms | 31.94 ms | 78% |
| `HugeInt` | dividing | 3000 | 127.69 ms | 127.19 ms | 132.21 ms | 129.66 ms | 11.94 ms | 97% |
| `HugeInt` | powers | 18 | 100.13 ms | 99.25 ms | 167.88 ms | 159.94 ms | 182.74 ms | 60% |
| `HugeInt` | powers | 300 | 39.81 ms | 39.39 ms | 38.95 ms | 38.74 ms | 13.27 ms | 102% |
| `HugeInt` | powers | 3000 | 20.98 ms | 20.79 ms | 16.65 ms | 16.51 ms | 2.26 ms | 126% |
| `HugeInt` | showing as text | 18 | 135.82 ms | 134.60 ms | 155.18 ms | 154.52 ms | 211.42 ms | 88% |
| `HugeInt` | showing as text | 300 | 137.54 ms | 136.12 ms | 115.91 ms | 114.71 ms | 70.25 ms | 119% |
| `HugeInt` | showing as text | 3000 | 80.67 ms | 80.15 ms | 127.08 ms | 126.67 ms | 15.53 ms | 63% |
| `Decimal` | adding | 6 | 62.28 ms | 61.40 ms | 63.37 ms | 62.50 ms | – | 98% |
| `Decimal` | adding | 34 | 63.76 ms | 62.67 ms | 67.08 ms | 65.95 ms | – | 95% |
| `Decimal` | multiplying | 6 | 31.12 ms | 30.83 ms | 35.75 ms | 35.36 ms | – | 87% |
| `Decimal` | multiplying | 34 | 55.19 ms | 54.59 ms | 49.66 ms | 48.72 ms | – | 111% |
| `Decimal` | dividing | 6 | 73.26 ms | 72.97 ms | 56.16 ms | 55.62 ms | – | 130% |
| `Decimal` | dividing | 34 | 93.06 ms | 92.79 ms | 114.57 ms | 113.34 ms | – | 81% |
| `Decimal` | powers | 6 | 79.02 ms | 78.06 ms | 103.28 ms | 102.19 ms | – | 77% |
| `Decimal` | powers | 34 | 198.15 ms | 196.60 ms | 182.86 ms | 180.81 ms | – | 108% |
| `Decimal` | showing as text | 6 | 37.54 ms | 37.10 ms | 43.67 ms | 42.26 ms | – | 86% |
| `Decimal` | showing as text | 34 | 67.66 ms | 66.56 ms | 70.38 ms | 69.39 ms | – | 96% |
| `HugeDecimal` | adding | 18 | 105.47 ms | 104.35 ms | 118.73 ms | 117.53 ms | – | 89% |
| `HugeDecimal` | adding | 300 | 115.41 ms | 109.45 ms | 95.56 ms | 94.96 ms | – | 121% |
| `HugeDecimal` | adding | 3000 | 90.93 ms | 90.23 ms | 69.23 ms | 68.85 ms | – | 131% |
| `HugeDecimal` | multiplying | 18 | 89.72 ms | 89.30 ms | 121.58 ms | 120.46 ms | – | 74% |
| `HugeDecimal` | multiplying | 300 | 85.38 ms | 82.65 ms | 99.09 ms | 98.71 ms | – | 86% |
| `HugeDecimal` | multiplying | 3000 | 52.90 ms | 52.32 ms | 150.95 ms | 149.75 ms | – | 35% |
| `HugeDecimal` | dividing | 18 | 284.30 ms | 281.85 ms | 369.53 ms | 355.60 ms | – | 77% |
| `HugeDecimal` | dividing | 300 | 190.15 ms | 188.79 ms | 1075.20 ms | 1053.62 ms | – | 18% |
| `HugeDecimal` | dividing | 3000 | 131.35 ms | 130.67 ms | 1175.45 ms | 1164.46 ms | – | 11% |
| `HugeDecimal` | powers | 18 | 103.91 ms | 103.32 ms | 344.17 ms | 343.06 ms | – | 30% |
| `HugeDecimal` | powers | 300 | 47.67 ms | 47.05 ms | 73.32 ms | 73.00 ms | – | 65% |
| `HugeDecimal` | powers | 3000 | 23.61 ms | 23.50 ms | 51.45 ms | 51.01 ms | – | 46% |
| `HugeDecimal` | showing as text | 18 | 199.19 ms | 197.65 ms | 203.50 ms | 202.31 ms | – | 98% |
| `HugeDecimal` | showing as text | 300 | 133.57 ms | 132.60 ms | 38.01 ms | 37.75 ms | – | 351% |
| `HugeDecimal` | showing as text | 3000 | 81.32 ms | 80.17 ms | 4.02 ms | 3.97 ms | – | 2023% |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `HugeInt`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `HugeInt` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `HugeInt`: 3000 factorial, 9,131 digits | 1.32 ms | 21.65 µs | 1.27 ms | 3.5 MB | 1.58 ms | 1.57 ms | 301.73 µs |
| `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.37 ms | 19.61 µs | 1.36 ms | 3.3 MB | 1.52 ms | 1.50 ms | 1.31 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 117.82 ms | 421.10 µs | 117.14 ms | 3.1 MB | 164.11 ms | 163.26 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 66.16 ms | 329.37 µs | 65.63 ms | 3.0 MB | 91.42 ms | 86.83 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 405.55 µs | 5.72 µs | 399.38 µs | 3.3 MB | 912.96 µs | 871.92 µs | – |
| `HugeDecimal`: the money sums, kept exactly | 81.00 ms | 2.16 ms | 76.46 ms | 3.1 MB | 165.46 ms | 163.15 ms | – |
| the money sums in `Float`s, as a yardstick | 10.40 ms | 381.82 µs | 9.92 ms | 2.9 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two integers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 11 ns | |
| Wax | Rust | 9 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
