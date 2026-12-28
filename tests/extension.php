<?php

declare(strict_types=1);

use DataStat\Dataset;

$failures = 0;

function check(bool $ok, string $what): void
{
    global $failures;
    if (!$ok) {
        $failures++;
        echo "FALHOU: $what\n";
    }
}

function csv(string $content): string
{
    $path = tempnam(sys_get_temp_dir(), 'ds');
    file_put_contents($path, $content);
    register_shutdown_function(static fn () => @unlink($path));

    return $path;
}

function throws(callable $fn, string $what, string $contains = ''): void
{
    try {
        $fn();
        check(false, "$what: não lançou");
    } catch (DataStat\Exception $e) {
        check($contains === '' || str_contains($e->getMessage(), $contains), "$what: {$e->getMessage()}");
    } catch (Throwable $e) {
        check(false, "$what: lançou " . get_class($e) . ': ' . $e->getMessage());
    }
}

function close(mixed $actual, float $expected): bool
{
    return is_float($actual) && abs($actual - $expected) <= 1e-12 * max(1.0, abs($expected));
}

$basic = csv("v,o\n1,a\n2,a\n3,a\n4,a\n,a\n");
$ds = Dataset::fromCsv($basic);
check($ds->rowCount() === 5, 'rowCount');
check($ds->columns() === ['v', 'o'], 'columns');

$d = $ds->describe('v');
check(array_keys($d) === ['count', 'missing', 'mean', 'std', 'min', 'q1', 'median', 'q3', 'max'], 'chaves de describe');
check($d['count'] === 4 && $d['missing'] === 1, 'count e missing');
check(close($d['mean'], 2.5) && close($d['std'], 1.2909944487358056), 'mean e std');
check(close($d['q1'], 1.75) && close($d['median'], 2.5) && close($d['q3'], 3.25), 'quartis');
check(close($d['min'], 1.0) && close($d['max'], 4.0), 'min e max');

$g = Dataset::fromCsv(csv("k,v\nb,2\na,1\nb,4\n,9\nc,\n"))->groupBy('k', 'v');
check(array_keys($g) === ['a', 'b', 'c'], 'grupos em ordem');
check($g['b'] === ['count' => 2, 'sum' => 6.0, 'mean' => 3.0, 'min' => 2.0, 'max' => 4.0], 'grupo b');
check($g['c'] === ['count' => 0, 'sum' => 0.0, 'mean' => null, 'min' => null, 'max' => null], 'grupo vazio');

$n = Dataset::fromCsv(csv("k,v\n10,1\n2,5\n"))->groupBy('k', 'v');
check(array_keys($n) === [2, 10] && $n[2]['sum'] === 5.0, 'chave numérica acessível como array PHP');
$z = Dataset::fromCsv(csv("k,v\n007,1\n"))->groupBy('k', 'v');
check(isset($z['007']), 'zero à esquerda preservado');

$line = Dataset::fromCsv(csv("x;y\n1;3\n2;5\n3;7\n"), ['delimiter' => ';', 'decimal' => ',', 'maxRows' => 10]);
check(close($line->correlation('x', 'y'), 1.0), 'correlação');
check($line->linearRegression('x', 'y') === ['slope' => 2.0, 'intercept' => 1.0, 'r2' => 1.0], 'regressão');

$raw = Dataset::fromCsv(csv("\"a\t1\n"), ['delimiter' => "\t", 'header' => false, 'quoting' => false]);
check($raw->columns() === ['0', '1'], 'sem cabeçalho e sem aspas');

