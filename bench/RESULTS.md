# Benchmark

Medido em 2026-12-28, salvo onde indicado.

## datastat × Python × R

Reproduzir, na raiz do repositório e com a máquina livre: `sh bench/compare/run.sh`

Máquina com Docker Desktop (Windows) limitado a **6 CPUs e 5,8 GB**. PHP 8.5, pandas 3.1.2, pingouin 0.7.0, pyfixest 0.70.1, R 4.5.1 (data.table 1.17.8, psych 2.5.6, fixest 0.13.2). Arquivos CSV sintéticos com semente fixa, os mesmos para os três, cada ferramenta em seu contêiner. Tempo é a mediana de 3 execuções; memória é o maior pico de RSS. "Carga + cálculo" é medido dentro do processo, depois de carregar as bibliotecas; "processo inteiro" inclui a inicialização.

Nas linhas "all" o datastat foi chamado com `'threads' => 6`; o padrão da extensão é 1 thread.

## Leitura dos números

Em 10 milhões de linhas, carga + cálculo, 6 núcleos (entre parênteses, 1 núcleo):

| Tarefa | datastat | Python | R |
|---|---|---|---|
| Carga + describe | 0,84 s (2,01) | 0,68 s (1,09) | 0,97 s (0,94) |
| group by | 0,70 s (1,83) | 1,06 s (1,52) | 1,02 s (0,97) |
| Correlação | 0,74 s (1,92) | 0,63 s (1,00) | 0,86 s (0,88) |
| Regressão com efeitos fixos | 5,67 s (8,10) | 14,37 s (11,69) | 5,79 s (5,61) |

- **Com 6 núcleos** o datastat fica na mesma faixa dos outros: o mais rápido no group by, entre os dois na carga e na correlação, e empatado com o R na regressão.
- **Com 1 núcleo** ele ainda é o mais lento nas operações simples, cerca de 2 vezes o R.
- Só a leitura do arquivo é paralela. Os cálculos usam uma thread, e por isso a regressão ganha menos.
- **Memória:** o datastat usa menos nas operações simples e na regressão (1,6 GB em 10 milhões, contra 2,5 GB do R e 4,4 GB do Python).
- **Policórica** (100 mil respostas): 0,06 s contra 0,42 s do R. Não há biblioteca estabelecida em Python.
- **Arquivos pequenos:** o processo inteiro do datastat é muito mais curto, porque não há bibliotecas para carregar. Abaixo de 4 MB ele lê em uma thread.

## Tabelas

### alpha

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 10000 | 1 | datastat | 0.005 | 0.01 | 22 |
| 10000 | 1 | python | 0.004 | 1.17 | 172 |
| 10000 | 1 | r | 0.049 | 0.22 | 107 |
| 10000 | all | datastat | 0.004 | 0.01 | 22 |
| 10000 | all | python | 0.005 | 1.28 | 172 |
| 10000 | all | r | 0.053 | 0.25 | 107 |
| 100000 | 1 | datastat | 0.043 | 0.05 | 29 |
| 100000 | 1 | python | 0.020 | 1.21 | 194 |
| 100000 | 1 | r | 0.484 | 0.66 | 178 |
| 100000 | all | datastat | 0.042 | 0.05 | 29 |
| 100000 | all | python | 0.023 | 1.25 | 194 |
| 100000 | all | r | 0.469 | 0.67 | 178 |

### correlation

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.017 | 0.03 | 24 |
| 100000 | 1 | python | 0.014 | 0.24 | 76 |
| 100000 | 1 | r | 0.010 | 0.15 | 76 |
| 100000 | all | datastat | 0.019 | 0.03 | 24 |
| 100000 | all | python | 0.015 | 0.30 | 76 |
| 100000 | all | r | 0.010 | 0.18 | 76 |
| 1000000 | 1 | datastat | 0.187 | 0.20 | 48 |
| 1000000 | 1 | python | 0.102 | 0.35 | 139 |
| 1000000 | 1 | r | 0.070 | 0.20 | 111 |
| 1000000 | all | datastat | 0.075 | 0.09 | 48 |
| 1000000 | all | python | 0.070 | 0.36 | 171 |
| 1000000 | all | r | 0.079 | 0.23 | 112 |
| 10000000 | 1 | datastat | 1.915 | 1.93 | 288 |
| 10000000 | 1 | python | 1.001 | 1.26 | 784 |
| 10000000 | 1 | r | 0.879 | 1.03 | 486 |
| 10000000 | all | datastat | 0.739 | 0.76 | 288 |
| 10000000 | all | python | 0.628 | 0.92 | 821 |
| 10000000 | all | r | 0.855 | 1.02 | 486 |

