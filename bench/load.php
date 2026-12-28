<?php

// Só a leitura: php bench/load.php <arquivo>

declare(strict_types=1);

echo DataStat\Dataset::fromCsv($argv[1], ['maxRows' => 20_000_000])->rowCount(), "\n";
