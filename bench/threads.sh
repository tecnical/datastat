#!/bin/sh
# Carga com 1, 2, 4 e todas as threads, em Alpine (musl) e Debian (glibc).
# No host, na raiz do repositório e com a máquina livre:
#   sh bench/threads.sh
#   ROWS=100000 RUNS=1 sh bench/threads.sh    (só para conferir o script)
set -eu
ROWS=${ROWS:-"1000000 10000000"}
RUNS=${RUNS:-5}
THREADS="1 2 4 0"
export MSYS_NO_PATHCONV=1
root=$(pwd -W 2>/dev/null || pwd)
out=bench/data/threads
rm -rf "$out"
mkdir -p "$out"

docker build -q -t datastat-threads:musl-ext . >/dev/null
printf 'FROM datastat-threads:musl-ext\nRUN apk add --no-cache time\n' |
    docker build -q -t datastat-threads:musl - >/dev/null
docker build -q -t datastat-threads:glibc-ext --build-arg PHP_VERSION=8.5 -f docker/glibc.Dockerfile . >/dev/null
printf '%s\n' \
    'FROM datastat-threads:glibc-ext' \
    'RUN apt-get update && apt-get install -y --no-install-recommends time' \
    'RUN cp /src/target/release/libdatastat.so "$(php-config --extension-dir)/datastat.so" && echo extension=datastat > "$PHP_INI_DIR/conf.d/datastat.ini"' |
    docker build -q -t datastat-threads:glibc - >/dev/null

docker volume create datastat_threads >/dev/null
for rows in $ROWS; do
    docker run --rm -v "$root:/app:ro" -v datastat_threads:/data -w /app datastat-threads:musl \
        php bench/generate.php "$rows" "/data/$rows.csv"
done

for rows in $ROWS; do
    i=0
    while [ "$i" -lt "$RUNS" ]; do
        i=$((i + 1))
        for libc in musl glibc; do
            for threads in $THREADS; do
                docker run --rm -v "$root:/app:ro" -v datastat_threads:/data:ro -w /app "datastat-threads:$libc" sh -c "
                    set -e
                    /usr/bin/time -o /tmp/time -f '%e %M' php -d memory_limit=-1 -d opcache.enable_cli=1 \
                        -d opcache.jit=tracing -d opcache.jit_buffer_size=128M bench/load.php /data/$rows.csv $threads >/tmp/out
                    echo $rows $libc $threads \$(cat /tmp/time) \$(cat /tmp/out)" >>"$out/runs.log"
            done
        done
    done
done
docker volume rm datastat_threads >/dev/null
docker image rm datastat-threads:musl datastat-threads:musl-ext datastat-threads:glibc datastat-threads:glibc-ext >/dev/null

# Toda execução tem de ter carregado todas as linhas; depois, a mediana.
awk '$6 != $1 { print "falhou: " $0; bad = 1 } END { exit bad }' "$out/runs.log"
echo "linhas libc threads mediana_s pico_mb"
sort -k1,1n -k2,2 -k3,3n -k4,4n "$out/runs.log" | awk '
    function flush() { if (n) printf "%s %.2f %d\n", key, t[int((n + 1) / 2)], mb / 1024; n = 0; mb = 0 }
    { k = $1 " " $2 " " $3; if (k != key) { flush(); key = k } t[++n] = $4; if ($5 > mb) mb = $5 }
    END { flush() }'
