"""python3 crashed_test.py: crashed.py on a small folder written here."""
import contextlib
import io
import json
import os
import tempfile

import crashed

ROW = "0 1 0 0 %s 0 1,0,0,0,0,0 00>00%s\n"
with tempfile.TemporaryDirectory() as work:
    calls = os.path.join(work, "p00-1", "calls")
    os.makedirs(calls)
    for name, rows in {"lost": [("trap:segv", " fault:null:8"), ("trap:segv", " fault:wild:0")], "part": [("trap:segv", ""), ("5", ""), ("trap:ill", "")],
                       "well": [("5", ""), ("6", " imp:f:stub:0,0,0,0,0,0::0")]}.items():
        with open(os.path.join(calls, name + ".calls"), "w") as out:
            out.write("".join(ROW % r for r in rows))
    with open(os.path.join(work, "p00-1", "agree.out"), "w") as out:
        out.write("the original is compiled with -fkept, which this unit's own command does not have\nlost: agree 0, differ 0, no claim 2\n")
    with open(os.path.join(work, "p00-1", "planted"), "w") as out:
        out.write("caught part\n")
    os.makedirs(os.path.join(work, "p00-2"))
    said = io.StringIO()
    with contextlib.redirect_stdout(said):
        crashed.main(work)
    found = json.load(open(os.path.join(work, "p00-1", "crashed")))
assert found == {"added_flag": "-fkept", "functions": {"lost": {"calls": 2, "crashed": 2, "where": {"null": 1, "wild": 1}},
                                                       "part": {"calls": 3, "crashed": 1, "where": {"unsaid": 1}}}}, found
assert crashed.every_call(found) == ["lost"]
said = said.getvalue()
for line in ("crashed on the sample: 3, in 2 functions; functions that lost every call: 1\n", "every call crashed: lost (null 1, wild 1)\n",
             "not built with, -fkept: 1 units; planted defects in them: caught 1, missed 0\n"):
    assert line in said, (line, said)
print("crashed.py: as expected")
