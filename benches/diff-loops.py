#!/usr/bin/env python3
"""Which of the benchmarks' loops a change moved, and how.

Builds the assembly of the benchmarks, the basic pairs' `queries2d` and `queries3d`, the
segments' and capsules' `segments2d` and `segments3d`, the basic pairs held in an enum's
`enums2d` and `enums3d`, and a polyhedron's `polyhedra3d`, for two versions of the code, finds
the loop that times each benchmark, and diffs each with the other version's:

    python3 benches/diff-loops.py                    # the working tree against main
    python3 benches/diff-loops.py HEAD~1 HEAD        # two commits
    python3 benches/diff-loops.py --bench 2d --diff  # 2D only, and print the diffs
    python3 benches/diff-loops.py --toolchain stable # built by rustup's stable

A loop is criterion's `Bencher::iter`, with the query inlined into it as the benchmark has it.
It is found from the pair's function `queries`, through the calls and vtables that lead to it,
as LLVM merges loops whose code is the same and keeps one of them. Each one is compared with
its blocks numbered in the order they come, the numbers of its other labels taken out, and its
constants, and so is each function it calls that is in the benchmark's assembly: auburn's
generic functions are, as the benchmark instantiates them, but functions that aren't generic
are in auburn's own object code, and so are std's and criterion's. A loop is named by the
types of its pair, so `polyhedra3d`'s ramp and rock, two kinds of `Poly3d`, share theirs, as
`poly`.

The loops go into `target/loops/<base|head>/<id>.s`, by benchmark id, each followed by the
functions it calls, for `diff -r` or `llvm-mca`. A commit's assembly is kept in
`target/loops/<commit>/`, so a second run against it only builds the other side. Reads x86-64
ELF assembly, as on Linux, and needs `rustfilt` (`cargo install rustfilt`).
"""

import argparse
import collections
import difflib
import io
import os
import re
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "loops"
BENCHES = ("queries2d", "queries3d", "segments2d", "segments3d", "enums2d", "enums3d",
           "polyhedra3d")
TOOLCHAIN = None  # rustup's default, or the one `--toolchain` names

LABEL = re.compile(r"^([^\s:#][^\s:]*):")
TOKEN = re.compile(r"[A-Za-z_.$][\w.$]*")
FUNCTION_TYPE = re.compile(r"^\s*\.type\s+([^,\s]+),@function")
FUNCTION_END = re.compile(r"^\.Lfunc_end(\d+):")
CONSTANT = re.compile(r"^\.L(?:CPI|JTI)(\d+)_\d+$")
INSIDE = re.compile(r"^\.L(?:BB|tmp|func_begin|exception|cst_|ttbase)")
DATA = {".byte", ".short", ".value", ".long", ".int", ".quad", ".octa", ".zero", ".ascii",
        ".asciz", ".string", ".uleb128", ".sleb128"}
SKIP = re.compile(r"^\s*(\.cfi_|\.Ltmp\d+:|\.Lfunc_begin\d+:)")
COMMENT = re.compile(r"(^|\s+)#.*$")
BLOCK = re.compile(r"\.LBB\d+_\d+")
BLOCK_LABEL = re.compile(r"^(\.LBB\d+_\d+):")
NUMBERS = [
    (re.compile(r"\.L(CPI|JTI)\d+_(\d+)"), r".L\1_\2"),
    (re.compile(r"\.Ltmp\d+"), ".Ltmp"),
    (re.compile(r"\.L__unnamed_\d+"), ".L__unnamed"),
    (re.compile(r"(\.L)?anon\.[0-9a-f]+\.\d+"), "anon"),
    (re.compile(r"GCC_except_table\d+"), "GCC_except_table"),
    (re.compile(r"\.llvm\.\d+"), ""),
]
LOOP = re.compile(r"^<criterion::bencher::Bencher(<[^>]*>)?>::iter::<")
# The type that holds a benchmark's pairs, as auburn's, and what the pair's id says of it.
# `in_enum`, a game's own enum, held 3D's before `Shape3d`, for a diff against a commit before it.
HOLDERS = [("auburn::Of<", ""), ("in_shape2d::Of<", "/Shape2d"), ("in_shape3d::Of<", "/Shape3d"),
           ("in_hitbox::Of<", "/Hitbox"), ("in_enum::Of<", "/enum")]
