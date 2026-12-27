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
| `maxGroups` | `100_000` | none |

Without a header, columns are named `"0"`, `"1"`, ... and `columns` accepts those positions: `['columns' => [4, 5]]`. Loaded columns keep the file order.

## Methods

| datastat | pandas / numpy | Returns |
|---|---|---|
| `$ds->rowCount()` | `len(df)` | `int` |
| `$ds->columns()` | `df.columns.tolist()` | list of names |
| `$ds->describe('v')` | `df['v'].describe()` and `df['v'].isna().sum()` | `count, missing, mean, std, min, q1, median, q3, max` |
| `$ds->groupBy('k', 'v')` | `df.groupby('k')['v'].agg(['count','sum','mean','min','max'])` | array keyed by group |
| `$ds->correlation('x', 'y')` | `df['x'].corr(df['y'])` | `?float` |
| `$ds->linearRegression('x', 'y')` | see below | `slope, intercept, r2` |

pandas calls the quartiles `25%`, `50%` and `75%`; datastat calls them `q1`, `median` and `q3`.

```python
pairs = df[['x', 'y']].dropna()
slope, intercept = np.polyfit(pairs['x'], pairs['y'], 1)
r2 = pairs['x'].corr(pairs['y']) ** 2
```

A value that cannot be computed is `null` (for example `std` with a single value, or a regression when `x` is constant).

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
- Reading is refused when `open_basedir` is set.
- Never pass user-supplied paths to `fromCsv`.
