#!/usr/bin/env python3
"""Times two versions of a benchmark in turns, for a machine that won't go quiet.

    python3 benches/turns.py slide2d                         # the working tree against main
    python3 benches/turns.py slide3d HEAD~1 HEAD             # two commits
    python3 benches/turns.py queries3d --ids 'toi/ball-.*/auburn$'

It builds the benchmark from both, each in a target dir of its own, and times each id in turns: by
the base's binary, by the same once more, and by the head's, for half a second each, then the other
way round, `--rounds` times. A time is that of the fastest twentieth of criterion's samples, in the
best of the rounds, as another process on the same core only ever slows one. It prints, for each id,
the base's time in nanoseconds, its second over its first, the head's time, and that over the base's
first. The second says how much is nothing: within 2% for nearly every id at loads of 34 to 60 on
the server, where criterion's own estimates had the same binary 5 to 20% apart.

`--jobs` ids run at once, on a CPU each. A commit's binary is kept in `target/turns/<commit>/`.
"""

import argparse
import concurrent.futures
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "turns"


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True).stdout


def build(source, target, bench):
    """The binary of `bench`, built from the workspace at `source` into `target`."""
    out = subprocess.run(["cargo", "bench", "-p", "auburn-benches", "--bench", bench, "--no-run",
                          "--message-format", "json"],
                         cwd=source, check=True, stdout=subprocess.PIPE,
                         env={**os.environ, "CARGO_TARGET_DIR": str(target)})
    built = [m["executable"] for m in map(json.loads, out.stdout.splitlines())
             if m.get("executable") and m["target"]["name"] == bench]
    return Path(built[-1])


def binary(version, bench):
    """The binary of `bench` at `version`, a commit, or the working tree where it is `None`."""
    WORK.mkdir(parents=True, exist_ok=True)
    if version is None:
        # Not where cargo leaves it, as a build meanwhile would replace it.
        kept = WORK / f"working-{bench}"
        shutil.copy2(build(ROOT, WORK / "working", bench), kept)
        return kept
    commit = git("rev-parse", "--short=12", f"{version}^{{commit}}").decode().strip()
    kept = WORK / commit / bench
    if not kept.exists():
        source = WORK / commit / "source"
        if not source.exists():
            # Unpacked beside it, so that it is whole once it is there, for two benchmarks at once.
            (WORK / commit).mkdir(exist_ok=True)
            unpacked = Path(tempfile.mkdtemp(dir=WORK / commit))
            with tarfile.open(fileobj=io.BytesIO(git("archive", commit))) as tar:
                tar.extractall(unpacked, filter="data")
            try:
                unpacked.rename(source)
            except OSError:  # Another run had it there first.
                shutil.rmtree(unpacked)
        shutil.copy2(build(source, WORK / commit / "target", bench), kept)
    return kept


def time(program, id, seconds):
    """One run's time of `id`, in nanoseconds: its fastest twentieth of samples."""
    with tempfile.TemporaryDirectory(dir=WORK) as home:
        subprocess.run([program, "--bench", f"^{re.escape(id)}$", "--warm-up-time", "0.1",
                        "--measurement-time", str(seconds), "--nresamples", "1000"],
                       env={**os.environ, "CRITERION_HOME": home}, check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        [sample] = Path(home).glob("**/new/sample.json")
        sample = json.loads(sample.read_text())
    each = sorted(t / n for t, n in zip(sample["times"], sample["iters"]))
    return each[len(each) // 20]


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("bench", help="the benchmark, as `queries2d`")
    parser.add_argument("base", nargs="?", default="main")
    parser.add_argument("head", nargs="?", help="a commit, or the working tree if left out")
    parser.add_argument("--ids", default="/auburn$", help="a regex of the ids to time")
    parser.add_argument("--rounds", type=int, default=8)
    parser.add_argument("--jobs", type=int, default=4, help="how many ids at once")
    parser.add_argument("--seconds", type=float, default=0.5, help="how long each run measures")
    args = parser.parse_args()

    base, head = binary(args.base, args.bench), binary(args.head, args.bench)
    listed = subprocess.run([base, "--list"], check=True, capture_output=True, text=True).stdout
    ids = [line.removesuffix(": benchmark") for line in listed.splitlines()
           if line.endswith(": benchmark")]
    ids = [id for id in ids if re.search(args.ids, id)]
    if not ids:
        sys.exit(f"turns: no id of {args.bench} matches {args.ids}")

    def turns(id):
        runs = [base, base, head]
        best = [float("inf")] * 3
        for turn in range(args.rounds):
            for k in (range(3) if turn % 2 == 0 else reversed(range(3))):
                best[k] = min(best[k], time(runs[k], id, args.seconds))
        return id, best

    wide = max(map(len, ids))
    print(f"{'':{wide}} {'base':>9} {'again':>7} {'head':>9}")
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        for id, (one, again, new) in pool.map(turns, ids):
            print(f"{id:{wide}} {one:9.2f} {again / one:7.3f} {new:9.2f} {new / one:7.3f}",
                  flush=True)


if __name__ == "__main__":
    main()
