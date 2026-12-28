#!/bin/sh
# Comparação datastat x Python x R. No host, na raiz do repositório:
#   sh bench/compare/run.sh          rodada completa (só com a máquina livre)
#   sh bench/compare/run.sh smoke    10 mil linhas, 1 repetição, para conferir os scripts
set -eu
if [ "${1:-}" = smoke ]; then
    reps=1
    general=10000 survey=10000 panel=10000
else
    reps=3
    general="100000 1000000 10000000" survey="10000 100000" panel="100000 1000000 10000000"
fi
export MSYS_NO_PATHCONV=1
out=bench/data/compare
mkdir -p "$out"
: >"$out/results.jsonl"
docker compose build php85 python r

# Os dados ficam em um volume, para o disco do host não distorcer os tempos.
docker compose run --rm -T bench-data sh -c "
    rm -f /data/*.csv
    for n in $general; do php bench/compare/generate.php general \$n /data/general-\$n.csv; done
    for n in $survey; do php bench/compare/generate.php survey \$n /data/survey-\$n.csv; done
    for n in $panel; do php bench/compare/generate.php panel \$n /data/panel-\$n.csv; done"

for pair in datastat:bench-data python:python r:r; do
    tool=${pair%:*}
    service=${pair#*:}
    docker compose run --rm -T -v datastat_bench:/data:ro "$service" sh bench/compare/measure.sh "$tool" "$reps" "$out/results.jsonl"
done

# O compose pode escrever o log do build na saída: fica só o que vem a partir da primeira tabela.
docker compose run --rm -T python python bench/compare/report.py "$out/results.jsonl" >"$out/results.raw"
sed -n '/^### /,$p' "$out/results.raw" >"$out/results.md"
echo "tabelas em $out/results.md"
