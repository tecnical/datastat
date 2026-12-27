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
| `maxGroups` | `100_000` | não há |

Sem cabeçalho, as colunas se chamam `"0"`, `"1"`, ... e `columns` aceita essas posições: `['columns' => [4, 5]]`. As colunas carregadas mantêm a ordem do arquivo.

## Métodos

| datastat | pandas / numpy | Retorno |
|---|---|---|
| `$ds->rowCount()` | `len(df)` | `int` |
| `$ds->columns()` | `df.columns.tolist()` | lista de nomes |
| `$ds->describe('v')` | `df['v'].describe()` e `df['v'].isna().sum()` | `count, missing, mean, std, min, q1, median, q3, max` |
| `$ds->groupBy('k', 'v')` | `df.groupby('k')['v'].agg(['count','sum','mean','min','max'])` | array com uma chave por grupo |
| `$ds->correlation('x', 'y')` | `df['x'].corr(df['y'])` | `?float` |
| `$ds->linearRegression('x', 'y')` | veja abaixo | `slope, intercept, r2` |

O pandas chama os quartis de `25%`, `50%` e `75%`; o datastat usa `q1`, `median` e `q3`.

```python
pares = df[['x', 'y']].dropna()
slope, intercept = np.polyfit(pares['x'], pares['y'], 1)
r2 = pares['x'].corr(pares['y']) ** 2
```

Um valor que não pode ser calculado é `null` (por exemplo, `std` com um único valor, ou a regressão quando `x` é constante).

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
- Com `open_basedir` ativo, a leitura é recusada.
- Nunca passe para `fromCsv` um caminho vindo do usuário.
