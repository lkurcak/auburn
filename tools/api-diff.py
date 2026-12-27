#!/usr/bin/env python3
"""What a game sees of auburn2d and auburn3d, in the working tree against a tag or a commit: each
public item's path, kind, signature, attributes and docs, and every impl, from rustdoc's JSON,
with every feature and the hidden items. A review asks it whether the releases since the last one
added or changed a public item (`CLAUDE.md`, Reviews).

    python3 tools/api-diff.py v0.7.36            # both crates, against the tag
    python3 tools/api-diff.py v0.7.36 --lines    # and the lines that differ, whole

It exports the other version to `target/api/<commit>/`, builds both versions' JSON there and in
the working tree's own target, and writes each crate's listing beside them, a line an item, for
`diff`: `target/api/<commit>/<crate>.txt` and `target/api/head/<crate>.txt`. Ids and spans are
left out, as they change with the code around an item: an id is the path of what it names.

rustdoc's JSON is unstable, so it is built by the stable toolchain with `RUSTC_BOOTSTRAP=1`, and
its format changes with rustc: this reads format 61, of 1.100. An item that no public module
reaches, as the hidden constants' type, is listed under `?`.
"""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys

CRATES = ["auburn2d", "auburn3d"]
# The keys whose integers are ids. A struct's or a variant's tuple fields are a list of them, where
# a tuple type's are types.
ID_KEYS = {"id", "items", "fields", "impls", "variants", "implementations", "tuple", "root"}
PARTS = ("items", "fields", "impls", "variants", "implementations", "tuple")
# A span as rustc writes it into an attribute's text: `src/lib.rs:6:12: 6:28 (#0)`.
SPAN = re.compile(r"[^\s()\[\]]+\.rs:\d+:\d+: \d+:\d+ \(#\d+\)")


def listing(path):
    doc = json.load(open(path))
    index = {int(k): v for k, v in doc["index"].items()}
    paths = {int(k): v for k, v in doc["paths"].items()}
    names = {}

    def kind_of(item):
        return next(iter(item["inner"]))

    def children(item):
        """The ids an item holds as its parts, in order."""
        found = []

        def walk(x):
            if isinstance(x, dict):
                for k, v in x.items():
                    if k in PARTS and isinstance(v, list):
                        for e in v:
                            if isinstance(e, int):
                                found.append(e)
                            else:
                                walk(e)
                    elif k != "id":
                        walk(v)
            elif isinstance(x, list):
                for e in x:
                    walk(e)

        walk(item["inner"][kind_of(item)])
        return found

    def name_of(i):
        # The path of where it is defined first, which stays as re-exports come and go.
        if i in paths:
            return "::".join(paths[i]["path"])
        return names.get(i, "?")

    def plain(x):
        """`x` with every id as the name it stands for, and no spans."""
        if isinstance(x, dict):
            out = {}
            for k, v in x.items():
                if k in ("span", "crate_id"):
                    continue
                if k == "other" and isinstance(v, str):
                    out[k] = SPAN.sub("_", v)
                elif k == "links":
                    out[k] = {name: name_of(i) for name, i in v.items()}
                elif k in ID_KEYS and isinstance(v, int):
                    out[k] = name_of(v)
                elif k in ID_KEYS and isinstance(v, list):
                    out[k] = [name_of(e) if isinstance(e, int) else plain(e) for e in v]
                else:
                    out[k] = plain(v)
            return out
        if isinstance(x, list):
            return [plain(e) for e in x]
        return x

    def arguments(args):
        if not args or "angle_bracketed" not in args:
            return ""
        shown = []
        for arg in args["angle_bracketed"]["args"]:
            if "lifetime" in arg:
                shown.append(arg["lifetime"])
            elif "type" in arg:
                shown.append(show(arg["type"]))
            else:
                shown.append("_")
        return f"<{', '.join(shown)}>" if shown else ""

    def show(ty):
        """A type as Rust writes it, as far as an impl's name needs."""
        if "resolved_path" in ty:
            return ty["resolved_path"]["path"] + arguments(ty["resolved_path"].get("args"))
        if "generic" in ty:
            return ty["generic"]
        if "primitive" in ty:
            return ty["primitive"]
        if "borrowed_ref" in ty:
            ref = ty["borrowed_ref"]
            return "&" + ("mut " if ref.get("is_mutable") else "") + show(ref["type"])
        if "tuple" in ty:
            return f"({', '.join(show(t) for t in ty['tuple'])})"
        if "slice" in ty:
            return f"[{show(ty['slice'])}]"
        return json.dumps(plain(ty), sort_keys=True)

    def impl_name(item):
        """`impl Shape for Ball`, with a digest of its bounds where it has any, as two blanket
        impls can differ by them alone."""
        inner = item["inner"]["impl"]
        trait = inner.get("trait")
        name = f"impl {show(inner['for'])}"
        if trait:
            name = f"impl {trait['path']}{arguments(trait.get('args'))} for {show(inner['for'])}"
        generics = inner.get("generics") or {}
        if generics.get("params") or generics.get("where_predicates"):
            bounds = json.dumps(plain(generics), sort_keys=True)
            name += f" #{hashlib.md5(bounds.encode()).hexdigest()[:6]}"
        return name

    def visit(i, parent):
        if i not in index or i in names:
            return
        item = index[i]
        kind = kind_of(item)
        if kind == "impl":
            name = f"{parent}::<{impl_name(item)}>"
        elif kind == "use":
            name = f"{parent}::use {item['inner']['use']['name']}"
        else:
            name = f"{parent}::{item['name']}" if parent else item["name"]
        names[i] = name
        if kind == "use":
            # An item of a private module that a public one re-exports is listed where a game
            # sees it.
            use = item["inner"]["use"]
            target = use.get("id")
            if target in index and target not in names:
                if use.get("is_glob"):
                    for child in children(index[target]):
                        visit(child, parent)
                else:
                    visit(target, parent)
            return
        for child in children(item):
            visit(child, name)

    visit(doc["root"], "")
    for i in sorted(index):
        if index[i].get("crate_id", 0) == 0 and i not in names:
            visit(i, "?")

    lines = {}
    for i, name in names.items():
        item = index[i]
        if item.get("crate_id", 0) != 0:
            continue
        if name in lines:
            # Two impls that read the same: told apart by their order.
            name += f" #{sum(other.startswith(name) for other in lines) + 1}"
        lines[name] = {
            "kind": kind_of(item),
            "visibility": item.get("visibility"),
            "signature": plain(item["inner"]),
            "attrs": plain(item.get("attrs")),
            "deprecation": item.get("deprecation"),
            "docs": item.get("docs"),
            "links": plain({"links": item.get("links", {})}),
        }
    return doc["format_version"], lines


