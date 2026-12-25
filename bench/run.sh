#!/bin/sh
# Builds Lohk's benchmark host in each way D58's kinds need, then runs every benchmark and writes bench/RESULTS.md.
# Run from the repository's folder: sh bench/run.sh
set -e
cores=3

# trace: D264. The newest Luau, which every Lua goal is judged against: the official build for this Mac, from
# https://github.com/luau-lang/luau/releases, put there by hand and checked here.
luau=81ccbc6e91d8a94e889a926f4d741f7039cb51c02239e010b35e78a8d4679d25
if [ "$(shasum -a 256 target/luau-0.751/luau 2>/dev/null | cut -d' ' -f1)" != "$luau" ]; then
    echo "target/luau-0.751/luau isn't there, or isn't the official Luau 0.751 for macOS"
    exit 1
fi

# trace: D159. Python with `gmpy2`, for the big number types' bar and reference rows, in a virtual environment of the
# benchmarks' own, made once.
if [ ! -x target/bench-python/bin/python ]; then
    python3 -m venv target/bench-python
    target/bench-python/bin/pip install -q gmpy2
fi

# The usual build: the baseline CPU, no profile.
cargo build -q -j "$cores" --release -p lohk-bench -p lohk-c

# Ceil.machine: the VM built for this exact CPU.
RUSTFLAGS="-C target-cpu=native" cargo build -q -j "$cores" --release -p lohk-bench --target-dir target/variants/machine
variants="--variant Ceil.machine=target/variants/machine/release/lohk-bench"

# What the `BinRat` check costs (D58): the VM built without it, for measuring only.
RUSTFLAGS="--cfg lohk_measure_without_bin_rat_checks" cargo build -q -j "$cores" --release -p lohk-bench --target-dir target/variants/no-float-checks
variants="$variants --variant Checks.the-BinRat-check=target/variants/no-float-checks/release/lohk-bench"

# Ceil.program and Ceil.machine.program: the VM built with a profile of the benchmarks' own run. This needs
# `llvm-profdata`: Rust's own when it's installed, or the one that comes with Xcode, which reads the same profiles.
# Without either, these two kinds are left out.
profdata=$(find "$(rustc --print sysroot)" -name llvm-profdata 2>/dev/null | head -1)
if [ -z "$profdata" ]; then
    profdata=$(xcrun --find llvm-profdata 2>/dev/null || true)
fi
if [ -n "$profdata" ]; then
    for kind in program machine.program; do
        flags=""
        if [ "$kind" = "machine.program" ]; then flags="-C target-cpu=native"; fi
        profiles="$PWD/target/variants/$kind-profiles"
        rm -rf "$profiles"
        RUSTFLAGS="$flags -C profile-generate=$profiles" cargo build -q -j "$cores" --release -p lohk-bench --target-dir "target/variants/$kind-measuring"
        measuring="target/variants/$kind-measuring/release/lohk-bench"
        "$measuring" lohk bench/programs/fib.normal.lohk 32 1 3 > /dev/null
        "$measuring" lohk bench/programs/nbody.normal.lohk 100000 1 3 > /dev/null
        "$measuring" lohk bench/programs/spectral.normal.lohk 200 1 3 > /dev/null
        "$measuring" lohk bench/programs/fannkuch.normal.lohk 9 1 3 > /dev/null
        "$measuring" lohk bench/programs/wordcount.normal.lohk 500000 1 3 > /dev/null
        "$measuring" lohk bench/programs/textbuild.normal.lohk 20000 1 3 > /dev/null
        "$measuring" lohk bench/programs/trees.normal.lohk 14 1 3 > /dev/null
        "$measuring" patrol bench/programs/patrol.normal.lohk 1000 100 > /dev/null
        "$profdata" merge -o "$profiles/merged.profdata" "$profiles"
        RUSTFLAGS="$flags -C profile-use=$profiles/merged.profdata" cargo build -q -j "$cores" --release -p lohk-bench --target-dir "target/variants/$kind"
        variants="$variants --variant Ceil.$kind=target/variants/$kind/release/lohk-bench"
    done
else
    echo "llvm-profdata isn't installed: Ceil.program and Ceil.machine.program are left out"
fi

# shellcheck disable=SC2086 # the variants are separate words on purpose
./target/release/lohk-bench report $variants "$@"
