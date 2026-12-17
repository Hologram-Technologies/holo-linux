"""python3 plant_test.py: plant.py on a small table and a few calls written here."""
import plant

TABLE = """def entries : List Entry := [
  { name := "puts", pointers := [0], returns := 0, imports := [], globals := 0, run := fun g m c i f a => k_puts m c f (a[0]!) },
  { name := "gives", pointers := [], returns := 32, imports := [], globals := 0, run := fun g m c i f a => k_gives m c f (a[0]!) }
]
"""
out = plant.plant(TABLE)
assert [out.count('name := "%s"' % n) for n in ("puts", "gives", "planted:puts", "planted:gives", "forgets:puts", "forgets:gives")] == [1, 1, 0, 1, 1, 1], out
assert "(match k_puts m c f (a[0]!) with | some (Ran.returned _ v) => some (Ran.returned m v) | r => r) }" in out
assert out.startswith(TABLE[:TABLE.rindex("\n]")]) and out.endswith("}\n]\n") and out.count("},\n") == 4
assert plant.plant("def entries : List Entry := [\n\n]\n") == "def entries : List Entry := [\n\n]\n"
CALL = "0 1000 0 0 - %s 0 1000,0,0,0,0,0 %s"
for ret, words, want in (("5", "00>00", False), ("5", "00>01", True), ("trap:segv", "00>01", False), ("5", "g:20:00:01", True), ("5", "00>00 g:20:00:00", False),
                         ("5", "pre:8:00:01 00>00", True), ("5", "call:1,2,3>4", False), ("5", "imp:f:stub:1,0,0,0,0,0::7 00>00 watched", False)):
    line = "0 1 0 0 %s 0 1,0,0,0,0,0 %s" % (ret, words)
    assert plant.wrote(line) is want, (line, want)
print("plant.py: as expected")
