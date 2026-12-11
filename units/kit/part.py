#!/usr/bin/env python3
"""The unit kit, the model's side, for a unit that is part of a kernel module.

Such a unit is one folder, `units/<name>/`, holding `part.toml`, a LexLean project and one model
file. It differs from the units `unit.py` reads in two ways: it has several words, each projected
as its own package, and its test is not an algorithm's numbers but a program of its own
(`units/<name>/test/reference.rs`). `unit.py` does not list it, because it has no `unit.toml`.

    part.py list UNITS_DIR                     the parts, one name a line
    part.py show UNITS_DIR NAME                NAME's values as KEY=VALUE lines
    part.py request UNITS_DIR NAME TARGETS OUT write OUT, the production request for every word
"""
import json
import os
import re
import shlex
import sys
import tomllib


def fail(message):
    sys.exit("part.py: " + message)


def load(units, name):
    path = os.path.join(units, name, "part.toml")
    if not os.path.isfile(path):
        fail(f"no description at {path}")
    with open(path, "rb") as handle:
        part = tomllib.load(handle)
    if part.get("name") != name:
        fail(f"{path}: name is {part.get('name')!r}, the folder is {name!r}")
    if not re.fullmatch(r"[A-Z][A-Za-z0-9]*", part.get("module", "")):
        fail(f"{path}: `module` is not stated")
    roots = part.get("root", [])
    if not roots:
        fail(f"{path}: no word is stated")
    for root in roots:
        if not re.fullmatch(r"[a-z][A-Za-z0-9]*", root.get("word", "")):
            fail(f"{path}: a word is not named")
        if not re.fullmatch(r"[a-z][a-z0-9_]*", root.get("package", "")):
            fail(f"{path}: {root['word']}: its package is not named")
    return part


def roots(part):
    """Each word's full name and package, in the order a request must state them."""
    return sorted((f"KernelUnit.{part['module']}.{root['word']}", root["package"]) for root in part["root"])


def values(part):
    return {
        "UNIT": part["name"],
        "UNIT_IDENT": part["name"].replace("-", "_"),
        "UNIT_MODULE": part["module"],
        "UNIT_SOURCE": f"src/{part['module']}.lex.tex",
        "UNIT_PACKAGES": " ".join(package for _, package in roots(part)),
    }


def request(units, name, targets, out):
    part = load(units, name)
    found = []

    def walk(node):
        if isinstance(node, dict):
            if node.get("id") == "rust-core" and "digest" in node:
                found.append(node["digest"])
            for value in node.values():
                walk(value)
        elif isinstance(node, list):
            for value in node:
                walk(value)

    with open(targets, encoding="utf-8") as handle:
        walk(json.load(handle))
    if len(set(found)) != 1:
        fail(f"{targets}: rust-core's digest is stated {len(set(found))} ways")
    # The request names each root, its package and the target with the digest this LexLean
    # registers for it. It states nothing about certification: that is the result's to say.
    document = {"spec": "lexlean/production-request/2",
                "roots": [{"root": root,
                           "package": {"name": package, "version": "0.1.0"},
                           "targets": [{"id": "rust-core", "digest": found[0]}]}
                          for root, package in roots(part)]}
    with open(out, "w", encoding="utf-8", newline="\n") as handle:
        json.dump(document, handle, separators=(",", ":"))
    print(json.dumps(document))


def main(argv):
    if len(argv) == 3 and argv[1] == "list":
        for name in sorted(os.listdir(argv[2])):
            if os.path.isfile(os.path.join(argv[2], name, "part.toml")):
                load(argv[2], name)
                print(name)
    elif len(argv) == 4 and argv[1] == "show":
        for key, value in values(load(argv[2], argv[3])).items():
            print(f"{key}={shlex.quote(value)}")
    elif len(argv) == 6 and argv[1] == "request":
        request(argv[2], argv[3], argv[4], argv[5])
    else:
        fail("usage: part.py list UNITS | show UNITS NAME | request UNITS NAME TARGETS OUT")


if __name__ == "__main__":
    main(sys.argv)
