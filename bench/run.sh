#!/bin/sh
# Uso: docker compose run --rm php85 sh bench/run.sh [linhas...]
# Tempo de parede e pico de RSS do processo (inclui a memória alocada pelo Rust).
set -eu
apk add --no-cache time >/dev/null
[ $# -gt 0 ] || set -- 100000 1000000 10000000
RUNS=5
PHP="php -d memory_limit=-1 -d opcache.enable_cli=1 -d opcache.jit=tracing -d opcache.jit_buffer_size=128M"

echo "linhas|versao|tempo_s|pico_rss_mb|falhas"
for rows in "$@"; do
    # Dados no disco do contêiner, para o volume do host não distorcer o tempo.
    php bench/generate.php "$rows" /tmp/data.csv
    reference=""
    for version in php_arrays php_stream ext; do
        : > /tmp/times
        fails=0
        i=0
        while [ $i -lt $RUNS ]; do
            i=$((i + 1))
            if /usr/bin/time -o /tmp/one -f '%e %M' $PHP "bench/$version.php" /tmp/data.csv > /tmp/out 2>/tmp/err; then
                cat /tmp/one >> /tmp/times
                [ -n "$reference" ] || reference=$(cat /tmp/out)
                [ "$(cat /tmp/out)" = "$reference" ] || { echo "resultado diferente em $version" >&2; cat /tmp/out >&2; exit 1; }
            else
                fails=$((fails + 1))
                head -c 300 /tmp/err >&2
                break
            fi
        done
        if [ -s /tmp/times ]; then
            time=$(cut -d' ' -f1 /tmp/times | sort -n | sed -n '3p')
            rss=$(cut -d' ' -f2 /tmp/times | sort -n | tail -n 1)
            echo "$rows|$version|$time|$((rss / 1024))|$fails"
        else
            echo "$rows|$version|-|-|$fails"
        fi
    done
done
