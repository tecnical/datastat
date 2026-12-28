<?php

// Só a leitura: php bench/load.php <arquivo> [threads]

declare(strict_types=1);

$options = ['maxRows' => 20_000_000];
// Sem o argumento nada é passado: versões antigas não têm a opção.
if (isset($argv[2])) {
    $options['threads'] = (int) $argv[2];
}
echo DataStat\Dataset::fromCsv($argv[1], $options)->rowCount(), "\n";
