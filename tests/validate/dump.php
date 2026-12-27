<?php

declare(strict_types=1);

$ds = DataStat\Dataset::fromCsv($argv[1]);
$describe = [];
foreach (['id', 'idade', 'latitude', 'longitude', 'quantidade'] as $column) {
    $describe[$column] = $ds->describe($column);
}
echo json_encode([
    'describe' => $describe,
    'groupBy' => $ds->groupBy('cidade', 'quantidade'),
    'correlation' => $ds->correlation('idade', 'quantidade'),
    'regression' => $ds->linearRegression('idade', 'quantidade'),
], JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION), "\n";
