"""Casos difíceis, com os mesmos comandos pandas da documentação. Uso: edge.py <dir>."""
import json
import sys

import pandas as pd

directory = sys.argv[1]
with open(f"{directory}/edge.json", encoding="utf-8") as handle:
    got = json.load(handle)

df = pd.read_csv(f"{directory}/edge.csv", dtype={"id": str})
latin = pd.read_csv(f"{directory}/edge-1252.csv", sep=";", decimal=",",
                    encoding="cp1252", usecols=["filial", "qtd"])


def groups(frame, key):
    table = frame.groupby(key)["qtd"].agg(["count", "sum", "mean", "min", "max"])
    return {
        str(name): {stat: None if pd.isna(value) else float(value) for stat, value in row.items()}
        for name, row in table.iterrows()
    }


assert got["rowCount"] == len(df)
assert got["columns"] == df.columns.tolist()
assert got["byId"] == groups(df, "id"), (got["byId"], groups(df, "id"))
assert got["latinColumns"] == latin.columns.tolist()
assert got["latinGroups"] == groups(latin, "filial"), got["latinGroups"]
assert got["describe"]["missing"] == df["qtd"].isna().sum()
# x constante não tem reta: o datastat devolve null em vez de um número sem sentido.
assert got["regression"] == {"slope": None, "intercept": None, "r2": None}, got["regression"]
print("OK (casos difíceis)")
