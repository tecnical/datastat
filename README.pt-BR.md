# datastat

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

## Desempenho

Com 1 milhão de linhas, o datastat usou cerca de 9x menos memória que PHP puro carregando arrays e foi cerca de 3x mais rápido. PHP puro lendo linha a linha gasta menos memória que o datastat (mas não calcula quartis). Todas as colunas são carregadas, a menos que você informe `columns`. Veja o [benchmark](bench/RESULTS.md).

Contra pandas e R (10 milhões de linhas, 6 CPUs), com `'threads' => 0` o datastat fica na mesma faixa nas operações simples (0,7 a 0,8 s contra 0,7 a 1,1 s) e é o mais rápido na regressão com efeitos fixos (4,2 s contra 5,6 s do `fixest` e 12,6 s do `pyfixest`), gastando mais memória nela (2,9 GB contra 2,6 GB). Em um núcleo, que é o padrão, é cerca de 2x mais lento que o R nas operações simples (1,9 a 2,1 s) e a regressão leva 8,1 s. Também é mais rápido que o R na correlação policórica.

## Contribuições

Issues e pull requests são bem-vindos. Rode as verificações de [testes](docs/pt-BR/testes.md) antes de abrir.

## Licença

MIT.
