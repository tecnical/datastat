"""Compara datastat.json com o gabarito do R. Uso: compare.py <dir>."""
import json
import sys
from pathlib import Path

# O optimize do R para em cerca de 1,2e-4; daí a folga da policórica.
TOLERANCE = {"pearson": 1e-9, "alpha": 1e-9, "polychoric": 5e-4, "polychoric_raw": 5e-4}

directory = Path(sys.argv[1])
got = json.loads((directory / "datastat.json").read_text())
reference = json.loads((directory / "reference.json").read_text())

failures = []
checked = 0
worst = dict.fromkeys(TOLERANCE, 0.0)


def flatten(value):
    if isinstance(value, list):
        return [item for part in value for item in flatten(part)]
    return [value]


for name, expected in reference.items():
    for measure, tolerance in TOLERANCE.items():
        ours, theirs = flatten(got[name][measure]), flatten(expected[measure])
        if len(ours) != len(theirs):
            failures.append(f"{name}.{measure}: {len(ours)} valores, R tem {len(theirs)}")
            continue
        for index, (a, b) in enumerate(zip(ours, theirs)):
            checked += 1
            if a is None or abs(a - b) > tolerance:
                failures.append(f"{name}.{measure}[{index}]: datastat={a} R={b}")
            else:
                worst[measure] = max(worst[measure], abs(a - b))

print("maior diferença:", ", ".join(f"{m}={d:.1e}" for m, d in worst.items()))
print("\n".join(failures) if failures else f"OK ({checked} valores)")
sys.exit(1 if failures else 0)
