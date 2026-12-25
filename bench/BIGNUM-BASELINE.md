# The big-number speed job's fixed set: the baseline

Run by `lohk-bench report --only bignum` at bdb7430, before any arithmetic changed (PROGRESS.md, C42). Purpose: each row is one operation on numbers of one size, over and over, every engine's checksum checked first. Means and least of 10 runs, after 2 warm-ups, each row one process.

## Setup

- **Machine:** Apple M5, 10 cores, 24 GB.
- **System:** macOS 27.2.1 (27.2.0).
- **Lohk:** this repository, built by `rustc 1.96.1 (31fca3adb 2026-06-26)`, release profile (optimised, link-time optimisation, one code unit).
- **Luau:** `0.736.0`, its interpreter, with native code generation off (the default of the `luau` command).
- **LuaJIT:** `LuaJIT 2.1.1787165859 -- Copyright (C) 2005-2026 Mike Pall. https://luajit.org/`, with `-joff` (its interpreter alone, a bar for goal 1 by D142) and without (its JIT on, for reference). It runs the Luau programs as they are, which are plain Lua.
- **Node:** `v24.16.0`, with `--jitless` (only Ignition, V8's bytecode interpreter) and without (V8's JITs on).
- **Java:** `openjdk version "26.0.2.1" 2026-08-18`, with `-Xint` (HotSpot's bytecode interpreter alone) and without (its JITs on, warmed up 30 times), for reference. Each program is compiled by `javac` first, outside its timing.
- **Python:** `Python 3.14.7`, with `gmpy2` `2.3.2` (on GMP), in `target/bench-python`, which `bench/run.sh` makes; Python's `decimal` is on libmpdec `4.0.1`.
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 1.58 1.72 1.77 }` before, `{ 1.78 1.84 1.81 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Lohk (cold, then warm, when Lohk reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Lohk's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

| Type | Operation | Digits | Lohk mean | Lohk least | Python mean | Python least | `gmpy2` mean | Lohk's share of Python's time |
|---|---|---|---|---|---|---|---|---|
| `HugeInt` | adding | 18 | 130.14 ms | 126.16 ms | 47.34 ms | 46.77 ms | 60.05 ms | 275% |
| `HugeInt` | adding | 300 | 111.53 ms | 109.70 ms | 53.54 ms | 52.88 ms | 36.46 ms | 208% |
| `HugeInt` | adding | 3000 | 91.16 ms | 90.10 ms | 89.97 ms | 89.43 ms | 23.58 ms | 101% |
| `HugeInt` | multiplying | 18 | 124.47 ms | 123.25 ms | 84.14 ms | 83.68 ms | 79.71 ms | 148% |
| `HugeInt` | multiplying | 300 | 85.70 ms | 84.23 ms | 90.27 ms | 89.70 ms | 13.00 ms | 95% |
| `HugeInt` | multiplying | 3000 | 52.88 ms | 52.28 ms | 54.58 ms | 53.61 ms | 5.49 ms | 97% |
| `HugeInt` | dividing | 18 | 174.14 ms | 171.72 ms | 151.46 ms | 150.59 ms | 101.18 ms | 115% |
| `HugeInt` | dividing | 300 | 157.14 ms | 156.26 ms | 193.69 ms | 191.66 ms | 31.63 ms | 81% |
| `HugeInt` | dividing | 3000 | 126.94 ms | 126.07 ms | 129.30 ms | 128.58 ms | 12.34 ms | 98% |
| `HugeInt` | powers | 18 | 243.60 ms | 240.20 ms | 154.56 ms | 153.10 ms | 178.35 ms | 158% |
| `HugeInt` | powers | 300 | 52.55 ms | 51.74 ms | 39.67 ms | 39.17 ms | 13.31 ms | 132% |
| `HugeInt` | powers | 3000 | 29.13 ms | 28.69 ms | 16.94 ms | 16.74 ms | 2.27 ms | 172% |
| `HugeInt` | showing as text | 18 | 567.52 ms | 542.32 ms | 155.90 ms | 153.31 ms | 213.78 ms | 364% |
| `HugeInt` | showing as text | 300 | 219.14 ms | 216.95 ms | 114.91 ms | 113.87 ms | 69.23 ms | 191% |
| `HugeInt` | showing as text | 3000 | 95.26 ms | 95.13 ms | 124.08 ms | 123.46 ms | 15.45 ms | 77% |
| `Decimal` | adding | 6 | 60.98 ms | 60.13 ms | 65.77 ms | 64.40 ms | – | 93% |
| `Decimal` | adding | 34 | 62.38 ms | 62.05 ms | 67.59 ms | 66.75 ms | – | 92% |
| `Decimal` | multiplying | 6 | 30.28 ms | 30.10 ms | 35.67 ms | 35.45 ms | – | 85% |
| `Decimal` | multiplying | 34 | 84.25 ms | 83.72 ms | 51.84 ms | 50.54 ms | – | 163% |
| `Decimal` | dividing | 6 | 181.62 ms | 180.03 ms | 55.69 ms | 55.02 ms | – | 326% |
| `Decimal` | dividing | 34 | 289.19 ms | 285.25 ms | 117.41 ms | 116.08 ms | – | 246% |
| `Decimal` | powers | 6 | 137.75 ms | 134.78 ms | 103.89 ms | 103.11 ms | – | 133% |
| `Decimal` | powers | 34 | 1646.99 ms | 1603.51 ms | 187.37 ms | 181.26 ms | – | 879% |
| `Decimal` | showing as text | 6 | 70.43 ms | 68.08 ms | 44.55 ms | 42.29 ms | – | 158% |
| `Decimal` | showing as text | 34 | 77.34 ms | 75.39 ms | 70.33 ms | 69.91 ms | – | 110% |
| `HugeDecimal` | adding | 18 | 179.47 ms | 177.93 ms | 119.80 ms | 118.12 ms | – | 150% |
| `HugeDecimal` | adding | 300 | 308.86 ms | 306.48 ms | 95.61 ms | 94.89 ms | – | 323% |
| `HugeDecimal` | adding | 3000 | 310.13 ms | 307.66 ms | 69.45 ms | 69.13 ms | – | 447% |
| `HugeDecimal` | multiplying | 18 | 110.13 ms | 109.74 ms | 121.47 ms | 119.17 ms | – | 91% |
| `HugeDecimal` | multiplying | 300 | 87.58 ms | 84.30 ms | 105.31 ms | 100.53 ms | – | 83% |
| `HugeDecimal` | multiplying | 3000 | 54.81 ms | 53.49 ms | 152.05 ms | 150.89 ms | – | 36% |
| `HugeDecimal` | dividing | 18 | 298.88 ms | 296.23 ms | 368.09 ms | 357.04 ms | – | 81% |
| `HugeDecimal` | dividing | 300 | 193.16 ms | 190.85 ms | 1109.11 ms | 1088.86 ms | – | 17% |
| `HugeDecimal` | dividing | 3000 | 130.92 ms | 130.54 ms | 1198.68 ms | 1177.18 ms | – | 11% |
| `HugeDecimal` | powers | 18 | 192.04 ms | 191.19 ms | 350.86 ms | 347.11 ms | – | 55% |
| `HugeDecimal` | powers | 300 | 53.71 ms | 52.81 ms | 73.53 ms | 73.24 ms | – | 73% |
| `HugeDecimal` | powers | 3000 | 33.84 ms | 33.26 ms | 52.60 ms | 52.36 ms | – | 64% |
| `HugeDecimal` | showing as text | 18 | 613.78 ms | 602.77 ms | 222.43 ms | 203.23 ms | – | 276% |
| `HugeDecimal` | showing as text | 300 | 230.49 ms | 225.24 ms | 41.87 ms | 38.33 ms | – | 550% |
| `HugeDecimal` | showing as text | 3000 | 96.38 ms | 95.10 ms | 4.06 ms | 4.04 ms | – | 2374% |
