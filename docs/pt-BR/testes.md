# Testes e origem dos dados

Só é preciso Docker. Nenhum dado fica no repositório: você gera ou baixa em `bench/data/`, ignorado pelo git.

## Testes

```bash
docker build --target test .                             # testes em Rust
docker compose build
docker compose run --rm php85 php tests/extension.php    # testes em PHP (também php84)
```

## Comparação com o pandas

```bash
mkdir -p bench/data
docker compose run --rm php85 sh -c 'php bench/generate.php 100000 bench/data/validate.csv &&
  php tests/validate/dump.php bench/data/validate.csv > bench/data/validate.json &&
  php tests/validate/edge.php bench/data > bench/data/edge.json'
docker compose run --rm pandas sh -c 'python tests/validate/compare.py bench/data/validate.csv bench/data/validate.json &&
  python tests/validate/edge.py bench/data'
```

## Comparação com o R

O primeiro comando também grava os CSVs usados nos [exemplos de questionários](api.md#questionários-ds-survey). O gabarito vem do `psych` e do `fixest`, no serviço `r`; os comandos de econometria gravam o `panel.csv`.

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

## Origem dos dados

| Dado | Origem | Licença | Uso |
|---|---|---|---|
| Sintético (`id, nome, idade, latitude, longitude, quantidade, cidade`) | `php bench/generate.php <linhas> <arquivo>`, semente fixa, nomes inventados | parte deste projeto | benchmark, comparação com pandas |
| Respostas Likert (`likert.csv`, `uneven.csv`, `small.csv`) | `tests/validate/survey/generate.php`, semente fixa, inventadas | parte deste projeto | comparação com o R, exemplos |
| Notas de alunos (`panel.csv`) | `tests/validate/econometrics/generate.php`, semente fixa, inventadas | parte deste projeto | comparação com o `fixest`, exemplos |
| Casos difíceis | gravados por `tests/validate/edge.php` | parte deste projeto | IDs longos, coluna constante, Windows-1252 |
| GeoNames `allCountries` (13,5 milhões de linhas, 1,7 GB, separado por tabulação, sem cabeçalho) | <https://download.geonames.org/export/dump/allCountries.zip> | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), com crédito ao [GeoNames](https://www.geonames.org) | arquivo real grande |

O GeoNames é atualizado diariamente, então contagens e resultados mudam com o tempo.

## Benchmarks

Contra pandas e R, no host, na raiz do repositório e com a máquina livre (`smoke` confere os scripts com 10 mil linhas):

```bash
sh bench/compare/run.sh
```

```bash
docker compose run --rm php85 sh bench/run.sh        # sintético: 100 mil, 1 e 10 milhões de linhas
docker compose run --rm php85 sh bench/geonames.sh   # baixa cerca de 400 MB, usa cerca de 2 GB em disco
```

A rodada de 10 milhões precisa de cerca de 8 GB de memória livre.
