<?php

declare(strict_types=1);
require __DIR__ . '/common.php';

$ds = DataStat\Dataset::fromCsv($argv[1], ['maxRows' => 20_000_000]);
report($ds->describe('quantidade'), $ds->groupBy('cidade', 'quantidade'));
