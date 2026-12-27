# datastat

A PHP extension written in Rust to analyze CSV files directly from PHP, without a helper microservice.

[Português](README.md)

> **Status: 0.1, experimental.** The API may change.

## Install

Requires Docker. Targets PHP 8.4 and 8.5 (NTS), Alpine, Linux amd64.

```bash
git clone https://github.com/tecnical/datastat.git
cd datastat
docker build --build-arg PHP_IMAGE=php:8.5-cli-alpine -t my-php-datastat .
```

## Usage

```php
$ds = DataStat\Dataset::fromCsv('/data/sales.csv', [
    'delimiter' => ',',   // default
    'decimal'   => '.',   // default, or ','
    'header'    => true,  // without header, columns are "0", "1", ...
    'quoting'   => true,  // false for files without quoting
    'maxRows'   => 5_000_000,
    'maxGroups' => 100_000, // group limit for groupBy
]);

$ds->rowCount();
$ds->columns();
$ds->describe('value');                 // count, missing, mean, std, min, q1, median, q3, max
$ds->groupBy('store', 'value');         // per store: count, sum, mean, min, max
$ds->correlation('price', 'qty');       // float or null
$ds->linearRegression('price', 'qty');  // slope, intercept, r2
```

Errors throw `DataStat\Exception`.

## Behavior and limits

- UTF-8 only. A column is numeric when every non-empty value is a number; leading zeros (`007`) and integers longer than 15 digits keep it as text. No thousands separator.
- `std` is the sample standard deviation and quartiles use linear interpolation, as in pandas.
- Memory allocated by Rust is **not** counted in PHP's `memory_limit`.
- Unclosed quotes and records over 16 MiB are errors. `maxRows` limits rows, not bytes.
- `groupBy` refuses more than `maxGroups` groups; raising it too far can kill the PHP process.
- Every column is loaded, so wide files use a lot of memory.
- Reading is refused when `open_basedir` is set.
- Never pass user-supplied paths to `fromCsv`.

## Performance

At 1 million rows: 9x less memory and 3.3x faster than PHP loading arrays. Streaming PHP uses less memory than datastat. See [bench/RESULTS.md](bench/RESULTS.md) (in Portuguese).

## License

MIT.
