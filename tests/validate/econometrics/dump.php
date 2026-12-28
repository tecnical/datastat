<?php

// Os modelos de reference.R no datastat: php dump.php <dir>

declare(strict_types=1);

$dir = $argv[1] ?? exit("uso: php dump.php <dir>\n");
$eco = DataStat\Dataset::fromCsv("$dir/panel.csv")->econometrics();

$plain = static function (array $fit): array {
    $coefficients = array_map(static fn (array $c) => [$c['estimate'], $c['se'], $c['p']], $fit['coefficients']);

    return [
        'n' => $fit['n'],
        'coefficients' => $coefficients,
        'r2' => $fit['r2'],
        'adjR2' => $fit['adjR2'],
        'withinR2' => $fit['withinR2'],
    ];
};

$fe = ['escola', 'ano'];
$result = array_map($plain, [
    'simples' => $eco->ols('aprovado', ['log(renda)', 'horas', 'turno']),
    'colinear' => $eco->ols('aprovado', ['horas', 'horas_dobro', 'turno']),
    'referencia' => $eco->ols('aprovado', ['horas', 'turno'], reference: ['turno' => 'tarde']),
    'agrupado' => $eco->ols('aprovado', ['horas', 'turno'], cluster: 'bairro'),
    'fe_nao_aninhado' => $eco->ols('aprovado', ['log(renda)', 'horas', 'turno'], ['escola'], 'bairro'),
    'fe_e_cluster' => $eco->ols('aprovado', ['horas', 'turno'], ['escola'], 'escola'),
    'fe_combinado' => $eco->ols('aprovado', ['horas', 'turno'], ['ano^escola', 'bairro'], 'escola'),
    'fe_aninhado_nos_dados' => $eco->ols('aprovado', ['horas', 'turno'], ['professor', 'ano'], 'escola'),
    'dois_fe_iid' => $eco->ols('aprovado', ['horas', 'turno'], $fe),
    'fator' => $eco->ols('aprovado', ['horas', 'factor(ano)'], cluster: 'escola'),
    'resposta_log' => $eco->ols('log(renda)', ['horas', 'turno'], ['escola']),
    'quadratico' => $eco->ols('aprovado', ['horas', 'ano', 'ano2'], ['escola'], 'escola'),
]);
foreach ($eco->olsSplit('rede', 'aprovado', ['horas', 'turno'], $fe, 'bairro') as $network => $fit) {
    $result["rede_$network"] = $plain($fit);
}
file_put_contents("$dir/datastat.json", json_encode($result, JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION));
