# datastat

[![ci](https://github.com/tecnical/datastat/actions/workflows/ci.yml/badge.svg)](https://github.com/tecnical/datastat/actions/workflows/ci.yml)
[![coverage](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/tecnical/datastat/badges/coverage.json)](https://github.com/tecnical/datastat/actions/workflows/ci.yml)
[![benchmarks](https://img.shields.io/badge/benchmarks-vs%20pandas%20%26%20R-blue)](#benchmarks)

A PHP extension written in Rust to analyze CSV files directly from PHP, without a helper microservice.

[Português (Brasil)](README.pt-BR.md)

> **Status: experimental (0.x).** The API may change.

```php
$sales = DataStat\Dataset::fromCsv('sales.csv', ['columns' => ['store', 'amount']]);

$sales->describe('amount');          // count, missing, mean, std, quartiles, min, max
$sales->groupBy('store', 'amount');  // count, sum, mean, min, max per store
```

Questionnaires (Likert scales), checked against R's `psych`:

```php
$answers = DataStat\Dataset::fromCsv('answers.csv');

$answers->correlationMatrix(['q1', 'q2', 'q3']);              // Pearson
$answers->survey()->frequencies('q1');                        // answer => count
$answers->survey()->cronbachAlpha(['q1', 'q2', 'q3']);
$answers->survey()->polychoricMatrix(['q1', 'q2', 'q3']);
```

## Benchmarks

10 million rows of synthetic data, Docker limited to 6 CPUs and 5.8 GB, against pandas 3.1.2, pyfixest 0.70.1 and R 4.5.1 (data.table, fixest). Time to load the CSV and compute, median of 3 runs; lower is better.

With all 6 cores (`['threads' => 0]`):

| Task | datastat | Python | R |
|---|---|---|---|
| Load and describe | 0.73 s | **0.68 s** | 0.99 s |
| Group by | **0.70 s** | 1.08 s | 1.03 s |
| Correlation | 0.82 s | **0.61 s** | 0.86 s |
| Regression with fixed effects | **3.6 s** | 13.8 s | 5.6 s |

On one core, which is the default:

| Task | datastat | Python | R |
|---|---|---|---|
| Load and describe | 2.00 s | 1.09 s | **0.96 s** |
| Group by | 1.85 s | 1.47 s | **1.00 s** |
| Correlation | 1.89 s | 1.07 s | **0.85 s** |
| Regression with fixed effects | 7.7 s | 12.2 s | **5.4 s** |

Peak memory:

| Task | datastat | Python | R |
|---|---|---|---|
| Load and describe | **365 MB** | 821 MB | 486 MB |
| Group by | **288 MB** | 821 MB | 549 MB |
| Regression, 1 core | **1.4 GB** | 4.4 GB | 2.5 GB |
| Regression, 6 cores | 2.7 GB | 4.8 GB | **2.5 GB** |

- One thread is the default so that a web request does not take every core by itself. On one core datastat is about 2x slower than R at simple operations.
- Polychoric correlation (10 items, 100 thousand answers): 0.05 s against 0.41 s with R's `psych`. There is no established Python library.
- `olsSplit` (the same regression in 50 groups, 10 million rows): 3.9 s on one core, 1.2 s on six.
- Against plain PHP at 1 million rows: about 9x less memory than loading arrays, and around 3x faster. Reading line by line in PHP uses less memory than datastat, but computes no quartiles. Every column is loaded unless you pass `columns`.

Method, every table and how to reproduce: [bench/RESULTS.md](bench/RESULTS.md) (Portuguese).

## How it works

datastat is a native PHP extension (`.so` on Linux and macOS, `.dll` on Windows). PHP loads it at startup, like `mbstring` or `gd`. Rust reads the CSV, keeps the columns in its own memory and does the math; only the results become PHP values. There is no server, no Python and no Composer autoloading involved.

## Functions

Grouped by class, in alphabetical order. The [API page](docs/en/api.md) says how each one treats empty cells and degenerate cases.

### General: `DataStat\Dataset`

| Function | What it does |
|---|---|
| `columns()` | Names of the loaded columns |
| `correlation($x, $y)` | Pearson's linear correlation, from -1 to 1, using the rows where both values exist |
| `correlationMatrix($columns)` | Pearson's correlation between every pair of the columns |
| `describe($column)` | Count, missing, mean, sample standard deviation, minimum, quartiles (linear interpolation) and maximum |
| `Dataset::fromCsv($path, $options)` | Loads a CSV file and returns a `Dataset` |
| `econometrics()` | Regression analysis over the loaded data |
| `groupBy($key, $value)` | Count, sum, mean, minimum and maximum of `$value` for each value of `$key` |
| `linearRegression($x, $y)` | Simple least squares line `y = slope * x + intercept`, with R² |
| `rowCount()` | Number of rows loaded |
| `survey()` | Questionnaire analysis over the loaded data |

### Econometrics: `DataStat\Econometrics`

| Function | What it does |
|---|---|
| `ols($response, $terms, ...)` | Linear regression by least squares, with categorical variables, fixed effects and clustered standard errors, matching R's `fixest::feols` |
| `olsSplit($split, $response, $terms, ...)` | The same regression once for each value of a column |

### Questionnaires: `DataStat\Survey`

| Function | What it does |
|---|---|
| `cronbachAlpha($columns)` | Internal consistency of a scale: how much its items vary together (raw alpha) |
| `frequencies($column)` | How many times each answer appears |
| `polychoricMatrix($columns, $smooth)` | Correlation between ordinal items, such as Likert answers, assuming each one cuts a normally distributed trait into categories; estimated by maximum likelihood |

## Documentation

| | |
|---|---|
| [Installation](docs/en/install.md) | Release binaries, Docker, building from source |
| [API and Python equivalents](docs/en/api.md) | Every method and option, side by side with pandas |
| [Testing and data sources](docs/en/testing.md) | How to reproduce tests and benchmarks |
| [Benchmark](bench/RESULTS.md) | Numbers and method (Portuguese) |
| [IDE stubs](stubs/datastat.stub.php) | Autocomplete for PhpStorm, VS Code and others |
| [Changelog](CHANGELOG.md) | |

## Contributing

Issues and pull requests are welcome. Run the checks in [testing](docs/en/testing.md) before opening one.

## License

MIT.