QUERY_BY_ANSWER = [
    (re.compile(r"^bool$"), "collides"),
    (re.compile(r"^core::option::Option<.*::Vec[23]>$"), "penetrates"),
    (re.compile(r"^core::option::Option<f32>$"), "toi"),
    (re.compile(r"^core::option::Option<.*::CastHit>$"), "cast"),
    (re.compile(r"^core::option::Option<\(f32, f32\)>$"), "toi_and_exit"),
]


def fail(message):
    sys.exit(f"diff-loops: {message}")


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout.strip()


def toolchain():
    """`+toolchain` for cargo and rustc, if one is asked for."""
    return [f"+{TOOLCHAIN}"] if TOOLCHAIN else []


def newest(target, crate):
    built = sorted(target.glob(f"**/{crate}-*.s"), key=lambda path: path.stat().st_mtime)
    if not built:
        fail(f"cargo built no assembly for {crate} in {target}")
    return built[-1]


def build(source, target, bench):
    """The assembly of `bench`, and of the auburn crate it times, built from the workspace at
    `source` into `target`. Every crate of the build writes its assembly, so that auburn's is
    that of the build the benchmark links. These `RUSTFLAGS` stand in for any in cargo's
    configuration, as cargo's own do."""
    env = {k: v for k, v in os.environ.items() if k != "CARGO_ENCODED_RUSTFLAGS"}
    env["RUSTFLAGS"] = " ".join(filter(None, [env.get("RUSTFLAGS"), "--emit=asm",
                                              "-C symbol-mangling-version=v0"]))
    subprocess.run(
        ["cargo", *toolchain(), "build", "--quiet", "-p", "auburn-benches", "--bench", bench,
         "--profile", "bench", "--target-dir", str(target)],
        cwd=source, env=env, check=True)
    return [newest(target, bench), newest(target, f"auburn{bench[-2:]}")]


def exists_at(commit, bench):
    return subprocess.run(["git", "cat-file", "-e", f"{commit}:benches/{bench}.rs"],
                          cwd=ROOT, capture_output=True).returncode == 0


def assembly_at(ref, benches):
    """Each bench's assembly at a commit, built in a directory of its own, as cargo takes two
    checkouts of one workspace that share a target directory for the same. A bench that the
    commit doesn't have has none."""
    try:
        commit = git("rev-parse", "--verify", f"{ref}^{{commit}}")
    except subprocess.CalledProcessError:
        fail(f"no commit {ref}")
    benches = [bench for bench in benches if exists_at(commit, bench)]
    cache = WORK / (commit[:12] + (f"-{TOOLCHAIN}" if TOOLCHAIN else ""))
    # A build by another rustc is another build.
    rustc = subprocess.run(["rustc", *toolchain(), "-vV"], cwd=ROOT, check=True,
                           capture_output=True, text=True).stdout
    if not (cache / "rustc").exists() or (cache / "rustc").read_text() != rustc:
        shutil.rmtree(cache, ignore_errors=True)
    files = {bench: [cache / f"{bench}.s", cache / f"{bench}-auburn.s"] for bench in benches}
    missing = [bench for bench in benches if not all(path.exists() for path in files[bench])]
    if missing:
        source, target = cache / "source", cache / "target"
        shutil.rmtree(source, ignore_errors=True)
        archive = subprocess.run(["git", "archive", commit], cwd=ROOT, check=True,
                                 capture_output=True).stdout
        with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
            tar.extractall(source, filter="data")
        for bench in missing:
            print(f"building {bench} at {ref} ({commit[:12]})", file=sys.stderr)
            for built, path in zip(build(source, target, bench), files[bench]):
                shutil.copy(built, path)
        shutil.rmtree(source)
        shutil.rmtree(target)
        (cache / "rustc").write_text(rustc)
    return files


def assembly_of_working_tree(benches):
    target = WORK / ("working-tree" + (f"-{TOOLCHAIN}" if TOOLCHAIN else ""))
    files = {}
    for bench in benches:
        print(f"building {bench} in the working tree", file=sys.stderr)
        files[bench] = build(ROOT, target, bench)
    return files


