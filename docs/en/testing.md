# Testing and data sources

Only Docker is required. No data is stored in the repository: you generate or download it into `bench/data/`, which git ignores.

## Tests

```bash
docker build --target test .                             # Rust tests
docker compose build
docker compose run --rm php85 php tests/extension.php    # PHP tests (also php84)
```

## Comparison with pandas

```bash
mkdir -p bench/data
docker compose run --rm php85 sh -c 'php bench/generate.php 100000 bench/data/validate.csv &&
  php tests/validate/dump.php bench/data/validate.csv > bench/data/validate.json &&
  php tests/validate/edge.php bench/data > bench/data/edge.json'
docker compose run --rm pandas sh -c 'python tests/validate/compare.py bench/data/validate.csv bench/data/validate.json &&
  python tests/validate/edge.py bench/data'
```

## Comparison with R

The first command also writes the CSVs used in the [questionnaire examples](api.md#questionnaires-ds-survey). The reference comes from `psych` and `fixest` in the `r` service; the econometrics commands write `panel.csv`.

```bash
docker compose run --rm php85 php tests/validate/survey/generate.php bench/data/survey
docker compose run --rm r Rscript tests/validate/survey/reference.R bench/data/survey
docker compose run --rm php85 php tests/validate/survey/dump.php bench/data/survey
docker compose run --rm pandas python tests/validate/survey/compare.py bench/data/survey
docker compose run --rm php85 php tests/validate/econometrics/generate.php bench/data/econometrics
docker compose run --rm r Rscript tests/validate/econometrics/reference.R bench/data/econometrics
docker compose run --rm php85 php tests/validate/econometrics/dump.php bench/data/econometrics
docker compose run --rm pandas python tests/validate/econometrics/compare.py bench/data/econometrics
```

## Data sources

| Data | Origin | License | Used for |
|---|---|---|---|
| Synthetic (`id, nome, idade, latitude, longitude, quantidade, cidade`) | `php bench/generate.php <rows> <file>`, fixed seed, invented names | part of this project | benchmark, comparison with pandas |
| Likert answers (`likert.csv`, `uneven.csv`, `small.csv`) | `tests/validate/survey/generate.php`, fixed seed, invented | part of this project | comparison with R, examples |
| Student grades (`panel.csv`) | `tests/validate/econometrics/generate.php`, fixed seed, invented | part of this project | comparison with `fixest`, examples |
| Edge cases | written by `tests/validate/edge.php` | part of this project | long IDs, constant column, Windows-1252 |
| GeoNames `allCountries` (13.5 million rows, 1.7 GB, tab separated, no header) | <https://download.geonames.org/export/dump/allCountries.zip> | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), credit [GeoNames](https://www.geonames.org) | large real file |

GeoNames is updated daily, so row counts and results change over time.

## Benchmarks

Against pandas and R, run on the host from the repository root with the machine idle (`smoke` checks the scripts with 10 thousand rows):

```bash
sh bench/compare/run.sh
```

```bash
docker compose run --rm php85 sh bench/run.sh        # synthetic: 100k, 1M, 10M rows
docker compose run --rm php85 sh bench/geonames.sh   # downloads about 400 MB, needs about 2 GB of disk
```

The 10 million row run needs about 8 GB of free memory.
