#!/bin/sh
# Uso: docker compose run --rm php85 sh bench/geonames.sh
# Dados: GeoNames (https://www.geonames.org), licença CC BY 4.0.
set -eu
apk add --no-cache time >/dev/null
mkdir -p bench/data
if [ ! -f bench/data/allCountries.txt ]; then
    wget -q -O bench/data/allCountries.zip https://download.geonames.org/export/dump/allCountries.zip
    unzip -o bench/data/allCountries.zip -d bench/data >/dev/null
fi
cp bench/data/allCountries.txt /tmp/geonames.txt
echo "linhas no arquivo: $(wc -l < /tmp/geonames.txt)"
ls -l /tmp/geonames.txt | awk '{ printf "tamanho: %.0f MB\n", $5 / 1048576 }'
/usr/bin/time -f 'tempo: %es, pico RSS: %MkB' php -d memory_limit=-1 -r '
    $ds = DataStat\Dataset::fromCsv("/tmp/geonames.txt", [
        "delimiter" => "\t", "header" => false, "quoting" => false, "maxRows" => 30_000_000,
    ]);
    echo "rowCount: ", $ds->rowCount(), PHP_EOL;
    echo "latitude (coluna 4): ", json_encode($ds->describe("4")), PHP_EOL;
'

echo "--- só latitude e longitude (opção columns)"
/usr/bin/time -f 'tempo: %es, pico RSS: %MkB' php -d memory_limit=-1 -r '
    $ds = DataStat\Dataset::fromCsv("/tmp/geonames.txt", [
        "delimiter" => "\t", "header" => false, "quoting" => false, "maxRows" => 30_000_000,
        "columns" => [4, 5],
    ]);
    echo "rowCount: ", $ds->rowCount(), PHP_EOL;
    echo "latitude: ", json_encode($ds->describe("4")), PHP_EOL;
'