throws(fn () => $ds->describe('nao'), 'coluna inexistente', 'nao');
throws(fn () => $ds->describe('o'), 'coluna de texto', 'line 2');
throws(fn () => Dataset::fromCsv($basic, ['foo' => 1]), 'opção desconhecida', 'foo');
throws(fn () => Dataset::fromCsv($basic, ['maxRows' => 0]), 'maxRows zero', 'maxRows');
throws(fn () => Dataset::fromCsv($basic, ['maxRows' => 2]), 'maxRows excedido', 'maxRows');
throws(fn () => Dataset::fromCsv($basic, ['delimiter' => ';;']), 'delimitador longo', 'delimiter');
throws(fn () => Dataset::fromCsv($basic, ['decimal' => ';']), 'decimal inválido', 'decimal');
throws(fn () => Dataset::fromCsv($basic, ['delimiter' => ',', 'decimal' => ',']), 'iguais', 'decimal');
throws(fn () => Dataset::fromCsv($basic, ['header' => 'sim']), 'header não booleano', 'header');
throws(fn () => Dataset::fromCsv('php://stdin'), 'stream wrapper');
throws(fn () => Dataset::fromCsv(sys_get_temp_dir()), 'diretório');
throws(fn () => Dataset::fromCsv('/nao/existe.csv'), 'arquivo inexistente');
check(!(new ReflectionClass(Dataset::class))->isInstantiable() || (static function () {
    try {
        new Dataset();
        return false;
    } catch (Throwable) {
        return true;
    }
})(), 'sem construtor público');
check((new ReflectionClass(Dataset::class))->isFinal(), 'classe final');

$many = csv("k,v\n" . implode("", array_map(static fn ($i) => "g$i,1\n", range(1, 100_001))));
throws(fn () => Dataset::fromCsv($many)->groupBy("k", "v"), "grupos demais", "maxGroups");
check(count(Dataset::fromCsv($many, ["maxGroups" => 200_000])->groupBy("k", "v")) === 100_001, "maxGroups maior");
throws(fn () => Dataset::fromCsv($basic, ["maxGroups" => 0]), "maxGroups zero", "maxGroups");

$sel = Dataset::fromCsv(csv("a,b,c\n1,x,3\n"), ['columns' => ['c', 'a']]);
check($sel->columns() === ['a', 'c'] && $sel->describe('c')['count'] === 1, 'opção columns');
throws(fn () => $sel->describe('b'), 'coluna não carregada', 'b');
throws(fn () => Dataset::fromCsv($basic, ['columns' => ['zz']]), 'columns inexistente', 'zz');
throws(fn () => Dataset::fromCsv($basic, ['columns' => []]), 'columns vazia', 'columns');
throws(fn () => Dataset::fromCsv($basic, ['columns' => 'v']), 'columns não array', 'columns');
throws(fn () => Dataset::fromCsv($basic, ['columns' => [1.5]]), 'columns com float', 'columns');
$noHeader = Dataset::fromCsv(csv("1,2\n"), ['header' => false, 'columns' => [1]]);
check($noHeader->columns() === ['1'], 'columns por posição sem cabeçalho');

$pair = Dataset::fromCsv(csv("a,b\n1,2\n2,1\n3,4\n4,3\n"));
$m = $pair->correlationMatrix(['b', 'a']);
check(array_keys($m) === ['b', 'a'] && array_keys($m['a']) === ['b', 'a'], 'matriz na ordem pedida');
check(close($m['a']['b'], 0.6) && close($m['a']['a'], 1.0), 'valores da matriz');
throws(fn () => $pair->correlationMatrix(['a']), 'matriz de uma coluna', 'two');
throws(fn () => $pair->correlationMatrix(['a', 'a']), 'matriz repetida', 'repeated');

$survey = (static function () {
    $ds = Dataset::fromCsv(csv("a,b\n1,2\n2,1\n3,4\n4,3\n"));
    $survey = $ds->survey();
    unset($ds);
    return $survey;
})();
$f = $survey->frequencies('a');
check($f === [1 => 1, 2 => 1, 3 => 1, 4 => 1] && $f[2] === 1, 'frequências com chave inteira');
check(close($survey->cronbachAlpha(['a', 'b']), 0.75), 'alpha');
throws(fn () => $survey->cronbachAlpha(['a']), 'alpha de um item', 'two');
throws(fn () => $survey->frequencies('zz'), 'frequência de coluna inexistente', 'zz');
try {
    new DataStat\Survey();
    check(false, 'Survey sem construtor');
} catch (Throwable) {
}
check((new ReflectionClass(DataStat\Survey::class))->isFinal(), 'Survey final');

