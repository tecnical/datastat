<?php

declare(strict_types=1);

/** Saída igual nas três versões, para conferir que calculam a mesma coisa. */
function report(array $describe, array $groups): void
{
    ksort($groups);
    $round = static fn ($v) => is_float($v) ? round($v, 6) : $v;
    $out = [];
    foreach (['count', 'mean', 'std', 'min', 'max'] as $key) {
        $out[$key] = $round((float) $describe[$key]);
    }
    foreach ($groups as $city => $g) {
        $out[$city] = [(int) $g['count'], $round((float) $g['sum'])];
    }
    echo json_encode($out), "\n";
}
