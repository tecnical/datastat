<?php

declare(strict_types=1);

// Casos difíceis: gera os arquivos no diretório dado e imprime o que o datastat calculou.
$dir = $argv[1];
$rows = "id,filial,preço,qtd\n"
    . "35260112345678000123550010000000011000000010,São Paulo,0.1,1\n"
    . "35260112345678000123550010000000011000000011,São Paulo,0.1,2\n"
    . "35260112345678000123550010000000011000000010,Brasília,0.1,4\n"
    . "9007199254740993,Brasília,0.1,\n";
file_put_contents("$dir/edge.csv", $rows);
file_put_contents("$dir/edge-1252.csv", mb_convert_encoding(str_replace([',', '.'], [';', ','], $rows), 'Windows-1252', 'UTF-8'));

$utf8 = DataStat\Dataset::fromCsv("$dir/edge.csv");
$latin = DataStat\Dataset::fromCsv("$dir/edge-1252.csv", [
    'delimiter' => ';', 'decimal' => ',', 'encoding' => 'windows-1252', 'columns' => ['filial', 'qtd'],
]);

echo json_encode([
    'byId' => $utf8->groupBy('id', 'qtd'),
    'rowCount' => $utf8->rowCount(),
    'columns' => $utf8->columns(),
    'describe' => $utf8->describe('qtd'),
    'regression' => $utf8->linearRegression('preço', 'qtd'),
    'latinColumns' => $latin->columns(),
    'latinGroups' => $latin->groupBy('filial', 'qtd'),
], JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION), "\n";