### group_by

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.017 | 0.03 | 24 |
| 100000 | 1 | python | 0.020 | 0.27 | 76 |
| 100000 | 1 | r | 0.020 | 0.17 | 77 |
| 100000 | all | datastat | 0.018 | 0.03 | 24 |
| 100000 | all | python | 0.024 | 0.31 | 76 |
| 100000 | all | r | 0.016 | 0.17 | 77 |
| 1000000 | 1 | datastat | 0.189 | 0.20 | 48 |
| 1000000 | 1 | python | 0.154 | 0.40 | 130 |
| 1000000 | 1 | r | 0.100 | 0.23 | 120 |
| 1000000 | all | datastat | 0.072 | 0.09 | 48 |
| 1000000 | all | python | 0.133 | 0.43 | 176 |
| 1000000 | all | r | 0.101 | 0.26 | 120 |
| 10000000 | 1 | datastat | 1.834 | 1.85 | 288 |
| 10000000 | 1 | python | 1.518 | 1.78 | 603 |
| 10000000 | 1 | r | 0.970 | 1.10 | 548 |
| 10000000 | all | datastat | 0.699 | 0.72 | 288 |
| 10000000 | all | python | 1.056 | 1.34 | 821 |
| 10000000 | all | r | 1.022 | 1.18 | 549 |

### load_describe

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.018 | 0.03 | 25 |
| 100000 | 1 | python | 0.014 | 0.25 | 76 |
| 100000 | 1 | r | 0.012 | 0.14 | 76 |
| 100000 | all | datastat | 0.018 | 0.03 | 25 |
| 100000 | all | python | 0.016 | 0.31 | 76 |
| 100000 | all | r | 0.014 | 0.19 | 76 |
| 1000000 | 1 | datastat | 0.203 | 0.21 | 56 |
| 1000000 | 1 | python | 0.112 | 0.34 | 115 |
| 1000000 | 1 | r | 0.087 | 0.22 | 111 |
| 1000000 | all | datastat | 0.089 | 0.10 | 56 |
| 1000000 | all | python | 0.077 | 0.35 | 151 |
| 1000000 | all | r | 0.092 | 0.25 | 112 |
| 10000000 | 1 | datastat | 2.009 | 2.03 | 365 |
| 10000000 | 1 | python | 1.091 | 1.33 | 527 |
| 10000000 | 1 | r | 0.935 | 1.07 | 486 |
| 10000000 | all | datastat | 0.841 | 0.86 | 365 |
| 10000000 | all | python | 0.680 | 0.95 | 821 |
| 10000000 | all | r | 0.973 | 1.14 | 486 |

### ols_fe

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.075 | 0.09 | 38 |
| 100000 | 1 | python | 0.882 | 1.24 | 217 |
| 100000 | 1 | r | 0.094 | 0.33 | 120 |
| 100000 | all | datastat | 0.076 | 0.09 | 38 |
| 100000 | all | python | 0.953 | 1.36 | 225 |
| 100000 | all | r | 0.098 | 0.37 | 120 |
| 1000000 | 1 | datastat | 0.865 | 0.88 | 183 |
| 1000000 | 1 | python | 1.686 | 2.03 | 665 |
| 1000000 | 1 | r | 0.670 | 0.93 | 330 |
| 1000000 | all | datastat | 0.611 | 0.62 | 183 |
| 1000000 | all | python | 1.534 | 1.95 | 742 |
| 1000000 | all | r | 0.674 | 0.94 | 330 |
| 10000000 | 1 | datastat | 8.096 | 8.12 | 1633 |
| 10000000 | 1 | python | 11.692 | 12.25 | 4457 |
| 10000000 | 1 | r | 5.612 | 5.90 | 2605 |
| 10000000 | all | datastat | 5.673 | 5.70 | 1634 |
| 10000000 | all | python | 14.374 | 17.73 | 4472 |
| 10000000 | all | r | 5.789 | 6.13 | 2605 |

