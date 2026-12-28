<?php

// Uso: php analyses.php <painel.csv> <questionario.csv> <threads>
// Uma linha por análise: nome, segundos (sem a carga), número de conferência e pico de memória
// do processo durante ela, em MB (dados carregados incluídos).

declare(strict_types=1);

[, $panel, $survey, $threads] = $argv;
$options = ['maxRows' => 20_000_000, 'threads' => (int) $threads];
$items = ['q1', 'q2', 'q3', 'q4', 'q5', 'q6', 'q7', 'q8', 'q9', 'q10'];

$run = static function (string $name, callable $analyse): void {
    // Zera o pico de RSS do processo; `memory_get_peak_usage` não vê a memória do Rust.
    @file_put_contents('/proc/self/clear_refs', '5');
    $start = hrtime(true);
    $result = $analyse();
    $seconds = (hrtime(true) - $start) / 1e9;
    preg_match('/VmHWM:\s+(\d+)/', file_get_contents('/proc/self/status'), $peak);
    printf("%s %.3f %s %d\n", $name, $seconds, md5(serialize($result)), $peak[1] / 1024);
};

$eco = DataStat\Dataset::fromCsv($panel, $options)->econometrics();
$run('ols', static fn () => $eco->ols('y', ['x1', 'log(x2)', 'cat'], ['fe1', 'fe2'], 'cl'));
$run('olsSplit', static fn () => $eco->olsSplit('fe2', 'y', ['x1', 'log(x2)', 'cat'], ['fe1'], 'cl'));
unset($eco);
$answers = DataStat\Dataset::fromCsv($survey, $options)->survey();
$run('polychoric', static fn () => $answers->polychoricMatrix($items));
