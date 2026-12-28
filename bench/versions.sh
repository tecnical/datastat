#!/bin/sh
# Compara versões do datastat em rodadas alternadas. No host, na raiz do repositório
# e com a máquina livre:
#   sh bench/versions.sh 2bb47d8 HEAD
#   ROWS=100000 RUNS=1 sh bench/versions.sh HEAD~1 HEAD    (só para conferir o script)
set -eu
[ $# -gt 0 ] || { echo "uso: sh bench/versions.sh <ref>..." >&2; exit 1; }
ROWS=${ROWS:-"100000 1000000 10000000"}
RUNS=${RUNS:-5}
export MSYS_NO_PATHCONV=1
root=$(pwd -W 2>/dev/null || pwd)
out=bench/data/versions
rm -rf "$out"
git worktree prune   # sobra de uma execução interrompida
mkdir -p "$out"

images=""
for ref in "$@"; do
    sha=$(git rev-parse --short "$ref")
    git worktree add -q --detach "$out/src-$sha" "$sha"
    docker build -q -t "datastat-version:$sha" "$out/src-$sha" >/dev/null
    git worktree remove --force "$out/src-$sha"
    images="$images $sha"
done

docker volume create datastat_versions >/dev/null
last=${images##* }
for rows in $ROWS; do
    docker run --rm -v "$root:/app:ro" -v datastat_versions:/data -w /app "datastat-version:$last" \
        php bench/generate.php "$rows" "/data/$rows.csv"
done

for rows in $ROWS; do
    for script in ext load; do
        i=0
        while [ "$i" -lt "$RUNS" ]; do
            i=$((i + 1))
            for sha in $images; do
                docker run --rm -v "$root:/app:ro" -v datastat_versions:/data:ro -w /app "datastat-version:$sha" sh -c "
                    set -e
                    apk add --no-cache -q time >/dev/null
                    /usr/bin/time -o /tmp/time -f '%e %M' php -d memory_limit=-1 -d opcache.enable_cli=1 \
                        -d opcache.jit=tracing -d opcache.jit_buffer_size=128M bench/$script.php /data/$rows.csv >/tmp/out
                    echo $rows $sha $script \$(cat /tmp/time) \$(md5sum </tmp/out | cut -c1-8)" >>"$out/runs.log"
            done
        done
    done
done
docker volume rm datastat_versions >/dev/null
for sha in $images; do docker image rm "datastat-version:$sha" >/dev/null; done

# Mesmas saídas em todas as versões, depois a mediana.
awk '{ k = $1 " " $3; if (k in seen && seen[k] != $6) { print "saída diferente: " k; bad = 1 } seen[k] = $6 }
     END { exit bad }' "$out/runs.log"
echo "linhas versao script mediana_s pico_mb"
sort -k1,1n -k3,3 -k2,2 -k4,4n "$out/runs.log" | awk '
    function flush() { if (n) printf "%s %.2f %d\n", key, t[int((n + 1) / 2)], mb / 1024; n = 0; mb = 0 }
    { k = $1 " " $2 " " $3; if (k != key) { flush(); key = k } t[++n] = $4; if ($5 > mb) mb = $5 }
    END { flush() }'
