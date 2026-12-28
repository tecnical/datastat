#!/bin/sh
# ols, olsSplit e matriz policórica com 1, 2, 4 e todas as threads, em Alpine (musl) e Debian (glibc).
# No host, na raiz do repositório e com a máquina livre:
#   sh bench/analyses.sh
#   ROWS=100000 RUNS=1 sh bench/analyses.sh    (só para conferir o script)
set -eu
ROWS=${ROWS:-"1000000 10000000"}
SURVEY_ROWS=100000
RUNS=${RUNS:-5}
THREADS="1 2 4 0"
export MSYS_NO_PATHCONV=1
root=$(pwd -W 2>/dev/null || pwd)
out=bench/data/analyses
rm -rf "$out"
mkdir -p "$out"

docker build -q -t datastat-analyses:musl . >/dev/null
docker build -q -t datastat-analyses:glibc-ext --build-arg PHP_VERSION=8.5 -f docker/glibc.Dockerfile . >/dev/null
printf '%s\n' \
    'FROM datastat-analyses:glibc-ext' \
    'RUN cp /src/target/release/libdatastat.so "$(php-config --extension-dir)/datastat.so" && echo extension=datastat > "$PHP_INI_DIR/conf.d/datastat.ini"' |
    docker build -q -t datastat-analyses:glibc - >/dev/null

docker volume create datastat_analyses >/dev/null
docker run --rm -v "$root:/app:ro" -v datastat_analyses:/data -w /app datastat-analyses:musl \
    php bench/compare/generate.php survey "$SURVEY_ROWS" /data/survey.csv
for rows in $ROWS; do
    docker run --rm -v "$root:/app:ro" -v datastat_analyses:/data -w /app datastat-analyses:musl \
        php bench/compare/generate.php panel "$rows" "/data/$rows.csv"
done

for rows in $ROWS; do
    i=0
    while [ "$i" -lt "$RUNS" ]; do
        i=$((i + 1))
        for libc in musl glibc; do
            for threads in $THREADS; do
                docker run --rm -v "$root:/app:ro" -v datastat_analyses:/data:ro -w /app "datastat-analyses:$libc" \
                    php -d memory_limit=-1 bench/analyses.php "/data/$rows.csv" /data/survey.csv "$threads" >"$out/last"
                sed "s/^/$rows $libc $threads /" "$out/last" >>"$out/runs.log"
            done
        done
    done
done
docker volume rm datastat_analyses >/dev/null
docker image rm datastat-analyses:musl datastat-analyses:glibc datastat-analyses:glibc-ext >/dev/null

# Mesmo resultado com qualquer número de threads; depois, a mediana. musl e glibc são comparados
# em separado: as bibliotecas matemáticas diferem nas últimas casas.
awk '{ k = $1 " " $2 " " $4; if (k in seen && seen[k] != $6) { print "saída diferente: " k; bad = 1 } seen[k] = $6 }
     END { exit bad }' "$out/runs.log"
echo "linhas libc threads analise mediana_s pico_mb"
sort -k1,1n -k4,4 -k2,2 -k3,3n -k5,5n "$out/runs.log" | awk '
    function flush() { if (n) printf "%s %.3f %d\n", key, t[int((n + 1) / 2)], mb; n = 0; mb = 0 }
    { k = $1 " " $2 " " $3 " " $4; if (k != key) { flush(); key = k } t[++n] = $5; if ($7 > mb) mb = $7 }
    END { flush() }'
