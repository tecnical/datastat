# datastat

[![ci](https://github.com/tecnical/datastat/actions/workflows/ci.yml/badge.svg)](https://github.com/tecnical/datastat/actions/workflows/ci.yml)
[![coverage](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/tecnical/datastat/badges/coverage.json)](https://github.com/tecnical/datastat/actions/workflows/ci.yml)
[![benchmarks](https://img.shields.io/badge/benchmarks-vs%20pandas%20%26%20R-blue)](#benchmarks)

Extensão PHP escrita em Rust para analisar arquivos CSV direto no PHP, sem microsserviço auxiliar.

[English](README.md)

> **Estado: experimental (0.x).** A API pode mudar.

```php
$vendas = DataStat\Dataset::fromCsv('vendas.csv', ['columns' => ['loja', 'valor']]);

$vendas->describe('valor');         // contagem, ausentes, média, desvio, quartis, mínimo, máximo
$vendas->groupBy('loja', 'valor');  // contagem, soma, média, mínimo e máximo por loja
```

Questionários (escalas Likert), conferidos com o `psych` do R:

```php
$respostas = DataStat\Dataset::fromCsv('respostas.csv');

$respostas->correlationMatrix(['q1', 'q2', 'q3']);              // Pearson
$respostas->survey()->frequencies('q1');                        // resposta => contagem
$respostas->survey()->cronbachAlpha(['q1', 'q2', 'q3']);
$respostas->survey()->polychoricMatrix(['q1', 'q2', 'q3']);
```

## Benchmarks

10 milhões de linhas de dados sintéticos, Docker limitado a 6 CPUs e 5,8 GB, contra pandas 3.1.2, pyfixest 0.70.1 e R 4.5.1 (data.table, fixest). Tempo de carregar o CSV e calcular, mediana de 3 execuções; menor é melhor.

Com os 6 núcleos (`['threads' => 0]`):

| Tarefa | datastat | Python | R |
|---|---|---|---|
| Carga e describe | 0,73 s | **0,68 s** | 0,99 s |
| Group by | **0,70 s** | 1,08 s | 1,03 s |
| Correlação | 0,82 s | **0,61 s** | 0,86 s |
| Regressão com efeitos fixos | **3,6 s** | 13,8 s | 5,6 s |

Em um núcleo, que é o padrão:

| Tarefa | datastat | Python | R |
|---|---|---|---|
| Carga e describe | 2,00 s | 1,09 s | **0,96 s** |
| Group by | 1,85 s | 1,47 s | **1,00 s** |
| Correlação | 1,89 s | 1,07 s | **0,85 s** |
| Regressão com efeitos fixos | 7,7 s | 12,2 s | **5,4 s** |

Pico de memória:

| Tarefa | datastat | Python | R |
|---|---|---|---|
| Carga e describe | **365 MB** | 821 MB | 486 MB |
| Group by | **288 MB** | 821 MB | 549 MB |
| Regressão, 1 núcleo | **1,4 GB** | 4,4 GB | 2,5 GB |
| Regressão, 6 núcleos | 2,7 GB | 4,8 GB | **2,5 GB** |

- O padrão é uma thread para que uma requisição web não ocupe todos os núcleos sozinha. Em um núcleo o datastat é cerca de 2x mais lento que o R nas operações simples.
- Correlação policórica (10 itens, 100 mil respostas): 0,05 s contra 0,41 s do `psych` no R. Não há biblioteca estabelecida em Python.
- `olsSplit` (a mesma regressão em 50 grupos, 10 milhões de linhas): 3,9 s em um núcleo, 1,2 s em seis.
- Contra PHP puro com 1 milhão de linhas: cerca de 9x menos memória que carregar arrays, e cerca de 3x mais rápido. Ler linha a linha em PHP gasta menos memória que o datastat, mas não calcula quartis. Todas as colunas são carregadas, a menos que você informe `columns`.

Método, todas as tabelas e como reproduzir: [bench/RESULTS.md](bench/RESULTS.md).

## Como funciona

datastat é uma extensão nativa do PHP (`.so` no Linux e macOS, `.dll` no Windows). O PHP a carrega ao iniciar, como `mbstring` ou `gd`. O Rust lê o CSV, guarda as colunas na própria memória e faz as contas; só os resultados viram valores PHP. Não há servidor, Python nem autoload do Composer.

## Funções

Agrupadas por classe, em ordem alfabética. A [página da API](docs/pt-BR/api.md) diz como cada uma trata células vazias e casos degenerados.

### Gerais: `DataStat\Dataset`

| Função | O que faz |
|---|---|
| `columns()` | Nomes das colunas carregadas |
| `correlation($x, $y)` | Correlação linear de Pearson, de -1 a 1, com as linhas em que os dois valores existem |
| `correlationMatrix($columns)` | Correlação de Pearson entre todos os pares das colunas |
| `describe($column)` | Contagem, ausentes, média, desvio padrão amostral, mínimo, quartis (interpolação linear) e máximo |
| `Dataset::fromCsv($path, $options)` | Carrega um arquivo CSV e devolve um `Dataset` |
| `econometrics()` | Análise de regressão sobre os dados carregados |
| `groupBy($key, $value)` | Contagem, soma, média, mínimo e máximo de `$value` para cada valor de `$key` |
| `linearRegression($x, $y)` | Reta de mínimos quadrados simples `y = inclinação * x + intercepto`, com R² |
| `rowCount()` | Número de linhas carregadas |
| `survey()` | Análise de questionários sobre os dados carregados |

### Econometria: `DataStat\Econometrics`

| Função | O que faz |
|---|---|
| `ols($response, $terms, ...)` | Regressão linear por mínimos quadrados, com variáveis categóricas, efeitos fixos e erros padrão agrupados, com os números do `fixest::feols` do R |
| `olsSplit($split, $response, $terms, ...)` | A mesma regressão uma vez para cada valor de uma coluna |

### Questionários: `DataStat\Survey`

| Função | O que faz |
|---|---|
| `cronbachAlpha($columns)` | Consistência interna de uma escala: quanto os itens variam juntos (alpha bruto) |
| `frequencies($column)` | Quantas vezes cada resposta aparece |
| `polychoricMatrix($columns, $smooth)` | Correlação entre itens ordinais, como respostas Likert, supondo que cada um recorta em categorias um traço de distribuição normal; estimada por máxima verossimilhança |

## Documentação

| | |
|---|---|
| [Instalação](docs/pt-BR/instalacao.md) | Binários do release, Docker, compilação |
| [API e equivalentes em Python](docs/pt-BR/api.md) | Todos os métodos e opções, lado a lado com o pandas |
| [Testes e origem dos dados](docs/pt-BR/testes.md) | Como reproduzir testes e benchmarks |
| [Benchmark](bench/RESULTS.md) | Números e método |
| [Stubs para IDE](stubs/datastat.stub.php) | Autocompletar no PhpStorm, VS Code e outros |
| [Histórico de versões](CHANGELOG.md) | Em inglês |

## Contribuições

Issues e pull requests são bem-vindos. Rode as verificações de [testes](docs/pt-BR/testes.md) antes de abrir.

## Licença

MIT.
