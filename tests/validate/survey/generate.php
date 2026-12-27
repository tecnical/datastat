<?php

// Respostas Likert inventadas, com semente fixa: php generate.php <dir>

declare(strict_types=1);

use Random\Engine\Mt19937;
use Random\Randomizer;

$dir = $argv[1] ?? exit("uso: php generate.php <dir>\n");
is_dir($dir) || mkdir($dir, 0777, true);

$random = new Randomizer(new Mt19937(42));
$uniform = static fn (): float => $random->getInt(1, 1_000_000) / 1_000_001;
$normal = static fn (): float => sqrt(-2 * log($uniform())) * cos(2 * M_PI * $uniform());

/**
 * @param int[] $factors  fator de cada item
 * @param int[] $reversed itens de sentido invertido (a partir de 1)
 * @param array<int,int> $ceiling maior resposta permitida por item
 */
function write(
    string $path,
    Closure $uniform,
    Closure $normal,
    int $rows,
    array $factors,
    float $loading,
    array $reversed = [],
    array $ceiling = [],
    float $blank = 0.0,
    bool $everyMaximum = false,
): void {
    $out = fopen($path, 'w');
    $items = range(1, count($factors));
    fputcsv($out, array_map(static fn ($i) => "q$i", $items), escape: '');
    for ($row = 0; $row < $rows; $row++) {
        $latent = [$normal(), $normal()];
        $line = [];
        foreach ($items as $i) {
            $score = $loading * $latent[$factors[$i - 1]] + sqrt(1 - $loading ** 2) * $normal();
            $answer = max(1, min(5, (int) round(3 + 1.2 * $score)));
            if (in_array($i, $reversed, true)) {
                $answer = 6 - $answer;
            }
            $answer = min($answer, $ceiling[$i] ?? 5);
            // Garante o mesmo máximo em todos os itens: o psych usa então os limiares globais.
            if ($everyMaximum && $row === $i - 1) {
                $answer = 5;
            }
            $line[] = $uniform() < $blank ? '' : $answer;
        }
        fputcsv($out, $line, escape: '');
    }
    fclose($out);
}

$twoFactors = [0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1];
write("$dir/likert.csv", $uniform, $normal, 200, $twoFactors, 0.75, reversed: [3, 9], blank: 0.01);
write("$dir/uneven.csv", $uniform, $normal, 80, [0, 0, 0, 0, 0, 0], 0.7, ceiling: [3 => 4]);
write("$dir/small.csv", $uniform, $normal, 14, array_fill(0, 10, 0), 0.8, everyMaximum: true);
