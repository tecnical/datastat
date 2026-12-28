# API e equivalentes em Python

Os exemplos em Python supõem `import pandas as pd` e `import numpy as np`.

## Leitura: `Dataset::fromCsv(string $path, array $options = [])`

```php
$ds = DataStat\Dataset::fromCsv('/data/vendas.csv', ['delimiter' => ';', 'decimal' => ',']);
```

```python
df = pd.read_csv('/data/vendas.csv', sep=';', decimal=',')
```

| Opção do datastat | Padrão | Equivalente no pandas |
|---|---|---|
| `delimiter` | `','` | `sep=` |
| `decimal` | `'.'` (ou `','`) | `decimal=` |
| `header` | `true` | `header=0` / `header=None` |
| `columns` | todas | `usecols=` |
| `encoding` | `'utf-8'` (ou `'windows-1252'`) | `encoding=` (`'cp1252'`) |
| `quoting` | `true` | `quoting=csv.QUOTE_NONE` quando `false` |
| `maxRows` | `5_000_000` | não há. `nrows=` corta; `maxRows` lança erro |
| `maxGroups` | `100_000` | não há. Também limita as células das matrizes (316 colunas no padrão) |
| `threads` | `1` | não há. Threads usadas para carregar o arquivo e por `ols`, `olsSplit` e `polychoricMatrix`; `0` é todas as permitidas |

Sem cabeçalho, as colunas se chamam `"0"`, `"1"`, ... e `columns` aceita essas posições: `['columns' => [4, 5]]`. As colunas carregadas mantêm a ordem do arquivo.

## Métodos gerais

| datastat | pandas / numpy | Retorno |
|---|---|---|
| `$ds->rowCount()` | `len(df)` | `int` |
| `$ds->columns()` | `df.columns.tolist()` | lista de nomes |
| `$ds->describe('v')` | `df['v'].describe()` e `df['v'].isna().sum()` | `count, missing, mean, std, min, q1, median, q3, max` |
| `$ds->groupBy('k', 'v')` | `df.groupby('k')['v'].agg(['count','sum','mean','min','max'])` | array com uma chave por grupo |
| `$ds->correlation('x', 'y')` | `df['x'].corr(df['y'])` | `?float` |
| `$ds->linearRegression('x', 'y')` | veja abaixo | `slope, intercept, r2` |
| `$ds->correlationMatrix(['a', 'b', 'c'])` | `df[['a','b','c']].corr()` (R: `cor(x, use = "pairwise.complete.obs")`) | `['a' => ['a' => 1.0, 'b' => ...], ...]` |

O pandas chama os quartis de `25%`, `50%` e `75%`; o datastat usa `q1`, `median` e `q3`.

```python
pares = df[['x', 'y']].dropna()
slope, intercept = np.polyfit(pares['x'], pares['y'], 1)
r2 = pares['x'].corr(pares['y']) ** 2
```

Um valor que não pode ser calculado é `null` (por exemplo, números tão grandes que as somas estouram, `std` com um único valor, ou a regressão quando `x` é constante).

## Questionários: `$ds->survey()`