### polychoric

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 10000 | 1 | datastat | 0.019 | 0.03 | 24 |
| 10000 | 1 | r | 0.350 | 0.53 | 90 |
| 10000 | all | datastat | 0.017 | 0.03 | 24 |
| 10000 | all | r | 0.335 | 0.53 | 90 |
| 100000 | 1 | datastat | 0.064 | 0.07 | 44 |
| 100000 | 1 | r | 0.428 | 0.60 | 134 |
| 100000 | all | datastat | 0.063 | 0.07 | 44 |
| 100000 | all | r | 0.422 | 0.62 | 135 |


## Leitura em várias threads

`load.php`, só a carga, mediana de 5 execuções, 6 CPUs, PHP 8.5. `threads=0` usa todas. Reproduzir: `sh bench/threads.sh`.

| Linhas | libc | 1 | 2 | 4 | 0 (6) |
|---|---|---|---|---|---|
| 1 milhão | musl (Alpine) | 0,41 s | 0,27 s | 0,17 s | 0,15 s |
| 1 milhão | glibc | 0,38 s | 0,25 s | 0,14 s | 0,13 s |
| 10 milhões | musl (Alpine) | 4,03 s | 2,49 s | 1,54 s | 1,16 s |
| 10 milhões | glibc | 3,93 s | 2,25 s | 1,31 s | 1,01 s |

Em 10 milhões, 6 threads são 3,5 vezes (musl) e 3,9 vezes (glibc) mais rápidas que 1. O pico de memória é o mesmo com qualquer número de threads (483 MB e 487 MB).

Com 1 thread não houve regressão relevante em relação à versão anterior à leitura paralela (`sh bench/versions.sh d17b859 HEAD`, 10 milhões): `load.php` 3,85 s para 3,91 s e `ext.php` 4,05 s para 4,14 s, com as mesmas saídas.

## Entre versões do datastat

Antes da leitura paralela, com 1 thread. Medido em 2026-12-28, na mesma máquina e com os mesmos arquivos, versões alternadas, mediana de 5 execuções. `ext.php` carrega, descreve uma coluna e agrupa; `load.php` só carrega. Saídas idênticas e mesmo pico de memória em todas as versões. Reproduzir: `sh bench/versions.sh 2bb47d8 0.4.0 HEAD` (`2bb47d8` é a v0.1; os passos intermediários são os commits `41a489d`, `54b53ef` e `6b12e92`).

| Script | Linhas | v0.1 | v0.4 | v0.5 |
|---|---|---|---|---|
| ext.php | 100 mil | 0,07 s | 0,07 s | 0,05 s |
| ext.php | 1 milhão | 0,56 s | 0,60 s | 0,42 s |
| ext.php | 10 milhões | 5,29 s | 5,71 s | 3,93 s |
| load.php | 100 mil | 0,07 s | 0,07 s | 0,05 s |
| load.php | 1 milhão | 0,54 s | 0,57 s | 0,39 s |
| load.php | 10 milhões | 5,08 s | 5,49 s | 3,74 s |

Na v0.5 a leitura é cerca de 32% mais rápida que na v0.4 e 26% mais rápida que na v0.1, em 10 milhões de linhas, ainda em um só núcleo. O ganho vem de duas mudanças, medidas uma a uma (`load.php`, 10 milhões):

- nenhuma alocação por registro em UTF-8: 5,45 s para 4,57 s e, ao remover uma que ainda sobrava, 4,38 s para 3,74 s;
- conversão de números mais rápida: 4,57 s para 4,38 s.

As medidas intermediárias são de rodadas anteriores, no mesmo dia.

A lentidão em relação à v0.1 vinha do carregamento, porque `load.php` já a mostrava sozinho. Ela deixou de existir.

## datastat × PHP puro (v0.1)

> Medido em outro ambiente: Docker com 15,5 GB e 24 CPUs, máquina com 32 GB.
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
