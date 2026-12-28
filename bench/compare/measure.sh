#!/bin/sh
# Dentro do contêiner de cada ferramenta: measure.sh <datastat|python|r> <repetições> <arquivo de saída>
# Lê os CSVs de /data, nomeados <tipo>-<linhas>.csv.
set -eu
tool=$1
reps=$2
out=$3

# A imagem Alpine não traz o GNU time nem o taskset.
if command -v apk >/dev/null; then apk add --no-cache -q time util-linux; fi

for file in /data/*.csv; do
    name=$(basename "$file" .csv)
    kind=${name%-*}
    rows=${name#*-}
    case $kind in
        general) tasks="load_describe group_by correlation" ;;
        survey) tasks="alpha polychoric" ;;
        panel) tasks="ols_fe" ;;
    esac
    for task in $tasks; do
        # Não há biblioteca estabelecida de correlação policórica em Python.
        [ "$tool-$task" = "python-polychoric" ] && continue
        for cores in all 1; do
            if [ "$cores" = 1 ]; then
                pin="taskset -c 0"
                count=1
                export OMP_NUM_THREADS=1 RAYON_NUM_THREADS=1 NUMBA_NUM_THREADS=1
            else
                pin=""
                count=$(nproc)
                unset OMP_NUM_THREADS RAYON_NUM_THREADS NUMBA_NUM_THREADS
            fi
            i=0
            while [ $i -lt "$reps" ]; do
                i=$((i + 1))
                case $tool in
                    datastat) set -- php -d memory_limit=-1 bench/compare/datastat.php "$task" "$file" "$count" ;;
                    python) set -- python bench/compare/python.py "$task" "$file" ;;
                    r) set -- Rscript bench/compare/r.R "$task" "$file" "$count" ;;
                esac
                head="\"tool\":\"$tool\",\"task\":\"$task\",\"rows\":$rows,\"cores\":\"$cores\""
                if $pin /usr/bin/time -o /tmp/time -f '%e %M' "$@" >/tmp/result 2>/tmp/err; then
                    read -r wall rss </tmp/time
                    body=$(tail -n 1 /tmp/result | sed 's/^{//; s/} *$//')
                    echo "{$head,\"wall\":$wall,\"peak_mb\":$((rss / 1024)),$body}" >>"$out"
                else
                    echo "{$head,\"failed\":true}" >>"$out"
                    echo "falhou: $tool $task $rows ($cores)" >&2
                    tail -n 3 /tmp/err >&2
                    break
                fi
            done
        done
    done
done
