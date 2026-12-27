<?php

// PHP puro: carrega todas as linhas em arrays.
declare(strict_types=1);
require __DIR__ . '/common.php';

$handle = fopen($argv[1], 'r');
$header = fgetcsv($handle, escape: '');
$rows = [];
while (($line = fgetcsv($handle, escape: '')) !== false) {
    $rows[] = array_combine($header, $line);
}

$values = [];
$groups = [];
foreach ($rows as $row) {
    $city = $row['cidade'];
    $groups[$city] ??= ['count' => 0, 'sum' => 0.0, 'min' => INF, 'max' => -INF];
    if ($row['quantidade'] === '') {
        continue;
    }
    $v = (float) $row['quantidade'];
    $values[] = $v;
    $groups[$city]['count']++;
    $groups[$city]['sum'] += $v;
    $groups[$city]['min'] = min($groups[$city]['min'], $v);
    $groups[$city]['max'] = max($groups[$city]['max'], $v);
}

sort($values);
$n = count($values);
$mean = array_sum($values) / $n;
$squares = 0.0;
foreach ($values as $v) {
    $squares += ($v - $mean) ** 2;
}
$quantile = static function (float $p) use ($values, $n): float {
    $h = ($n - 1) * $p;
    $low = (int) floor($h);
    return $values[$low] + ($h - $low) * ($values[min($low + 1, $n - 1)] - $values[$low]);
};
$describe = [
    'count' => $n, 'mean' => $mean, 'std' => sqrt($squares / ($n - 1)),
    'min' => $values[0], 'q1' => $quantile(0.25), 'median' => $quantile(0.5),
    'q3' => $quantile(0.75), 'max' => $values[$n - 1],
];
report($describe, $groups);
