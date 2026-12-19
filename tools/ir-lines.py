#!/usr/bin/env python3
"""Where a randomized suite's build goes: its functions by their lines of LLVM IR, as CI builds
the suite, unoptimized, with every copy of a generic function counted under one name, as
`cargo llvm-lines` counts them. A function that every pair instantiates is there once for each
pair under each transformation, and in an unoptimized build each copy is compiled whole
(`CLAUDE.md`, Tests).

    python3 tools/ir-lines.py auburn2d             # the 40 with the most lines
    python3 tools/ir-lines.py auburn3d --top 100
    python3 tools/ir-lines.py auburn2d --grep 'toi::'   # only those whose name matches

It builds the suite into `target/ir/`, with `CARGO_INCREMENTAL=0`, one unit of code generation and
no debug info, and reads the one `.ll` file that leaves, about 1 GB. Each line is a function's
lines, their share of the suite's, its copies, and its name with its type arguments left out. It
needs `rustfilt` (`cargo install rustfilt`), as `benches/diff-loops.py` does.
"""
import argparse
import glob
import os
import re
import subprocess
import sys
from collections import defaultdict

DEFINE = re.compile(r'^define .*?@"?([^"(\s]+)"?\(')


def emit(crate, root):
    """The suite's LLVM IR, built as CI builds it."""
    target = os.path.join(os.environ.get("CARGO_TARGET_DIR", os.path.join(root, "target")), "ir")
    env = dict(os.environ, CARGO_INCREMENTAL="0", CARGO_TARGET_DIR=target)
    command = ["cargo", "rustc", "--all-features", "-p", crate, "--test", "randomized", "--"]
    command += ["--emit=llvm-ir", "-C", "codegen-units=1", "-C", "debuginfo=0"]
    result = subprocess.run(command, cwd=root, env=env, capture_output=True, text=True)
    if result.returncode != 0:
        sys.exit(result.stderr[-3000:])
    found = glob.glob(os.path.join(target, "debug", "**", "randomized-*.ll"), recursive=True)
    if not found:
        sys.exit(f"no randomized-*.ll under {target}")
    # cargo keeps a crate's own under a folder of its name; the newest otherwise.
    found = [path for path in found if f"{os.sep}{crate}{os.sep}" in path] or found
    return max(found, key=os.path.getmtime)


def count(path):
    """Each symbol's lines, from its `define` to its closing brace."""
    lines_of = defaultdict(int)
    name = None
    with open(path, errors="replace") as f:
        for line in f:
            if name is None:
                m = DEFINE.match(line)
                if m:
                    name, lines = m[1], 1
            else:
                lines += 1
                if line.startswith("}"):
                    lines_of[name] += lines
                    name = None
    return lines_of


def generic(name):
    """The name without its hash or its type arguments: `Collider<Ball, Vec2>` is `Collider`, and
    `f::<Ball>` is `f`, but `<Ball as Shape>::support` stays."""
    name = re.sub(r"::h[0-9a-f]{16}$", "", name)
    out = []
    i, n = 0, len(name)

    def skip(j):
        depth = 0
        while j < n:
            if name[j] == "<":
                depth += 1
            elif name[j] == ">" and name[j - 1] != "-":
                depth -= 1
                if depth == 0:
                    return j + 1
            j += 1
        return n

    while i < n:
        if name[i] == "<":
            before = name[i - 1] if i else ""
            if before.isalnum() or before == "_":
                i = skip(i)
                continue
            if name[i - 2 : i] == "::":
                i = skip(i)
                # The turbofish's own `::`.
                while out and out[-1] == ":":
                    out.pop()
                continue
        out.append(name[i])
        i += 1
    return "".join(out)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("crate", choices=["auburn2d", "auburn3d"])
    parser.add_argument("--top", type=int, default=40, help="how many functions to print")
    parser.add_argument("--grep", help="only the functions whose name matches this regex")
    args = parser.parse_args()

    root = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True
    ).stdout.strip()
    lines_of = count(emit(args.crate, root))
    symbols = list(lines_of)
    names = subprocess.run(
        ["rustfilt"], input="\n".join(symbols), capture_output=True, text=True, check=True
    ).stdout.split("\n")

    total = defaultdict(lambda: [0, 0])
    for symbol, name in zip(symbols, names):
        entry = total[generic(name)]
        entry[0] += lines_of[symbol]
        entry[1] += 1
    everything = sum(lines for lines, _ in total.values())
    print(f"{everything} lines in {sum(copies for _, copies in total.values())} functions")
    shown = [
        (name, lines, copies)
        for name, (lines, copies) in total.items()
        if not args.grep or re.search(args.grep, name)
    ]
    if args.grep:
        matched = sum(lines for _, lines, _ in shown)
        print(f"{matched} lines match, {100 * matched / everything:.1f}%")
    print(f"{'lines':>9} {'share':>6} {'copies':>6}  function")
    for name, lines, copies in sorted(shown, key=lambda entry: -entry[1])[: args.top]:
        print(f"{lines:9} {100 * lines / everything:5.1f}% {copies:6}  {name}")


if __name__ == "__main__":
    main()