class Asm:
    """A benchmark's assembly and auburn's: their functions and data, and what each refers to.
    An object is its file's index and its name there, as each file has local labels of its own.
    A name that a file refers to and doesn't define is another file's."""

    def __init__(self, paths):
        self.objects = {}  # (file, raw name) -> (start, end)
        self.number = {}  # a function -> its number
        self.constants = collections.defaultdict(list)  # (file, number) -> [(start, end)]
        self.raw, self.text = [], []
        for path in paths:
            self.parse(path)
        defined = {}
        for key in self.objects:
            if not key[1].startswith(".L"):
                defined.setdefault(key[1], key)
        self.name = {key: COMMENT.sub("", self.text[key[0]][start]).rstrip()[:-1]
                     for key, (start, _) in self.objects.items()}
        self.refs = {}
        for key, (start, end) in self.objects.items():
            file = key[0]
            tokens = set()
            for line in self.raw[file][start + 1:end]:
                tokens.update(TOKEN.findall(COMMENT.sub("", line)))
            refs = {(file, t) if (file, t) in self.objects else defined.get(t) for t in tokens}
            self.refs[key] = refs - {None, key}

    def parse(self, path):
        """Each object is a function, from its label to its `.Lfunc_end`, or data, from its
        label through the data directives after it. A function's constants and jump tables
        are data of their own, numbered by the function's number."""
        file = len(self.raw)
        raw = path.read_text().splitlines()
        try:
            text = subprocess.run(["rustfilt"], input="\n".join(raw), check=True,
                                  capture_output=True, text=True).stdout.splitlines()
        except FileNotFoundError:
            fail("needs rustfilt: cargo install rustfilt")
        if len(text) != len(raw):
            fail("rustfilt changed the number of lines")
        self.raw.append(raw)
        self.text.append(text)
        functions = {m.group(1) for line in raw if (m := FUNCTION_TYPE.match(line))}
        current = None  # (raw name, start, is a function)
        for i, line in enumerate(raw):
            if current and not current[2]:
                directive = line.split(None, 1)[0] if line.strip() else ""
                if not (directive in DATA or line.lstrip().startswith("#")):
                    name, start, _ = current
                    if m := CONSTANT.match(name):
                        self.constants[file, int(m.group(1))].append((start, i))
                    else:
                        self.objects[file, name] = (start, i)
                    current = None
            if m := FUNCTION_END.match(line):
                if current and current[2]:
                    self.objects[file, current[0]] = (current[1], i)
                    self.number[file, current[0]] = int(m.group(1))
                current = None
                continue
            m = LABEL.match(line)
            if not m or INSIDE.match(m.group(1)):
                continue
            name = m.group(1)
            if name in functions:
                current = (name, i, True)
            elif not (current and current[2]):
                current = (name, i, False)

    def is_function(self, key):
        return key in self.number

    def reach(self, start, through=lambda key: True):
        """The objects that `start` refers to, directly or through others that `through`
        lets it."""
        seen, todo = {start}, [start]
        while todo:
            for ref in self.refs[todo.pop()]:
                if ref not in seen:
                    seen.add(ref)
                    if through(ref):
                        todo.append(ref)
        seen.discard(start)
        return seen

    def code(self, key):
        """A function's code, and its constants, with its blocks numbered in the order they
        come, and the numbers of its other labels taken out. LLVM's numbers of the blocks
        aren't in the order they come, and the same code can have other ones: across #87, 3D
        box–box `collides` under `Transform3d` had a block 65 where it had a 66."""
        file = key[0]
        start, end = self.objects[key]
        lines = list(self.text[file][start + 1:end])
        for c_start, c_end in self.constants.get((file, self.number[key]), []):
            lines += self.text[file][c_start:c_end]
        lines = [COMMENT.sub("", line).rstrip() for line in lines if not SKIP.match(line)]
        blocks = {}
        for line in lines:
            if m := BLOCK_LABEL.match(line):
                blocks[m.group(1)] = f".LBB_{len(blocks)}"
        out = []
        for line in lines:
            line = BLOCK.sub(lambda m: blocks.setdefault(m.group(0), f".LBB_{len(blocks)}"),
                             line)
            for pattern, replacement in NUMBERS:
                line = pattern.sub(replacement, line)
            if line:
                out.append(line)
        return out


