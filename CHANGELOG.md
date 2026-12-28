# Changelog

## 0.5.0 - 2026-12-28

- Loading a CSV is faster: about 30% less time than 0.4.0 on 10 million rows, with the same results and memory use.
- `fromCsv` option `threads` loads a file on several cores, with the same result (about 3.5x faster on 6 cores for 10 million rows). The default stays at one; `datastat.threads` in `php.ini` caps it.
- The same `threads` is used by `ols`, `olsSplit` and `polychoricMatrix`, with identical results.
- `olsSplit` no longer copies whole columns or scans the whole file for each group: faster and lighter, most of all with many rows or many groups.
- A regression on a constant response now reports `r2` and `adjR2` as null; rounding could make them 1.
- Windows-1252 files load without an allocation for each accented field.

## 0.4.0 - 2026-12-27

- `econometrics()`: `ols` and `olsSplit`, linear regression with categorical variables, fixed effects and clustered standard errors, checked against R's `fixest`.

## 0.3.0 - 2026-12-27

- `correlationMatrix`: Pearson between several columns.
- `survey()`: `frequencies`, `cronbachAlpha` and `polychoricMatrix` for Likert questionnaires, checked against R's `psych`.
- `maxGroups` also caps the number of cells in a matrix.
- Fix: values so large that the sums overflow give `null` in `correlation` and `linearRegression`, instead of `NAN` or a wrong number.

## 0.2.0 - 2026-12-27

- `columns` option: load only the columns you need.
- `encoding` option: `windows-1252`.
- Release binaries for Linux (glibc and musl), macOS and Windows.
- IDE stubs, API documentation with pandas equivalents, English README.
- An empty file is now an error; integers with `+` stay text; correlation stays within [-1, 1].
- Error messages are now in English.

## 0.1.0

- `fromCsv`, `rowCount`, `columns`, `describe`, `groupBy`, `correlation`, `linearRegression`.
