"""Compara datastat.json com o gabarito do fixest. Uso: compare.py <dir>."""
import json
import sys
from pathlib import Path

directory = Path(sys.argv[1])
got = json.loads((directory / "datastat.json").read_text())
reference = json.loads((directory / "reference.json").read_text())

failures = []
checked = 0
worst = 0.0


def check(name, ours, theirs):
    global checked, worst
    checked += 1
    if ours is None or theirs is None:
        if ours is not theirs:
            failures.append(f"{name}: datastat={ours} fixest={theirs}")
        return
    difference = abs(ours - theirs) / max(abs(theirs), 1e-4)
    if difference > 1e-6:
        failures.append(f"{name}: datastat={ours} fixest={theirs}")
    else:
        worst = max(worst, difference)


if sorted(got) != sorted(reference):
    failures.append(f"modelos: {sorted(got)} != {sorted(reference)}")
for model, expected in reference.items():
    ours = got.get(model)
    if ours is None:
        continue
    check(f"{model}.n", ours["n"], expected["n"])
    if list(ours["coefficients"]) != list(expected["coefficients"]):
        failures.append(f"{model}: {list(ours['coefficients'])} != {list(expected['coefficients'])}")
        continue
    for name, values in expected["coefficients"].items():
        for label, a, b in zip(("estimate", "se", "p"), ours["coefficients"][name], values):
            check(f"{model}.{name}.{label}", a, b)
    for key in ("r2", "adjR2", "withinR2"):
        check(f"{model}.{key}", ours[key], expected.get(key))

print(f"maior diferença relativa: {worst:.1e}")
print("\n".join(failures) if failures else f"OK ({checked} valores)")
sys.exit(1 if failures else 0)
