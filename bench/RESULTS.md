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
| Carga + describe | 0,79 s (2,06) | 0,69 s (1,12) | 0,97 s (0,96) |
| group by | 0,71 s (1,90) | 1,14 s (1,51) | 1,02 s (1,03) |
| Correlação | 0,68 s (1,94) | 0,70 s (1,04) | 0,86 s (0,86) |
| Regressão com efeitos fixos | 4,15 s (8,12) | 12,64 s (12,28) | 5,58 s (5,71) |

- **Com 6 núcleos** o datastat fica na mesma faixa dos outros nas operações simples e é o mais rápido na regressão.
- **Com 1 núcleo**, o padrão, ele ainda é o mais lento nas operações simples, cerca de 2 vezes o R.
- **Memória:** o datastat usa menos nas operações simples e, com 1 thread, na regressão (1,5 GB em 10 milhões, contra 2,6 GB do R e 4,5 GB do Python). Com 6 threads a regressão sobe para 2,9 GB, mais que o R.
- **Policórica** (100 mil respostas): 0,04 s contra 0,43 s do R. Não há biblioteca estabelecida em Python.
- **Arquivos pequenos:** o processo inteiro do datastat é muito mais curto, porque não há bibliotecas para carregar. Abaixo de 4 MB ele lê em uma thread.

## Tabelas

### alpha

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 10000 | 1 | datastat | 0.004 | 0.01 | 22 |
| 10000 | 1 | python | 0.004 | 1.16 | 172 |
| 10000 | 1 | r | 0.051 | 0.23 | 107 |
| 10000 | all | datastat | 0.004 | 0.01 | 22 |
| 10000 | all | python | 0.004 | 1.28 | 172 |
| 10000 | all | r | 0.054 | 0.26 | 107 |
| 100000 | 1 | datastat | 0.040 | 0.05 | 29 |
| 100000 | 1 | python | 0.022 | 1.21 | 194 |
| 100000 | 1 | r | 0.488 | 0.68 | 178 |
| 100000 | all | datastat | 0.043 | 0.05 | 29 |
| 100000 | all | python | 0.025 | 1.25 | 194 |
| 100000 | all | r | 0.471 | 0.67 | 178 |

### correlation

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.016 | 0.02 | 24 |
| 100000 | 1 | python | 0.016 | 0.25 | 76 |
| 100000 | 1 | r | 0.009 | 0.14 | 76 |
| 100000 | all | datastat | 0.019 | 0.03 | 24 |
| 100000 | all | python | 0.013 | 0.28 | 76 |
| 100000 | all | r | 0.010 | 0.18 | 76 |
| 1000000 | 1 | datastat | 0.197 | 0.21 | 48 |
| 1000000 | 1 | python | 0.102 | 0.34 | 139 |
| 1000000 | 1 | r | 0.078 | 0.22 | 111 |
| 1000000 | all | datastat | 0.069 | 0.08 | 48 |
| 1000000 | all | python | 0.069 | 0.36 | 171 |
| 1000000 | all | r | 0.075 | 0.24 | 112 |
| 10000000 | 1 | datastat | 1.942 | 1.96 | 288 |
| 10000000 | 1 | python | 1.042 | 1.34 | 783 |
| 10000000 | 1 | r | 0.859 | 1.02 | 486 |
| 10000000 | all | datastat | 0.677 | 0.70 | 288 |
| 10000000 | all | python | 0.699 | 1.01 | 821 |
| 10000000 | all | r | 0.855 | 1.03 | 486 |

### group_by

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.019 | 0.03 | 24 |
| 100000 | 1 | python | 0.022 | 0.26 | 76 |
| 100000 | 1 | r | 0.015 | 0.15 | 77 |
| 100000 | all | datastat | 0.017 | 0.03 | 24 |
| 100000 | all | python | 0.018 | 0.27 | 77 |
| 100000 | all | r | 0.016 | 0.18 | 78 |
| 1000000 | 1 | datastat | 0.186 | 0.20 | 48 |
| 1000000 | 1 | python | 0.152 | 0.39 | 130 |
| 1000000 | 1 | r | 0.101 | 0.25 | 120 |
| 1000000 | all | datastat | 0.062 | 0.07 | 48 |
| 1000000 | all | python | 0.118 | 0.41 | 176 |
| 1000000 | all | r | 0.092 | 0.26 | 120 |
| 10000000 | 1 | datastat | 1.903 | 1.92 | 289 |
| 10000000 | 1 | python | 1.511 | 1.76 | 603 |
| 10000000 | 1 | r | 1.031 | 1.18 | 548 |
| 10000000 | all | datastat | 0.710 | 0.73 | 288 |
| 10000000 | all | python | 1.141 | 1.44 | 821 |
| 10000000 | all | r | 1.023 | 1.19 | 549 |

