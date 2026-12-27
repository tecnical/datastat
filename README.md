# datastat

Extensão PHP escrita em Rust para analisar arquivos CSV direto no PHP, sem microsserviço auxiliar.

> **Estado: fase de design.** Ainda não há código. A API abaixo é a planejada e pode mudar.

## Por quê

Analisar um arquivo grande em PHP puro pode consumir muita memória, e a saída comum é criar um serviço em Python. A ideia é o Rust ler o CSV, guardar as colunas e fazer os cálculos, sem montar arrays PHP com todas as linhas. O ganho ainda não foi medido; o benchmark será publicado, qualquer que seja o resultado.

## API planejada

```php
$ds = DataStat\Dataset::fromCsv('/data/vendas.csv', [
    'delimiter' => ';',
    'decimal'   => ',',
    'header'    => true,
    'maxRows'   => 5_000_000,
]);

$ds->rowCount();
$ds->columns();
$ds->describe('valor');                // count, missing, mean, std, min, q1, median, q3, max
$ds->groupBy('loja', 'valor');         // count, sum, mean, min, max
$ds->correlation('preco', 'qtd');
$ds->linearRegression('preco', 'qtd'); // slope, intercept, r2
```

## Alvo

PHP 8.4 e 8.5 (NTS), Linux amd64, em Docker.

## Fora do escopo da v0.1

DataFrame completo (veja [polars-php](https://packagist.org/packages/pjpawel/polars-php)), machine learning, gráficos, Windows nativo.

## Documentação

- [Design v0.1](docs/superpowers/specs/2026-12-27-extensao-analise-dados-design.md)

## Licença

MIT.