$poly = Dataset::fromCsv(csv("a,b\n1,1\n1,1\n1,2\n2,1\n2,2\n2,2\n"))->survey();
$m = $poly->polychoricMatrix(['b', 'a']);
check(array_keys($m) === ['b', 'a'] && abs($m['a']['b'] - 0.5) < 1e-6, 'policórica');
check($poly->polychoricMatrix(['a', 'b'], false)['a']['a'] === 1.0, 'policórica sem suavização');
throws(fn () => $poly->polychoricMatrix(['a']), 'policórica de uma coluna', 'two');

$wide = Dataset::fromCsv(csv("a,b,c\n1,2,3\n2,1,4\n"), ['maxGroups' => 4]);
check(count($wide->correlationMatrix(['a', 'b'])) === 2, 'matriz dentro do limite');
throws(fn () => $wide->correlationMatrix(['a', 'b', 'c']), 'matriz grande demais', 'maxGroups');
throws(fn () => $wide->survey()->polychoricMatrix(['a', 'b', 'c']), 'policórica grande demais', 'maxGroups');

$eco = (static function () {
    $ds = Dataset::fromCsv(csv("x,y,c\n1,2,a\n2,4,a\n3,5,b\n4,8,b\n"));
    $eco = $ds->econometrics();
    unset($ds);
    return $eco;
})();
$r = $eco->ols('y', ['x']);
check(array_keys($r) === ['coefficients', 'n', 'r2', 'adjR2', 'withinR2', 'clusters', 'removed', 'collinear'], 'chaves de ols');
check(array_keys($r['coefficients']) === ['(Intercept)', 'x'] && array_keys($r['coefficients']['x']) === ['estimate', 'se', 't', 'p'], 'coeficientes');
check(abs($r['coefficients']['x']['estimate'] - 1.9) < 1e-10 && $r['n'] === 4 && $r['withinR2'] === null, 'valores de ols');
check($r['removed'] === ['missing' => 0, 'singletons' => 0] && $r['collinear'] === [], 'removidas');
check($eco->ols(response: 'y', terms: ['x'], fixedEffects: [], cluster: null, reference: [], removeSingletons: false)['n'] === 4, 'argumentos nomeados');
throws(fn () => $eco->ols('y', ['zz']), 'ols coluna inexistente', 'zz');
try {
    new DataStat\Econometrics();
    check(false, 'Econometrics sem construtor');
} catch (Throwable) {
}
check((new ReflectionClass(DataStat\Econometrics::class))->isFinal(), 'Econometrics final');

$levels = Dataset::fromCsv(csv("g,y\na,1\na,3\nb,4\nb,6\nc,10\nc,12\n"))->econometrics();
check(array_keys($levels->ols('y', ['g'], reference: ['g' => 'c'])['coefficients']) === ['(Intercept)', 'ga', 'gb'], 'referência');

$split = Dataset::fromCsv(csv("s,x,y\n2024,1,2\n2024,2,4\n2024,3,5\n2025,1,1\n"))->econometrics()->olsSplit('s', 'y', ['x']);
check(array_keys($split) === [2024, 2025] && $split[2024]['n'] === 3 && array_keys($split[2025]) === ['error'], 'olsSplit');

$latin = csv("cidade,pre\xE7o\nS\xE3o Paulo,2\n");
$w = Dataset::fromCsv($latin, ['encoding' => 'windows-1252']);
check($w->columns() === ['cidade', 'preço'] && array_keys($w->groupBy('cidade', 'preço')) === ['São Paulo'], 'windows-1252');
throws(fn () => Dataset::fromCsv($latin), 'sem encoding', 'encoding');
throws(fn () => Dataset::fromCsv($basic, ['encoding' => 'latin9']), 'encoding desconhecido', 'encoding');
throws(fn () => Dataset::fromCsv(csv('')), 'arquivo vazio', 'empty');

