<?php

// PHP puro em streaming: uma linha por vez, sem quartis.
declare(strict_types=1);
require __DIR__ . '/common.php';

$handle = fopen($argv[1], 'r');
$header = array_flip(fgetcsv($handle, escape: ''));
['cidade' => $c, 'quantidade' => $q] = $header;

$n = 0;
$mean = $m2 = 0.0;
$min = INF;
$max = -INF;
$groups = [];
while (($line = fgetcsv($handle, escape: '')) !== false) {
    $city = $line[$c];
    $groups[$city] ??= ['count' => 0, 'sum' => 0.0, 'min' => INF, 'max' => -INF];
    if ($line[$q] === '') {
        continue;
    }
    $v = (float) $line[$q];
    $n++;
    $delta = $v - $mean;
    $mean += $delta / $n;
    $m2 += $delta * ($v - $mean);
    $min = min($min, $v);
    $max = max($max, $v);
    $groups[$city]['count']++;
    $groups[$city]['sum'] += $v;
    $groups[$city]['min'] = min($groups[$city]['min'], $v);
    $groups[$city]['max'] = max($groups[$city]['max'], $v);
}
report(['count' => $n, 'mean' => $mean, 'std' => sqrt($m2 / ($n - 1)), 'min' => $min, 'max' => $max], $groups);
