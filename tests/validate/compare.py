"""Recalcula com pandas e compara. Uso: compare.py <csv> <resultado.json>."""
import json
import math
import sys

import numpy as np
import pandas as pd

df = pd.read_csv(sys.argv[1])
with open(sys.argv[2]) as handle:
    got = json.load(handle)

failures = []
checked = 0


def check(name, actual, expected):
    global checked
    checked += 1
    if actual is None or not math.isclose(actual, float(expected), rel_tol=1e-9, abs_tol=1e-12):
        failures.append(f"{name}: datastat={actual} pandas={expected}")


for column, stats in got["describe"].items():
    series = df[column]
    expected = series.describe()
    check(f"{column}.count", stats["count"], expected["count"])
    check(f"{column}.missing", stats["missing"], series.isna().sum())
    for ours, theirs in [("mean", "mean"), ("std", "std"), ("min", "min"), ("q1", "25%"),
                         ("median", "50%"), ("q3", "75%"), ("max", "max")]:
        check(f"{column}.{ours}", stats[ours], expected[theirs])

grouped = df.groupby("cidade")["quantidade"].agg(["count", "sum", "mean", "min", "max"])
if list(got["groupBy"]) != list(grouped.index):
    failures.append(f"grupos: {list(got['groupBy'])} != {list(grouped.index)}")
for city, row in grouped.iterrows():
    for stat in ["count", "sum", "mean", "min", "max"]:
        check(f"{city}.{stat}", got["groupBy"][city][stat], row[stat])

check("correlation", got["correlation"], df["idade"].corr(df["quantidade"]))
pairs = df[["idade", "quantidade"]].dropna()
slope, intercept = np.polyfit(pairs["idade"], pairs["quantidade"], 1)
check("slope", got["regression"]["slope"], slope)
check("intercept", got["regression"]["intercept"], intercept)
check("r2", got["regression"]["r2"], pairs["idade"].corr(pairs["quantidade"]) ** 2)

print("\n".join(failures) if failures else f"OK ({checked} valores)")
sys.exit(1 if failures else 0)
