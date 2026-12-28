# API and Python equivalents

Python examples assume `import pandas as pd` and `import numpy as np`.

## Loading: `Dataset::fromCsv(string $path, array $options = [])`

```php
$ds = DataStat\Dataset::fromCsv('/data/sales.csv', ['delimiter' => ';', 'decimal' => ',']);
```

```python
df = pd.read_csv('/data/sales.csv', sep=';', decimal=',')
```

| datastat option | Default | pandas equivalent |
|---|---|---|
| `delimiter` | `','` | `sep=` |
| `decimal` | `'.'` (or `','`) | `decimal=` |
| `header` | `true` | `header=0` / `header=None` |
| `columns` | all | `usecols=` |
| `encoding` | `'utf-8'` (or `'windows-1252'`) | `encoding=` (`'cp1252'`) |
| `quoting` | `true` | `quoting=csv.QUOTE_NONE` when `false` |
| `maxRows` | `5_000_000` | none. `nrows=` truncates; `maxRows` throws |
| `maxGroups` | `100_000` | none. Also caps matrix cells (316 columns by default) |
| `threads` | `1` | none. Threads used to load the file and by `ols`, `olsSplit` and `polychoricMatrix`; `0` means all allowed |

Without a header, columns are named `"0"`, `"1"`, ... and `columns` accepts those positions: `['columns' => [4, 5]]`. Loaded columns keep the file order.

## General methods

| datastat | pandas / numpy | Returns |
|---|---|---|
| `$ds->rowCount()` | `len(df)` | `int` |
| `$ds->columns()` | `df.columns.tolist()` | list of names |
| `$ds->describe('v')` | `df['v'].describe()` and `df['v'].isna().sum()` | `count, missing, mean, std, min, q1, median, q3, max` |
| `$ds->groupBy('k', 'v')` | `df.groupby('k')['v'].agg(['count','sum','mean','min','max'])` | array keyed by group |
| `$ds->correlation('x', 'y')` | `df['x'].corr(df['y'])` | `?float` |
| `$ds->linearRegression('x', 'y')` | see below | `slope, intercept, r2` |
| `$ds->correlationMatrix(['a', 'b', 'c'])` | `df[['a','b','c']].corr()` (R: `cor(x, use = "pairwise.complete.obs")`) | `['a' => ['a' => 1.0, 'b' => ...], ...]` |

pandas calls the quartiles `25%`, `50%` and `75%`; datastat calls them `q1`, `median` and `q3`.

```python
pairs = df[['x', 'y']].dropna()
slope, intercept = np.polyfit(pairs['x'], pairs['y'], 1)
r2 = pairs['x'].corr(pairs['y']) ** 2
```

A value that cannot be computed is `null` (for example numbers so large that the sums overflow, `std` with a single value, or a regression when `x` is constant).

## Questionnaires: `$ds->survey()`