// Sem aspas duplas: o escapeshellarg do Windows as troca por espaços.
$code = 'try { DataStat\Dataset::fromCsv($argv[1]); echo \'leu\'; } catch (DataStat\Exception $e) { echo \'recusou\'; }';
// Onde a extensão não está no php.ini (CI), o subprocesso também precisa dela.
$extension = getenv('DATASTAT_EXTENSION');
$out = shell_exec(sprintf(
    '%s %s -d open_basedir=%s -r %s -- %s',
    escapeshellarg(PHP_BINARY),
    $extension ? '-d ' . escapeshellarg("extension=$extension") : '',
    escapeshellarg(__DIR__),
    escapeshellarg($code),
    escapeshellarg($basic)
));
check($out === 'recusou', "open_basedir: $out");

// Várias threads: mesmo resultado, opção validada e teto que o código não aumenta.
$big = "cidade,idade,quantidade\n";
for ($i = 0; $i < 400_000; $i++) {
    $big .= 'c' . ($i % 50) . ',' . ($i % 80) . ',' . ($i % 1000) . ".5\n";
}
$big = csv($big);
check(filesize($big) > 4 * 1024 * 1024, 'arquivo grande o bastante para dividir');
$read = static function (array $options) use ($big): array {
    $ds = Dataset::fromCsv($big, $options);

    return [$ds->rowCount(), $ds->describe('quantidade'), $ds->groupBy('cidade', 'quantidade'), $ds->correlation('idade', 'quantidade')];
};
$one = $read([]);
foreach ([0, 1, 4] as $threads) {
    check($read(['threads' => $threads]) === $one, "threads=$threads dá o mesmo que uma");
}
foreach ([-1, '2', 1.5] as $wrong) {
    throws(static fn () => Dataset::fromCsv($basic, ['threads' => $wrong]), 'threads ' . var_export($wrong, true), 'option threads');
}
check(ini_get('datastat.threads') === '0', 'datastat.threads padrão');
check(ini_set('datastat.threads', '8') === false, 'datastat.threads não muda em execução');
$code = 'echo ini_get(\'datastat.threads\'), \' \', DataStat\Dataset::fromCsv($argv[1], [\'threads\' => 0])->rowCount();';
$extension = getenv('DATASTAT_EXTENSION');
$out = shell_exec(sprintf(
    '%s %s -d datastat.threads=1 -r %s -- %s',
    escapeshellarg(PHP_BINARY),
    $extension ? '-d ' . escapeshellarg("extension=$extension") : '',
    escapeshellarg($code),
    escapeshellarg($basic)
));
check($out === '1 5', "teto no php.ini: $out");

// Análises com várias threads: o mesmo resultado, bit a bit.
$panel = "y,x,g,f,q1,q2,q3\n";
for ($i = 0; $i < 3000; $i++) {
    $x = ($i * 37) % 101 / 10;
    $y = 0.5 * $x + $i % 7 * 0.3 + $i % 23 * 0.2 + ($i * 13) % 17 / 7;
    $panel .= "$y,$x,g" . $i % 30 . ',f' . $i % 23 . ',' . ($i % 5 + 1) . ',' . (($i + intdiv($i, 7)) % 5 + 1) . ',' . (($i * 3 + intdiv($i, 11)) % 5 + 1) . "\n";
}
$panel = csv($panel);
$analyse = static function (int $threads) use ($panel): array {
    $ds = Dataset::fromCsv($panel, ['threads' => $threads]);
    $eco = $ds->econometrics();

    return [
        $eco->ols('y', ['x'], ['f', 'g']),
        $eco->olsSplit('g', 'y', ['x'], ['f']),
        $ds->survey()->polychoricMatrix(['q1', 'q2', 'q3']),
    ];
};
$single = $analyse(1);
foreach ([0, 4] as $threads) {
    check($analyse($threads) === $single, "análises com threads=$threads");
}

echo $failures === 0 ? "OK\n" : "$failures falha(s)\n";
exit($failures === 0 ? 0 : 1);