def generic_args(name, at):
    """The generic arguments of the `<` at `name[at]`, split at its own commas."""
    depth, start, args = 0, at + 1, []
    for i in range(at, len(name)):
        c = name[i]
        if c in "<([":
            depth += 1
        elif c in ")]" or (c == ">" and name[i - 1] != "-"):
            depth -= 1
            if depth == 0:
                args.append(name[start:i].strip())
                return args
        elif c == "," and depth == 1:
            args.append(name[start:i].strip())
            start = i + 1
    raise ValueError(f"unbalanced generics in {name}")


def args_after(name, prefix):
    at = name.find(prefix)
    return None if at < 0 else generic_args(name, at + len(prefix) - 1)


def closure_number(name):
    m = re.search(r"::\{closure#(\d+)\}$", name)
    return m and int(m.group(1))


def shape(type_name):
    return re.sub(r"[23]d$", "", type_name.rsplit("::", 1)[-1].lower())


def loops(asm, bench):
    """Each benchmark's loop, by id.

    Each kind of pair has a function `queries`, which `compare`s the five queries, and each
    `Bencher::iter` that it reaches, through the calls and vtables that lead to one, is one of
    their loops. The type that holds auburn's pairs, the first that `queries` takes, names the
    shapes and the transformation, by `HOLDERS`. The loop's answer says which query it times.
    auburn's and parry's are closures of `queries`, auburn's first, and a formula's is a closure
    of `by_pair` or `moving`. They are the bench's own, or of the harness that the benches of a
    dimension share, `pairs2d` or `pairs3d`."""
    found = {}
    dim = bench[-2:]
    harness = rf"{bench}::(?:pairs{dim}::)?"
    anchor, closure = re.compile(harness + r"queries::<"), re.compile(harness + r"queries<")
    formula = re.compile(harness + r"(?:by_pair|moving)<")
    anchors = [(key, name) for key, name in asm.name.items()
               if asm.is_function(key) and anchor.match(name)]
    if not anchors:
        fail(f"no function {bench}::queries, to find the loops from: inlined?")
    for anchor, name in anchors:
        holder = args_after(name, "queries::<")[0]
        prefix, held = next((prefix, held) for prefix, held in HOLDERS if prefix in holder)
        a, b, transformation = args_after(holder, prefix)
        pair = f"{shape(a)}-{shape(b)}/{transformation.rsplit('::', 1)[-1]}{held}"
        by_query = collections.defaultdict(lambda: ([], []))
        for loop in asm.reach(anchor, lambda key: not LOOP.match(asm.name[key])):
            if not LOOP.match(asm.name[loop]):
                continue
            answer, routine = args_after(asm.name[loop], "::common::run<")
            query = next((q for pattern, q in QUERY_BY_ANSWER if pattern.match(answer)), None)
            if not query:
                fail(f"no query answers {answer}")
            closures, formulas = by_query[query]
            if closure.match(routine):
                closures.append((closure_number(routine), loop))
            elif not formula.match(routine):
                fail(f"can't tell whose loop {asm.name[loop]} is")
            elif " fn(" not in routine:
                # A missing formula is a `None` of a function's type, never timed.
                formulas.append(loop)
        for query in [q for _, q in QUERY_BY_ANSWER]:
            closures, formulas = by_query[query]
            id = f"{dim}/{query}/{pair}"
            if len(closures) != 2 or len(formulas) > 1:
                fail(f"{id} reaches {len(closures)} loops of auburn and parry, and "
                     f"{len(formulas)} of formulas")
            (_, found[f"{id}/auburn"]), (_, found[f"{id}/parry"]) = sorted(closures)
            if formulas:
                found[f"{id}/formula"] = formulas[0]
    return found


def instructions(code):
    return [line.split(None, 1) for line in code
            if line.startswith("\t") and not line.lstrip().startswith(".")]


def how(old, new):
    """How a loop's code changed, in a few words."""
    a, b = instructions(old), instructions(new)
    words = [f"{len(a)} → {len(b)} instructions"]
    for what, test in [("jumps", lambda m: m.startswith("j") and m != "jmp"),
                       ("calls", lambda m: m.startswith("call"))]:
        x, y = (sum(test(i[0]) for i in code) for code in (a, b))
        if x != y:
            words.append(f"{x} → {y} {what}")
    mnemonics_a = collections.Counter(i[0] for i in a)
    mnemonics_b = collections.Counter(i[0] for i in b)
    more, fewer = mnemonics_b - mnemonics_a, mnemonics_a - mnemonics_b
    if more or fewer:
        delta = sorted([(n, f"+{n} {m}") for m, n in more.items()]
                       + [(n, f"−{n} {m}") for m, n in fewer.items()], reverse=True)
        words.append(" ".join(d for _, d in delta[:8]) + (" …" if len(delta) > 8 else ""))
    elif a == b:
        pass
    elif collections.Counter(map(tuple, a)) == collections.Counter(map(tuple, b)):
        words.append("the same instructions in another order")
    else:
        words.append("the same instructions but for their operands")
    for what, kind in [("constants", DATA), ("alignment", {".p2align", ".prefalign"})]:
        x, y = ([line for line in code if line.split(None, 1)[0] in kind] for code in (old, new))
        if x != y:
            words.append(f"other {what}")
    return ", ".join(words)


