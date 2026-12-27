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

## Methods

| Method | What it computes |
|---|---|
| `describe` | Count, missing, mean, sample standard deviation, minimum, quartiles (linear interpolation) and maximum of a column |
| `groupBy` | Count, sum, mean, minimum and maximum of a column for each value of another |
| `correlation`, `correlationMatrix` | Pearson's linear correlation, from -1 to 1, using the rows where both values exist |
| `linearRegression` | Simple least squares line `y = slope * x + intercept`, with R² |
| `survey()->frequencies` | How many times each answer appears |
| `survey()->cronbachAlpha` | Internal consistency of a scale: how much its items vary together (raw alpha) |
| `survey()->polychoricMatrix` | Correlation between ordinal items, such as Likert answers, assuming each one cuts a normally distributed trait into categories; estimated by maximum likelihood |

The [API page](docs/en/api.md) says how each method treats empty cells and degenerate cases.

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

## Contributing

Issues and pull requests are welcome. Run the checks in [testing](docs/en/testing.md) before opening one.

## License

MIT.