`survey()` returns a `DataStat\Survey` over the data already loaded. The examples use the synthetic `likert.csv` (200 invented answers, items `q1` to `q12`), generated as shown in [testing](testing.md#comparison-with-r).

```php
$ds = DataStat\Dataset::fromCsv('bench/data/survey/likert.csv');
$survey = $ds->survey();
$items = ['q1', 'q2', 'q4', 'q5', 'q6'];

$survey->frequencies('q1');           // answer => count
$survey->cronbachAlpha($items);       // ?float
$survey->polychoricMatrix($items);    // same shape as correlationMatrix
```

| datastat | R | Python |
|---|---|---|
| `$survey->frequencies('q1')` | `table(x$q1)` | `df['q1'].value_counts().sort_index()` |
| `$survey->cronbachAlpha($items)` | `psych::alpha(x[items])$total$raw_alpha` | no pandas equivalent |
| `$survey->polychoricMatrix($items, $smooth = true)` | `psych::polychoric(x[items])$rho` | no pandas equivalent |

**Reverse-worded items** must be recoded before loading (in `likert.csv`, `q3` and `q9`). datastat never inverts an item.

- `frequencies` skips empty cells, orders answers like `groupBy` and is limited by `maxGroups`.
- `cronbachAlpha` is the raw alpha, from covariances of the pairwise complete rows. It is `null` when the total variance is zero or a pair of items has fewer than two complete rows.
- `polychoricMatrix` follows the `psych::polychoric` defaults: items must be integers spanning at most 8 categories; if all items reach the same maximum, thresholds come from each item and no correction is applied; otherwise they come from each pair, and empty cells get a 0.5 continuity correction. A matrix that is not positive definite is smoothed, unless `$smooth` is `false`. A pair that cannot be estimated is `null`, and then nothing is smoothed. When the correction pushes the accumulated proportions to 1 or beyond, the thresholds are meaningless and datastat returns `null` for that pair (`psych` stops with an error or returns an arbitrary value). This is common when the top answers are rare; merging rare categories helps.
- In both, an item with no variation throws, naming the column.
- On the validation data, results match R within 1e-9 (Pearson, alpha) and 5e-4 (polychoric: R's optimizer stops earlier). Polychoric values can differ more for pairs with empty cells and near-perfect association, which the data determine poorly. Unlike `psych`, an answer the model finds impossible is penalised rather than ignored, which matters for strongly skewed, negatively correlated items.

## Econometrics: `$ds->econometrics()`

`econometrics()` returns a `DataStat\Econometrics` over the data already loaded. The examples use the synthetic `panel.csv` (invented student grades), generated as shown in [testing](testing.md#comparison-with-r).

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

`ols(string $response, array $terms, ?array $fixedEffects = null, ?string $cluster = null, ?array $reference = null, bool $removeSingletons = true)`; `olsSplit` takes the column to split by before the same arguments.

| datastat | R (`fixest`) | Python (`pyfixest`) |
|---|---|---|
| `ols('y', ['x', 'log(z)'])` | `feols(y ~ x + log(z), d)` | `pf.feols("y ~ x + np.log(z)", df)` |
| `ols('y', ['factor(ano)'])` | `feols(y ~ factor(ano), d)` | `pf.feols("y ~ C(ano)", df)` |
| `fixedEffects: ['ano^escola', 'bairro']` | `\| ano^escola + bairro` | `\| ano:escola + bairro` |
| `cluster: 'escola'` | `vcov = ~escola` | `vcov={"CRV1": "escola"}` |
| `olsSplit('rede', ...)` | `split = ~rede` | a loop over `df.groupby('rede')` |

The result has `coefficients` (name => `estimate`, `se`, `t`, `p`), `n`, `r2`, `adjR2`, `withinR2` (`null` without fixed effects), `clusters` (`null` without a cluster), `removed` (`missing`, `singletons`) and `collinear` (terms dropped).

- **Terms** are a column, `log(column)` or `factor(column)`. A text column becomes one indicator per level, named column + level (`turnonoite`). There are no interactions between terms.
- **Reference level:** the first in byte order, which can differ from R with accents or mixed case. `reference: ['turno' => 'tarde']` picks another.
- **Data must be ready:** there is no filtering or recoding yet. Rows with an empty cell in any used column, or `log` of a value of zero or less, are dropped and counted.
- **`NA` in the CSV is an error** in a column used by the regression: R's `write.csv` writes it by default. Use `na = ""`.
- **Fixed effects** may combine columns with `^`. Groups of a single row are removed by default, repeatedly.
- **Standard errors** are clustered when `cluster` is given (small sample correction as `fixest`'s defaults), `iid` otherwise. `se`, `t` and `p` are `null` when they cannot be computed, for example `t` in a perfect fit.
- **Collinear terms** are dropped. datastat also drops columns that are collinear up to rounding, which `fixest` may keep with a meaningless standard error.
- **`olsSplit`:** a group that cannot be estimated is `['error' => message]`; mistakes in the call still throw. The number of groups is limited by `maxGroups`.
- At most 1,000 coefficients, and at most 200 million values (rows × coefficients, 1.6 GB outside PHP's `memory_limit`). Put columns with many levels in `fixedEffects`.
- On the validation data, estimates, standard errors and p-values match `fixest` 0.13.2 within a relative 1e-6 (for values below 1e-4, within an absolute 1e-10).

## Differences from pandas

- Only an empty cell is missing. pandas also treats `NA`, `NaN`, `null` and others as missing; here they are text.
- A column is numeric when every non-empty value is a finite number. Leading zeros (`007`), integers over 15 digits and integers with `+` (`+5511999999999`) stay text. In pandas you would pass `dtype=str`.
- No thousands separator.
- Numeric group keys are rewritten as numbers: `1.50` becomes `1.5`.
- An empty file throws.

## Errors

Every problem throws `DataStat\Exception` (messages in English, with the line number when there is one).

## Limits and security

- Memory allocated by Rust is **not** counted in PHP's `memory_limit`. Use `columns`, `maxRows` and a container limit.
- `maxRows` limits rows, not bytes. Unclosed quotes and records over 16 MiB are errors.
- Raising `maxGroups` too far can kill the PHP process when the result array is built.
- `threads` is `1` unless the code asks for more, so a web request never goes parallel by itself. The administrator can cap it with `datastat.threads` in `php.ini` (`0`, the default, means no cap; an invalid value means `1`); PHP code cannot raise it. The result is the same with any number of threads.
- Only files of 4 MB or more are split. Loading in parallel uses extra memory while text columns are merged.
- With more than one thread, a regression with fixed effects uses extra memory: about 4 vectors of one value per row for each thread, also outside `memory_limit`.
- On Linux, `max_execution_time` counts the CPU time of every thread: with N threads it can expire up to N times sooner on the clock.
- Under PHP-FPM, every worker that uses `threads` greater than 1 competes for the same cores. On a busy server, keep the default or set the cap.
- Reading is refused when `open_basedir` is set.
- Never pass user-supplied paths to `fromCsv`.
