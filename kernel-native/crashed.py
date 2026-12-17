#!/usr/bin/env python3
"""Which calls were left out because the original crashed on the sample, per function, so that none is silent.

    python3 crashed.py WORK      reads WORK/*/calls/*.calls and WORK/*/agree.out, writes WORK/*/crashed, prints the totals

A call whose original crashed is never compared: judge.lex gives it neither an agreement nor a difference, and counts
it as no claim where the function has callees. WORK/UNIT/crashed is JSON: `functions`, each with its calls, those that
crashed and where (see KINDS), and `added_flag`, the flag the original was compiled with and its own command lacks.
"""
import collections
import glob
import json
import os
import re
import sys

KINDS = {"null": "through a null pointer, or a small number taken for one", "wild": "through random bytes taken for a pointer",
         "denied": "on memory that may not be used so", "unmapped": "at an address with no memory", "unsaid": "where is not recorded"}


def unit(folder):
    """What one unit's folder says: {"functions": {name: {"calls", "crashed", "where"}}, "added_flag"}."""
    functions = {}
    for path in sorted(glob.glob(os.path.join(folder, "calls", "*.calls"))):
        calls, where = 0, collections.Counter()
        for line in open(path, errors="replace"):
            words = line.split()
            if len(words) < 5:
                continue
            calls += 1
            if words[4] == "trap:segv":
                said = next((w.split(":")[1] for w in words if w.startswith("fault:")), "unsaid")
                where[said if said in KINDS else "unsaid"] += 1
        if where:
            functions[os.path.basename(path)[:-len(".calls")]] = {"calls": calls, "crashed": sum(where.values()), "where": dict(sorted(where.items()))}
    flag, out = None, os.path.join(folder, "agree.out")
    if os.path.exists(out):
        m = re.search(r"^the original is compiled with (-\S+), which this unit's own command does not have$", open(out, errors="replace").read(), re.M)
        flag = m.group(1) if m else None
    return {"functions": functions, "added_flag": flag}


def every_call(found):
    """The functions of which no call is left."""
    return sorted(n for n, f in found["functions"].items() if f["crashed"] == f["calls"])


def main(work):
    where, lost, crashed, some, flagged, caught = collections.Counter(), [], 0, 0, {}, [0, 0]
    for folder in sorted(glob.glob(os.path.join(work, "*"))):
        if not os.path.isdir(folder):
            continue
        found = unit(folder)
        with open(os.path.join(folder, "crashed"), "w") as out:
            out.write(json.dumps(found, sort_keys=True, indent=1) + "\n")
        for f in found["functions"].values():
            where.update(f["where"])
            crashed += f["crashed"]
            some += 1
        lost += [(n, found["functions"][n]["where"]) for n in every_call(found)]
        if found["added_flag"]:
            flagged[found["added_flag"]] = flagged.get(found["added_flag"], 0) + 1
            planted = os.path.join(folder, "planted")
            if os.path.exists(planted):
                caught[not open(planted).read().startswith("caught")] += 1
    print("calls not compared because the original crashed on the sample: %d, in %d functions; functions that lost every call: %d" % (crashed, some, len(lost)))
    for kind, n in where.most_common():
        print("  crashed %s: %d" % (KINDS[kind], n))
    for name, at in sorted(lost):
        print("every call crashed: %s (%s)" % (name, ", ".join("%s %d" % kv for kv in at.items())))
    for flag, n in sorted(flagged.items()):
        print("compared with a flag they are not built with, %s: %d units; planted defects in them: caught %d, missed %d" % (flag, n, caught[0], caught[1]))


if __name__ == "__main__":
    main(sys.argv[1])
