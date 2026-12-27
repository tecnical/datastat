<?php

// Dados inventados para a comparação: php generate.php <general|survey|panel> <linhas> <saida.csv>

declare(strict_types=1);

[, $kind, $rows, $path] = $argv + [null, null, null, null];
if (!in_array($kind, ['general', 'survey', 'panel'], true) || !ctype_digit((string) $rows) || $path === null) {
    exit("uso: php generate.php <general|survey|panel> <linhas> <saida.csv>\n");
}

mt_srand(42);
$normal = static fn (): float => sqrt(-2 * log((mt_rand() + 1) / (mt_getrandmax() + 2)))
    * cos(2 * M_PI * mt_rand() / mt_getrandmax());
$out = fopen($path, 'w') ?: exit(1);

if ($kind === 'general') {
    $cities = ['Brasilia', 'Goiania', 'Recife', 'Manaus', 'Curitiba', 'Salvador', 'Belem', 'Natal'];
    fwrite($out, "id,idade,quantidade,cidade\n");
    for ($i = 1; $i <= (int) $rows; $i++) {
        $age = mt_rand(18, 90);
        fwrite($out, "$i,$age," . (mt_rand(0, 500) + $age * 3) . ',' . $cities[mt_rand(0, 7)] . "\n");
    }
} elseif ($kind === 'survey') {
    fwrite($out, implode(',', array_map(static fn ($i) => "q$i", range(1, 10))) . "\n");
    for ($row = 0; $row < (int) $rows; $row++) {
        $latent = $normal();
        $line = [];
        for ($i = 0; $i < 10; $i++) {
            $line[] = max(1, min(5, (int) round(3 + 1.2 * (0.7 * $latent + 0.71 * $normal()))));
        }
        fwrite($out, implode(',', $line) . "\n");
    }
} else {
    // Efeitos fixos com 1.000 e 50 níveis; cluster com 200.
    fwrite($out, "y,x1,x2,cat,fe1,fe2,cl\n");
    for ($row = 0; $row < (int) $rows; $row++) {
        $fe1 = mt_rand(1, 1000);
        $fe2 = mt_rand(1, 50);
        $x1 = round($normal(), 4);
        $x2 = round(exp($normal()), 4);
        $cat = mt_rand(0, 3);
        $y = round(0.5 * $x1 + 0.3 * log($x2 + 1e-9) + 0.1 * $cat + ($fe1 % 7) * 0.2 + ($fe2 % 5) * 0.1 + $normal(), 4);
        fwrite($out, "$y,$x1," . max($x2, 0.0001) . ",c$cat,a$fe1,b$fe2,g" . ($fe1 % 200) . "\n");
    }
}
fclose($out);