def listing(asm, loop):
    """A loop's code, then each function it calls, of those in the benchmark's assembly or
    auburn's, by name."""
    sections = {"": asm.code(loop)}
    for name, key in sorted((asm.name[r], r) for r in asm.reach(loop, asm.is_function)
                            if asm.is_function(r)):
        sections[name if name not in sections else f"{name}, again"] = asm.code(key)
    return sections


def text(sections):
    lines = []
    for name, code in sections.items():
        if name:
            lines += ["", f"# {name}"]
        lines += code
    return [line + "\n" for line in lines]


def main():
    parser = argparse.ArgumentParser(
        description="Which of the benchmarks' loops a change moved, and how.")
    parser.add_argument("base", nargs="?", default="main", help="a commit (default: main)")
    parser.add_argument("head", nargs="?", help="a commit (default: the working tree)")
    parser.add_argument("--bench", choices=["2d", "3d"], help="only this dimension's")
    parser.add_argument("--diff", action="store_true", help="print each change's diff")
    parser.add_argument("--toolchain", help="build with this rustup toolchain, such as stable")
    args = parser.parse_args()
    global TOOLCHAIN
    TOOLCHAIN = args.toolchain
    benches = [bench for bench in BENCHES if not args.bench or bench.endswith(args.bench)]
    head_name = args.head or "the working tree"

    base = assembly_at(args.base, benches)
    head = assembly_at(args.head, benches) if args.head else assembly_of_working_tree(benches)

    for side in ("base", "head"):
        shutil.rmtree(WORK / side, ignore_errors=True)
    for bench in benches:
        if bench not in base and bench not in head:
            continue
        old, new = (Asm(files[bench]) if bench in files else None for files in (base, head))
        old_loops, new_loops = (loops(asm, bench) if asm else {} for asm in (old, new))
        same, changed, calls_changed, only = [], [], [], []
        for id in sorted(old_loops.keys() | new_loops.keys()):
            a = old_loops.get(id) and listing(old, old_loops[id])
            b = new_loops.get(id) and listing(new, new_loops[id])
            for side, sections in (("base", a), ("head", b)):
                if sections:
                    path = WORK / side / f"{id}.s"
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text("".join(text(sections)))
            if not (a and b):
                only.append(f"{id}: only in {args.base if a else head_name}")
                continue
            if a == b:
                same.append(id)
                continue
            calls = [name for name in sorted((a.keys() | b.keys()) - {""}, key=len)
                     if a.get(name) != b.get(name)]
            if len(calls) == 1:
                calls = f"calls {calls[0]}, which changed"
            elif calls:
                calls = f"calls {len(calls)} functions that changed, such as {calls[0]}"
            if a[""] != b[""]:
                changed.append(f"{id}: {how(a[''], b[''])}" + (f"; {calls}" if calls else ""))
            else:
                calls_changed.append(f"{id}: {calls}")
            if args.diff:
                sys.stdout.writelines(difflib.unified_diff(
                    text(a), text(b), f"{args.base}/{id}", f"{head_name}/{id}"))

        print(f"{bench}, {head_name} against {args.base}: {len(same)} of "
              f"{len(old_loops.keys() | new_loops.keys())} loops the same")
        for title, items in [("changed", changed), ("the same, but what they call changed",
                                                     calls_changed), ("new or gone", only)]:
            if items:
                print(f"  {title}:")
                for item in items:
                    print(f"    {item}")
    print(f"the loops are in {(WORK / 'base').relative_to(ROOT)} and "
          f"{(WORK / 'head').relative_to(ROOT)}, by id")


if __name__ == "__main__":
    main()
