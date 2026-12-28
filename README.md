# datastat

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

## Performance

At 1 million rows datastat used about 9x less memory than plain PHP loading arrays, and was around 3x faster. Plain PHP reading line by line uses less memory than datastat (but computes no quartiles). Every column is loaded unless you pass `columns`. See the [benchmark](bench/RESULTS.md).

Against pandas and R (10 million rows, 6 CPUs), with `'threads' => 0` datastat is in the same range at simple operations (0.7 to 0.8 s against 0.7 to 1.1 s) and is the fastest at fixed effects regression (4.2 s against 5.6 s for `fixest` and 12.6 s for `pyfixest`), at the cost of memory there (2.9 GB against 2.6 GB). On one core, the default, it is about 2x slower than R at simple operations (1.9 to 2.1 s) and the regression takes 8.1 s. It is also faster than R at polychoric correlation.

## Contributing

Issues and pull requests are welcome. Run the checks in [testing](docs/en/testing.md) before opening one.

## License

MIT.
