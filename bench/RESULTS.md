# Benchmark

> Tempos medidos na **v0.1**. A v0.2 ainda precisa ser medida com a máquina ociosa.

Medido em 2026-12-27. Máquina com 32 GB de RAM; Docker Desktop (Windows) com 15,5 GB e 24 CPUs disponíveis. PHP 8.5.14 NTS em Alpine, `opcache` e JIT ligados nas três versões.

Reproduzir: `docker compose run --rm php85 sh bench/run.sh`

Tarefa: estatísticas de `quantidade` e agrupamento por `cidade`, em um CSV sintético de 7 colunas. Tempo é a mediana de 5 execuções; memória é o maior pico de RSS do processo.

| Linhas | Versão | Tempo (s) | Pico de memória (MB) |
|---|---|---|---|
| 100 mil | PHP com arrays | 0,19 | 94 |
| 100 mil | PHP em streaming | 0,13 | 25 |
| 100 mil | datastat | 0,07 | 30 |
| 1 milhão | PHP com arrays | 1,84 | 696 |
| 1 milhão | PHP em streaming | 1,22 | 25 |
| 1 milhão | datastat | 0,55 | 78 |
| 10 milhões | PHP com arrays | 36,45 | 6865 |
| 10 milhões | PHP em streaming | 13,11 | 25 |
| 10 milhões | datastat | 6,05 | 558 |

## Leitura dos números

- **Contra arrays** (1 milhão): 9x menos memória e 3,3x mais rápido. A meta era 5x menos memória ou 3x mais rápido.
- **Contra streaming:** o datastat é cerca de 2,2x mais rápido, mas **usa mais memória** (78 MB contra 25 MB; 558 MB contra 25 MB em 10 milhões). Se só contagem, soma, média, mínimo e máximo bastam, PHP em streaming é uma boa escolha e não exige extensão. A versão em streaming não calcula quartis.
- A versão com arrays guarda as linhas completas, como é comum; guardar só as colunas usadas gastaria menos.

## GeoNames

`docker compose run --rm php85 sh bench/geonames.sh`

`allCountries.txt`: 13.485.778 linhas, 19 colunas, 1,7 GB. `rowCount()` igual a `wc -l`. Leitura e um `describe` de latitude: **42,2 s e pico de 4,6 GB**.

Sem `columns`, todas as colunas são carregadas, inclusive textos longos quase sem repetição. Na v0.2, carregando só latitude e longitude (`'columns' => [4, 5]`), o pico caiu de 4,6 GB para **330 MB**.

Dados: [GeoNames](https://www.geonames.org), licença CC BY 4.0.
