"""Runs two builds of Wax's benchmark host one after the other, turn about, and says how much slower the second is.

    python3 bench/compare.py OLD NEW [ROUNDS] [ONLY]

OLD and NEW are folders holding `wax-bench` and `programs/`, each build with programs in the syntax it reads.
trace: D251. No benchmark may end up more than 5% slower, loading included. The least time of all the rounds is what's
compared, since anything else running can only make a run slower; the median is shown beside it.
"""

import statistics
import subprocess
import sys

ROWS = [
    (f"{name}.{kind}", ["wax", f"{name}.{kind}.wax", str(argument), "2", "5"])
    for name, normal, purpose in [
        ("fib", 32, 1000),
        ("nbody", 100_000, 5_000_000),
        ("spectral", 200, 20_000),
        ("fannkuch", 9, 1_000_000),
        ("wordcount", 500_000, 5000),
        ("textbuild", 20_000, 30_000),
        ("trees", 14, 2000),
    ]
    for kind, argument in [("normal", normal), ("purpose", purpose)]
]
ROWS += [
    ("nbody.ceil", ["wax", "nbody.ceil.wax", "100000", "2", "5"]),
    ("factorial.normal", ["wax", "factorial.normal.wax", "3000", "2", "5"]),
    ("idle.normal", ["wax", "idle.normal.wax", "20000", "2", "5"]),
    ("money.normal", ["wax", "money.normal.wax", "1000000", "2", "5"]),
    ("savings.normal", ["wax", "savings.normal.wax", "1000000", "2", "5"]),
    ("interest.normal", ["wax", "interest.normal.wax", "2000", "2", "5"]),
    ("money.huge", ["wax", "money.huge.wax", "1000000", "2", "5"]),
    ("money.float", ["wax", "money.float.wax", "1000000", "2", "5"]),
    ("pandemic", ["pandemic", "pandemic.normal.wax", "200", "2", "5"]),
    ("patrol", ["patrol", "patrol.normal.wax", "1000", "100"]),
    ("a 10,000-line script", ["lines", "10000"]),
    ("a door call", ["doors", "1000000"]),
]
# The fixed set of the big number types (PROGRESS.md, C42): the operation times 100,000 plus the digits.
for kind, sizes in [("decimal", [6, 34]), ("hugeint", [18, 300, 3000]), ("hugedecimal", [18, 300, 3000])]:
    for operation, what in enumerate(["add", "multiply", "divide", "power", "show"], start=1):
        for digits in sizes:
            ROWS.append((f"{kind} {what} {digits}", ["wax", f"bignum.{kind}.wax", str(operation * 100_000 + digits), "0", "2"]))

# A load is timed once in a process, so each script's is run many times over.
LOADS = ["fib", "nbody", "spectral", "fannkuch", "wordcount", "textbuild", "trees"]


def run(folder, arguments):
    """Each thing the host timed, with every time it took, in seconds, and the answer."""
    arguments = [f"{folder}/programs/{part}" if part.endswith(".wax") else part for part in arguments]
    done = subprocess.run([f"{folder}/wax-bench", *arguments], capture_output=True, text=True, check=False)
    if done.returncode != 0:
        return None, done.stderr.strip()[:300]
    times, answer = {}, ""
    for line in done.stdout.splitlines():
        name, _, rest = line.partition(" ")
        if name == "result":
            answer = rest
        elif name == "times":
            times["run"] = [float(time) for time in rest.split()]
        elif name in ("load", "best") or name.endswith("_each") and not name.startswith(("memory", "resident")):
            times[name] = [float(rest)]
    return times, answer


def main():
    old, new = sys.argv[1], sys.argv[2]
    rounds = int(sys.argv[3]) if len(sys.argv) > 3 else 5
    only = sys.argv[4] if len(sys.argv) > 4 else ""
    rows = [(name, arguments, rounds) for name, arguments in ROWS]
    rows += [(f"loading {name}", ["load", f"{name}.normal.wax"], rounds * 12) for name in LOADS]
    print(f"{'benchmark':38} {'old least':>12} {'new least':>12} {'change':>8} {'median':>8}")
    for name, arguments, times_over in rows:
        if only not in name:
            continue
        gathered, answers, failed = {}, {}, None
        for turn in range(times_over):
            pair = [(0, old), (1, new)]
            for side, folder in pair if turn % 2 == 0 else reversed(pair):
                times, answer = run(folder, arguments)
                if times is None:
                    failed = f"{folder}: {answer.splitlines()[0]}"
                    break
                answers[side] = answer
                for what, values in times.items():
                    gathered.setdefault(what, ([], []))[side].extend(values)
            if failed:
                break
        if failed:
            print(f"{name:38} not run: {failed}")
            continue
        if answers[0] != answers[1]:
            print(f"{name:38} DIFFERENT ANSWERS: {answers[0]} and {answers[1]}")
        for what, (before, after) in gathered.items():
            # A run's own load is one cold sample, timed properly by the `loading` rows.
            if what == "load" and not name.startswith("loading") or not before or not after:
                continue
            least = (min(before), min(after))
            middle = statistics.median(after) / statistics.median(before) - 1
            change = least[1] / least[0] - 1
            label = name if what in ("run", "load", "best") else f"{name} {what.removesuffix('_each')}"
            mark = "  SLOWER" if change > 0.05 else ""
            print(f"{label:38} {least[0] * 1e6:10.3f}us {least[1] * 1e6:10.3f}us {change:+8.1%} {middle:+8.1%}{mark}", flush=True)


main()