`survey()` devolve um `DataStat\Survey` sobre os dados já carregados. Os exemplos usam o `likert.csv` sintético (200 respostas inventadas, itens `q1` a `q12`), gerado como descrito em [testes](testes.md#comparação-com-o-r).

```php
$ds = DataStat\Dataset::fromCsv('bench/data/survey/likert.csv');
$survey = $ds->survey();
$itens = ['q1', 'q2', 'q4', 'q5', 'q6'];

$survey->frequencies('q1');           // resposta => contagem
$survey->cronbachAlpha($itens);       // ?float
$survey->polychoricMatrix($itens);    // mesmo formato de correlationMatrix
```

| datastat | R | Python |
|---|---|---|
| `$survey->frequencies('q1')` | `table(x$q1)` | `df['q1'].value_counts().sort_index()` |
| `$survey->cronbachAlpha($itens)` | `psych::alpha(x[itens])$total$raw_alpha` | não há no pandas |
| `$survey->polychoricMatrix($itens, $smooth = true)` | `psych::polychoric(x[itens])$rho` | não há no pandas |

**Itens reversos** precisam ser invertidos antes da leitura (no `likert.csv`, `q3` e `q9`). O datastat nunca inverte um item.

- `frequencies` ignora células vazias, ordena as respostas como o `groupBy` e é limitado por `maxGroups`.
- `cronbachAlpha` é o alpha bruto, com as covariâncias das linhas completas de cada par. É `null` quando a variância total é zero ou um par de itens tem menos de duas linhas completas.
- `polychoricMatrix` segue os padrões do `psych::polychoric`: itens inteiros, com no máximo 8 categorias ao todo; se todos chegam ao mesmo valor máximo, os limiares são de cada item e não há correção; caso contrário, são de cada par, e células vazias recebem correção de continuidade de 0,5. Uma matriz que não é positiva definida é suavizada, a menos que `$smooth` seja `false`. Um par que não pode ser estimado é `null`, e então nada é suavizado. Quando a correção leva as proporções acumuladas a 1 ou mais, os limiares perdem o sentido e o datastat devolve `null` nesse par (o `psych` para com erro ou devolve um valor arbitrário). Isso é comum quando as respostas mais altas são raras; juntar categorias raras ajuda.
- Nos dois, um item sem variação lança erro com o nome da coluna.
- Nos dados de validação, os resultados batem com o R dentro de 1e-9 (Pearson, alpha) e 5e-4 (policórica: o otimizador do R para antes). Na policórica, a diferença pode ser maior em pares com células vazias e associação quase perfeita, que os dados determinam mal. Ao contrário do `psych`, uma resposta que o modelo considera impossível é penalizada em vez de ignorada, o que importa em itens muito assimétricos e negativamente correlacionados.

## Econometria: `$ds->econometrics()`

`econometrics()` devolve um `DataStat\Econometrics` sobre os dados já carregados. Os exemplos usam o `panel.csv` sintético (notas de alunos inventadas), gerado como descrito em [testes](testes.md#comparação-com-o-r).

```php
$eco = DataStat\Dataset::fromCsv('bench/data/econometrics/panel.csv')->econometrics();

$fit = $eco->ols(
    'aprovado',
    ['log(renda)', 'horas', 'turno'],
    fixedEffects: ['escola', 'ano'],
    cluster: 'bairro',
);
$fit['coefficients']['horas'];   // ['estimate' => .., 'se' => .., 't' => .., 'p' => ..]

$eco->olsSplit('rede', 'aprovado', ['horas'], cluster: 'bairro');  // 'privada' => .., 'publica' => ..
```

`ols(string $response, array $terms, ?array $fixedEffects = null, ?string $cluster = null, ?array $reference = null, bool $removeSingletons = true)`; `olsSplit` recebe antes a coluna que separa os subgrupos.

| datastat | R (`fixest`) | Python (`pyfixest`) |
|---|---|---|
| `ols('y', ['x', 'log(z)'])` | `feols(y ~ x + log(z), d)` | `pf.feols("y ~ x + np.log(z)", df)` |
| `ols('y', ['factor(ano)'])` | `feols(y ~ factor(ano), d)` | `pf.feols("y ~ C(ano)", df)` |
| `fixedEffects: ['ano^escola', 'bairro']` | `\| ano^escola + bairro` | `\| ano:escola + bairro` |
| `cluster: 'escola'` | `vcov = ~escola` | `vcov={"CRV1": "escola"}` |
| `olsSplit('rede', ...)` | `split = ~rede` | um laço sobre `df.groupby('rede')` |

O resultado tem `coefficients` (nome => `estimate`, `se`, `t`, `p`), `n`, `r2`, `adjR2`, `withinR2` (`null` sem efeito fixo), `clusters` (`null` sem cluster), `removed` (`missing`, `singletons`) e `collinear` (termos descartados).

- **Termos** são uma coluna, `log(coluna)` ou `factor(coluna)`. Uma coluna de texto vira uma indicadora por nível, com o nome coluna + nível (`turnonoite`). Não há interações entre termos.
- **Referência:** o primeiro nível em ordem de bytes, que pode diferir do R com acentos ou maiúsculas misturadas. `reference: ['turno' => 'tarde']` escolhe outro.
- **Os dados precisam vir prontos:** ainda não há filtro nem recodificação. Linhas com célula vazia em alguma coluna usada, ou `log` de valor menor ou igual a zero, são descartadas e contadas.
- **`NA` no CSV é erro** em coluna usada na regressão: o `write.csv` do R grava assim por padrão. Use `na = ""`.
- **Efeitos fixos** podem combinar colunas com `^`. Grupos de uma linha só são removidos por padrão, repetidamente.
- **Erros padrão** agrupados quando há `cluster` (correção de amostra pequena dos padrões do `fixest`), `iid` sem ele. `se`, `t` e `p` são `null` quando não podem ser calculados, por exemplo `t` em um ajuste perfeito.
- **Termos colineares** são descartados. O datastat também descarta colunas colineares a menos de arredondamento, que o `fixest` pode manter com erro padrão sem sentido.
- **`olsSplit`:** um grupo que não pode ser estimado vem como `['error' => mensagem]`; erros na chamada lançam exceção. O número de grupos é limitado por `maxGroups`.
- No máximo 1.000 coeficientes e 200 milhões de valores (linhas × coeficientes, 1,6 GB fora do `memory_limit` do PHP). Colunas com muitos níveis vão em `fixedEffects`.
- Nos dados de validação, estimativas, erros padrão e valores p batem com o `fixest` 0.13.2 dentro de 1e-6 relativo (abaixo de 1e-4, dentro de 1e-10 absoluto).

## Diferenças em relação ao pandas

- Só célula vazia é ausente. O pandas também trata `NA`, `NaN`, `null` e outros como ausentes; aqui são texto.
- Uma coluna é numérica quando todo valor preenchido é um número finito. Zeros à esquerda (`007`), inteiros com mais de 15 dígitos e inteiros com `+` (`+5511999999999`) continuam texto. No pandas você usaria `dtype=str`.
- Não há separador de milhar.
- Chaves de grupo numéricas são reescritas como número: `1.50` vira `1.5`.
- Arquivo vazio gera erro.

## Erros

Todo problema lança `DataStat\Exception` (mensagens em inglês, com o número da linha quando houver).

## Limites e segurança

- A memória alocada pelo Rust **não** conta no `memory_limit` do PHP. Use `columns`, `maxRows` e um limite no contêiner.
- `maxRows` limita linhas, não bytes. Aspas não fechadas e registros maiores que 16 MiB geram erro.
- Aumentar muito `maxGroups` pode derrubar o processo PHP na montagem do array.
- `threads` vale `1` se o código não pedir mais: nenhuma requisição web fica paralela sozinha. O administrador pode limitar com `datastat.threads` no `php.ini` (`0`, o padrão, é sem teto; um valor inválido vale `1`); o código PHP não consegue aumentar. O resultado é o mesmo com qualquer número de threads.
- Só arquivos de 4 MB ou mais são divididos. A carga em paralelo usa memória extra enquanto une as colunas de texto.
- Com mais de uma thread, a regressão com efeitos fixos usa memória a mais: cerca de 4 vetores de um valor por linha para cada thread, também fora do `memory_limit`.
- No Linux, `max_execution_time` conta o tempo de CPU de todas as threads: com N threads ele pode estourar até N vezes mais cedo no relógio.
- Com PHP-FPM, todo worker que usa `threads` maior que 1 disputa os mesmos núcleos. Em um servidor movimentado, mantenha o padrão ou defina o teto.
- Com `open_basedir` ativo, a leitura é recusada.
- Nunca passe para `fromCsv` um caminho vindo do usuário.
