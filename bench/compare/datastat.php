<?php

// Uso: php datastat.php <tarefa> <arquivo> [threads]. Imprime o tempo de carga + cálculo e um número de conferência.

declare(strict_types=1);

[, $task, $path] = $argv;
$threads = (int) ($argv[3] ?? 1);
$start = hrtime(true);
$ds = DataStat\Dataset::fromCsv($path, ['maxRows' => 20_000_000, 'threads' => $threads]);
$items = ['q1', 'q2', 'q3', 'q4', 'q5', 'q6', 'q7', 'q8', 'q9', 'q10'];
$check = match ($task) {
    'load_describe' => $ds->describe('quantidade')['mean'],
    'group_by' => $ds->groupBy('cidade', 'quantidade')['Natal']['sum'],
    'correlation' => $ds->correlation('idade', 'quantidade'),
    'alpha' => $ds->survey()->cronbachAlpha($items),
    'polychoric' => $ds->survey()->polychoricMatrix($items)['q1']['q2'],
    'ols_fe' => $ds->econometrics()->ols('y', ['x1', 'log(x2)', 'cat'], ['fe1', 'fe2'], 'cl')['coefficients']['x1']['se'],
};
echo json_encode(['work' => (hrtime(true) - $start) / 1e9, 'check' => (float) $check]), "\n";
