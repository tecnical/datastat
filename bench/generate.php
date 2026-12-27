<?php

declare(strict_types=1);

// Uso: php bench/generate.php <linhas> <saida.csv>. Dados inventados, semente fixa.
[, $rows, $path] = $argv + [null, null, null];
if (!ctype_digit((string) $rows) || $path === null) {
    fwrite(STDERR, "uso: php bench/generate.php <linhas> <saida.csv>\n");
    exit(1);
}

mt_srand(42);
$first = ['Ana', 'Bruno', 'Carla', 'Diego', 'Elisa', 'Fabio', 'Gabi', 'Hugo', 'Iris', 'Joca'];
$last = ['Alves', 'Barros', 'Costa', 'Dias', 'Esteves', 'Freitas', 'Gomes', 'Lima', 'Moura', 'Nunes'];
$cities = ['Brasilia', 'Goiania', 'Recife', 'Manaus', 'Curitiba', 'Salvador', 'Belem', 'Natal'];

$out = fopen($path, 'w') ?: exit(1);
fwrite($out, "id,nome,idade,latitude,longitude,quantidade,cidade\n");
for ($i = 1; $i <= (int) $rows; $i++) {
    $age = mt_rand(18, 90);
    $quantity = mt_rand(0, 500) + $age * 3;
    fwrite($out, implode(',', [
        $i,
        $first[mt_rand(0, 9)] . ' ' . $last[mt_rand(0, 9)],
        mt_rand(1, 100) === 1 ? '' : $age,
        sprintf('%.6f', -mt_rand(0, 33_000_000) / 1_000_000),
        sprintf('%.6f', -mt_rand(35_000_000, 73_000_000) / 1_000_000),
        mt_rand(1, 100) === 1 ? '' : $quantity,
        $cities[mt_rand(0, 7)],
    ]) . "\n");
}
fclose($out);
