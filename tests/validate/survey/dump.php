<?php

// Resultados do datastat com as chaves do reference.json: php dump.php <dir>

declare(strict_types=1);

$dir = $argv[1] ?? exit("uso: php dump.php <dir>\n");
$plain = static fn (array $matrix): array => array_values(array_map(array_values(...), $matrix));

$result = [];
foreach (['likert', 'uneven', 'small'] as $name) {
    $ds = DataStat\Dataset::fromCsv("$dir/$name.csv");
    $columns = $ds->columns();
    $survey = $ds->survey();
    $result[$name] = [
        'pearson' => $plain($ds->correlationMatrix($columns)),
        'alpha' => $survey->cronbachAlpha($columns),
        'polychoric' => $plain($survey->polychoricMatrix($columns)),
        'polychoric_raw' => $plain($survey->polychoricMatrix($columns, false)),
    ];
}
file_put_contents("$dir/datastat.json", json_encode($result, JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION));
