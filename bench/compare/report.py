"""Uso: report.py <results.jsonl>. Imprime tabelas em Markdown com a mediana das repetições."""
import json
import sys
from collections import defaultdict
from statistics import median

runs = defaultdict(list)
with open(sys.argv[1]) as handle:
    for line in handle:
        r = json.loads(line)
        runs[(r["task"], r["rows"], r["cores"], r["tool"])].append(r)

warnings = []
checks = defaultdict(dict)
table = defaultdict(list)
for (task, rows, cores, tool), group in sorted(runs.items()):
    ok = [r for r in group if not r.get("failed")]
    if not ok:
        table[task].append(f"| {rows} | {cores} | {tool} | falhou | - | - |")
        continue
    checks[(task, rows)][tool] = ok[0]["check"]
    table[task].append(
        f"| {rows} | {cores} | {tool} | {median(r['work'] for r in ok):.3f} | "
        f"{median(r['wall'] for r in ok):.2f} | {max(r['peak_mb'] for r in ok)} |"
    )

for (task, rows), values in checks.items():
    reference = values.get("datastat")
    for tool, value in values.items():
        # A correção de amostra pequena do pyfixest e o otimizador do R diferem um pouco.
        if reference is not None and abs(value - reference) > 1e-2 * max(abs(reference), 1e-9):
            warnings.append(f"- {task} com {rows} linhas: {tool}={value} datastat={reference}")

for task, lines in table.items():
    print(f"### {task}\n")
    print("| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |")
    print("|---|---|---|---|---|---|")
    print("\n".join(lines) + "\n")
if warnings:
    print("### Resultados que não conferem\n\n" + "\n".join(warnings))