### load_describe

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.019 | 0.03 | 25 |
| 100000 | 1 | python | 0.014 | 0.23 | 76 |
| 100000 | 1 | r | 0.011 | 0.15 | 76 |
| 100000 | all | datastat | 0.018 | 0.03 | 25 |
| 100000 | all | python | 0.017 | 0.29 | 76 |
| 100000 | all | r | 0.015 | 0.20 | 76 |
| 1000000 | 1 | datastat | 0.211 | 0.22 | 56 |
| 1000000 | 1 | python | 0.113 | 0.35 | 114 |
| 1000000 | 1 | r | 0.095 | 0.22 | 111 |
| 1000000 | all | datastat | 0.082 | 0.09 | 56 |
| 1000000 | all | python | 0.077 | 0.36 | 151 |
| 1000000 | all | r | 0.096 | 0.26 | 112 |
| 10000000 | 1 | datastat | 2.063 | 2.08 | 365 |
| 10000000 | 1 | python | 1.121 | 1.38 | 527 |
| 10000000 | 1 | r | 0.958 | 1.10 | 486 |
| 10000000 | all | datastat | 0.788 | 0.81 | 365 |
| 10000000 | all | python | 0.690 | 0.99 | 821 |
| 10000000 | all | r | 0.965 | 1.13 | 486 |

### ols_fe

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.077 | 0.08 | 36 |
| 100000 | 1 | python | 0.891 | 1.27 | 214 |
| 100000 | 1 | r | 0.098 | 0.33 | 120 |
| 100000 | all | datastat | 0.068 | 0.08 | 50 |
| 100000 | all | python | 0.942 | 1.37 | 222 |
| 100000 | all | r | 0.104 | 0.36 | 120 |
| 1000000 | 1 | datastat | 0.899 | 0.91 | 168 |
| 1000000 | 1 | python | 1.743 | 2.12 | 650 |
| 1000000 | 1 | r | 0.654 | 0.88 | 330 |
| 1000000 | all | datastat | 0.411 | 0.42 | 318 |
| 1000000 | all | python | 1.554 | 1.95 | 745 |
| 1000000 | all | r | 0.669 | 0.95 | 330 |
| 10000000 | 1 | datastat | 8.119 | 8.15 | 1481 |
| 10000000 | 1 | python | 12.275 | 12.96 | 4459 |
| 10000000 | 1 | r | 5.713 | 6.01 | 2605 |
| 10000000 | all | datastat | 4.154 | 4.18 | 2883 |
| 10000000 | all | python | 12.642 | 14.98 | 4584 |
| 10000000 | all | r | 5.583 | 5.90 | 2605 |

### polychoric

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 10000 | 1 | datastat | 0.018 | 0.03 | 24 |
| 10000 | 1 | r | 0.364 | 0.54 | 90 |
| 10000 | all | datastat | 0.008 | 0.02 | 24 |
| 10000 | all | r | 0.363 | 0.56 | 90 |
| 100000 | 1 | datastat | 0.065 | 0.07 | 45 |
| 100000 | 1 | r | 0.427 | 0.60 | 134 |
| 100000 | all | datastat | 0.044 | 0.05 | 44 |
| 100000 | all | r | 0.428 | 0.62 | 135 |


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

## Cálculos em várias threads

Só o cálculo, sem a carga, PHP 8.5, 6 CPUs, mediana de 5 execuções em 1 milhão de linhas e de 3 em 10 milhões. `ols` com dois efeitos fixos e cluster; `olsSplit` é a mesma regressão em 50 grupos; a policórica tem 10 itens e 100 mil respostas. `threads=0` usa todas. Reproduzir: `sh bench/analyses.sh`.

| Análise | Linhas | libc | 1 | 2 | 4 | 0 (6) |
|---|---|---|---|---|---|---|
| ols | 1 milhão | musl | 0,49 s | 0,37 s | 0,33 s | 0,29 s |
| ols | 1 milhão | glibc | 0,39 s | 0,30 s | 0,27 s | 0,26 s |
| ols | 10 milhões | musl | 4,61 s | 3,50 s | 3,22 s | 2,95 s |
| ols | 10 milhões | glibc | 4,42 s | 3,52 s | 3,21 s | 3,12 s |
| olsSplit | 1 milhão | musl | 2,06 s | 1,23 s | 0,77 s | 0,62 s |
| olsSplit | 1 milhão | glibc | 1,12 s | 0,65 s | 0,42 s | 0,33 s |
| olsSplit | 10 milhões | musl | 22,38 s | 12,62 s | 7,76 s | 6,15 s |
| olsSplit | 10 milhões | glibc | 21,70 s | 12,10 s | 7,23 s | 5,72 s |
| policórica | 100 mil | musl | 0,033 s | 0,024 s | 0,018 s | 0,017 s |
| policórica | 100 mil | glibc | 0,033 s | 0,019 s | 0,016 s | 0,015 s |

- `olsSplit` é o que mais ganha, de 3,6 a 3,8 vezes em 10 milhões: cada grupo vai em uma thread.
- `ols` ganha pouco, cerca de 1,5 vez: só a absorção dos efeitos fixos é paralela.
- Em cada libc o resultado é idêntico, bit a bit, com qualquer número de threads. Entre musl e glibc a policórica difere até 5×10⁻⁸, por causa da biblioteca matemática; isso já acontecia antes das threads.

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
