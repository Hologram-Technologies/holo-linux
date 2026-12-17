#!/usr/bin/env python3
"""The planted defects: what a comparison must see as a difference, or it sees nothing.

    python3 plant.py Table.lean           adds two wrong models beside every model of the table
    python3 plant.py --wrote CALLS        prints the calls in which the original returned and left some memory changed

`planted:NAME` is NAME with bit 0 of what it returns flipped. `forgets:NAME` is NAME with every write lost: it returns
what NAME returns and leaves memory as it was given, so each call of the second kind above must differ.
"""
import re
import sys


def plant(text):
    """The table with its wrong models."""
    rows = re.findall(r'^  \{ name := "([^"]+)", (.*?returns := (\d+), .*?)run := fun g m c i f a => (.*) \},?$', text, re.M)
    wrong = ['  { name := "planted:%s", %srun := fun g m c i f a => (match %s with | some (Ran.returned m2 v) => some (Ran.returned m2 (v ^^^ 1)) | r => r) }' % (name, middle, body)
             for name, middle, returns, body in rows if int(returns) > 0]
    wrong += ['  { name := "forgets:%s", %srun := fun g m c i f a => (match %s with | some (Ran.returned _ v) => some (Ran.returned m v) | r => r) }' % (name, middle, body)
              for name, middle, returns, body in rows]
    if not wrong:
        return text
    text = text.rstrip()
    assert text.endswith("]")
    return text[:-1].rstrip() + ",\n" + ",\n".join(wrong) + "\n]\n"


def wrote(line):
    """Whether a call's record shows a returned original and a byte of compared memory that changed."""
    words = line.split()
    if len(words) < 7 or words[4].startswith("trap:"):
        return False
    for word in words[7:]:
        parts = word.split(":")
        if parts[0] in ("g", "pre") and len(parts) == 4:
            if parts[2] != parts[3]:
                return True
        elif len(parts) == 1 and word.count(">") == 1:
            before, after = word.split(">")
            if before != after:
                return True
    return False


def main(argv):
    if argv[0] == "--wrote":
        sys.stdout.writelines(line for line in open(argv[1], encoding="utf-8") if wrote(line))
        return
    text = open(argv[0], encoding="utf-8").read()
    with open(argv[0], "w", encoding="utf-8", newline="\n") as out:
        out.write(plant(text))


if __name__ == "__main__":
    main(sys.argv[1:])