def build(crate, directory, target):
    """The crate's JSON, built in `directory` into `target`."""
    env = dict(os.environ, RUSTC_BOOTSTRAP="1", CARGO_TARGET_DIR=target)
    command = ["cargo", "rustdoc", "-p", crate, "--all-features", "--"]
    command += ["-Z", "unstable-options", "--output-format", "json", "--document-hidden-items"]
    result = subprocess.run(command, cwd=directory, env=env, capture_output=True, text=True)
    if result.returncode != 0:
        sys.exit(result.stderr[-3000:])
    return os.path.join(target, "doc", f"{crate}.json")


def write(path, lines):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        for name in sorted(lines):
            f.write(f"{name}\t{json.dumps(lines[name], sort_keys=True)}\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("rev", help="the tag or commit to compare the working tree with")
    parser.add_argument("--lines", action="store_true", help="print the lines that differ")
    args = parser.parse_args()

    root = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True
    ).stdout.strip()
    target = os.environ.get("CARGO_TARGET_DIR", os.path.join(root, "target"))
    # By its commit, as a branch moves.
    commit = subprocess.run(
        ["git", "rev-parse", "--short", f"{args.rev}^{{commit}}"],
        cwd=root,
        capture_output=True,
        text=True,
    )
    if commit.returncode != 0:
        sys.exit(f"no {args.rev}")
    other = os.path.join(target, "api", commit.stdout.strip())
    source = os.path.join(other, "src")
    if not os.path.isdir(source):
        os.makedirs(source)
        archive = subprocess.Popen(["git", "archive", args.rev], cwd=root, stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", source], stdin=archive.stdout, check=True)
        archive.wait()

    differ = False
    for crate in CRATES:
        _, before = listing(build(crate, source, os.path.join(other, "target")))
        version, after = listing(build(crate, root, target))
        write(os.path.join(other, f"{crate}.txt"), before)
        write(os.path.join(target, "api", "head", f"{crate}.txt"), after)
        gone = sorted(set(before) - set(after))
        new = sorted(set(after) - set(before))
        changed = sorted(n for n in set(before) & set(after) if before[n] != after[n])
        print(
            f"{crate}: {len(before)} items at {args.rev}, {len(after)} now (rustdoc's JSON "
            f"{version}): {len(new)} new, {len(gone)} gone, {len(changed)} changed"
        )
        for name in new:
            print(f"  + {name}")
        for name in gone:
            print(f"  - {name}")
        for name in changed:
            parts = [k for k in after[name] if before[name][k] != after[name][k]]
            print(f"  ~ {name}: {', '.join(parts)}")
            if args.lines:
                print(f"    < {json.dumps(before[name], sort_keys=True)}")
                print(f"    > {json.dumps(after[name], sort_keys=True)}")
        differ |= bool(new or gone or changed)
    sys.exit(1 if differ else 0)


if __name__ == "__main__":
    main()
