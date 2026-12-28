<?php

// Notas de alunos inventadas, com semente fixa: php generate.php <dir>

declare(strict_types=1);

use Random\Engine\Mt19937;
use Random\Randomizer;

$dir = $argv[1] ?? exit("uso: php generate.php <dir>\n");
is_dir($dir) || mkdir($dir, 0777, true);

$random = new Randomizer(new Mt19937(42));
$uniform = static fn (): float => $random->getInt(1, 1_000_000) / 1_000_001;
$normal = static fn (): float => sqrt(-2 * log($uniform())) * cos(2 * M_PI * $uniform());
$pick = static fn (array $list) => $list[$random->getInt(0, count($list) - 1)];

$schools = array_map(static fn (int $i) => sprintf('e%02d', $i), range(1, 40));
$effect = [];
foreach ($schools as $school) {
    $effect[$school] = $normal() * 0.15;
}

$out = fopen("$dir/panel.csv", 'w');
fputcsv($out, ['aprovado', 'horas', 'horas_dobro', 'renda', 'turno', 'escola', 'ano', 'professor', 'bairro', 'rede', 'ano2'], escape: '');
for ($row = 0; $row < 3000; $row++) {
    // Duas escolas e professores de uma linha só: singletons.
    $school = $row < 2 ? "unica$row" : $pick($schools);
    $teacher = $row < 5 ? "solo$row" : $school . '-p' . $random->getInt(1, 8);
    $network = (crc32($school) % 3) === 0 ? 'privada' : 'publica';
    $shift = $pick(['manha', 'tarde', 'noite']);
    $hours = $random->getInt(0, 200) / 10;
    $income = round(exp(7.5 + 0.6 * $normal()), 2);
    $year = $random->getInt(2019, 2023);
    $score = 0.2 + 0.03 * $hours + 0.05 * log($income) + ($shift === 'noite' ? -0.1 : 0)
        + ($effect[$school] ?? 0) + 0.3 * $normal();
    $line = [
        $score > 0.85 ? 1 : 0, $hours, $hours * 2, $income, $shift, $school, $year, $teacher,
        'b' . $random->getInt(1, 25), $network,
    ];
    foreach ($line as $i => $value) {
        // Cerca de 1% de vazios em cada coluna.
        if ($uniform() < 0.01) {
            $line[$i] = '';
        }
    }
    $line[] = $line[6] === '' ? '' : $line[6] ** 2;
    fputcsv($out, $line, escape: '');
}
fclose($out);
