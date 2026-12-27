"""Uso: python python.py <tarefa> <arquivo>."""
import json
import sys
import time

import numpy as np
import pandas as pd

task, path = sys.argv[1], sys.argv[2]
# Importadas antes do cronômetro, como as bibliotecas dos outros dois.
if task == "alpha":
    import pingouin as pg
if task == "ols_fe":
    import pyfixest as pf

start = time.perf_counter()
df = pd.read_csv(path)
if task == "load_describe":
    check = df["quantidade"].describe()["mean"]
elif task == "group_by":
    check = df.groupby("cidade")["quantidade"].agg(["count", "sum", "mean", "min", "max"]).loc["Natal", "sum"]
elif task == "correlation":
    check = df["idade"].corr(df["quantidade"])
elif task == "alpha":
    check = pg.cronbach_alpha(data=df)[0]
elif task == "ols_fe":
    fit = pf.feols("y ~ x1 + np.log(x2) + C(cat) | fe1 + fe2", df, vcov={"CRV1": "cl"})
    check = fit.se()["x1"]
else:
    sys.exit(f"tarefa sem equivalente em Python: {task}")
print(json.dumps({"work": time.perf_counter() - start, "check": float(check)}))
