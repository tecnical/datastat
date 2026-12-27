# Changelog

## 0.3.0 - unreleased

- `correlationMatrix`: Pearson between several columns.
- `survey()`: `frequencies`, `cronbachAlpha` and `polychoricMatrix` for Likert questionnaires, checked against R's `psych`.

## 0.2.0 - 2026-12-27

- `columns` option: load only the columns you need.
- `encoding` option: `windows-1252`.
- Release binaries for Linux (glibc and musl), macOS and Windows.
- IDE stubs, API documentation with pandas equivalents, English README.
- An empty file is now an error; integers with `+` stay text; correlation stays within [-1, 1].
- Error messages are now in English.

## 0.1.0

- `fromCsv`, `rowCount`, `columns`, `describe`, `groupBy`, `correlation`, `linearRegression`.
