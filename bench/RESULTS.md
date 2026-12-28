# Benchmark

Medido em 2026-12-27.

## datastat × Python × R

Reproduzir, na raiz do repositório e com a máquina livre: `sh bench/compare/run.sh`

Máquina com Docker Desktop (Windows) limitado a **6 CPUs e 5,8 GB**. PHP 8.5, pandas 3.1.2, pingouin 0.7.0, pyfixest 0.70.1, R 4.5.1 (data.table 1.17.8, psych 2.5.6, fixest 0.13.2). Arquivos CSV sintéticos com semente fixa, os mesmos para os três, cada ferramenta em seu contêiner. Tempo é a mediana de 3 execuções; memória é o maior pico de RSS. "Carga + cálculo" é medido dentro do processo, depois de carregar as bibliotecas; "processo inteiro" inclui a inicialização.

As linhas do datastat foram medidas de novo depois das correções da revisão, em uma segunda sessão na mesma máquina.

## Leitura dos números

Em 10 milhões de linhas, todos os núcleos, carga + cálculo:

| Tarefa | datastat | Python | R |
|---|---|---|---|
| Carga + describe | 3,01 s | 0,71 s | 0,98 s |
| group by | 2,79 s | 1,04 s | 1,04 s |
| Correlação | 2,90 s | 0,61 s | 0,89 s |
| Regressão com efeitos fixos | 9,72 s | 11,90 s | 5,64 s |

- **Nas operações simples o datastat é o mais lento**, de 2,7 a 4,8 vezes. Ele lê o CSV em um só núcleo.
- **Memória:** o datastat usa menos nas operações simples e na regressão (1,6 GB em 10 milhões, contra 2,5 GB do R e 4,7 GB do Python).
- **Policórica** (100 mil respostas): 0,08 s contra 0,42 s do R. Não há biblioteca estabelecida em Python.
- **Regressão com efeitos fixos:** o R é o mais rápido em 1 milhão e em 10 milhões.
- **Arquivos pequenos:** o processo inteiro do datastat é muito mais curto, porque não há bibliotecas para carregar.
- datastat usa um núcleo; as colunas "1" e "all" dele medem a mesma coisa e mostram a variação entre execuções.

As tabelas entre linguagens são da v0.4. A carga ficou mais rápida depois (ver "Entre versões do datastat"); a comparação não foi refeita.

## Tabelas

### alpha

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 10000 | 1 | datastat | 0.007 | 0.02 | 22 |
| 10000 | 1 | python | 0.005 | 1.16 | 172 |
| 10000 | 1 | r | 0.051 | 0.22 | 107 |
| 10000 | all | datastat | 0.006 | 0.02 | 22 |
| 10000 | all | python | 0.005 | 1.32 | 173 |
| 10000 | all | r | 0.056 | 0.27 | 107 |
| 100000 | 1 | datastat | 0.063 | 0.07 | 29 |
| 100000 | 1 | python | 0.025 | 1.18 | 194 |
| 100000 | 1 | r | 0.456 | 0.63 | 178 |
| 100000 | all | datastat | 0.059 | 0.07 | 29 |
| 100000 | all | python | 0.027 | 1.21 | 194 |
| 100000 | all | r | 0.461 | 0.66 | 178 |

### correlation

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.026 | 0.04 | 24 |
| 100000 | 1 | python | 0.014 | 0.24 | 77 |
| 100000 | 1 | r | 0.010 | 0.15 | 76 |
| 100000 | all | datastat | 0.028 | 0.04 | 24 |
| 100000 | all | python | 0.014 | 0.28 | 76 |
| 100000 | all | r | 0.010 | 0.18 | 76 |
| 1000000 | 1 | datastat | 0.284 | 0.29 | 48 |
| 1000000 | 1 | python | 0.100 | 0.32 | 139 |
| 1000000 | 1 | r | 0.080 | 0.21 | 112 |
| 1000000 | all | datastat | 0.288 | 0.30 | 48 |
| 1000000 | all | python | 0.067 | 0.33 | 171 |
| 1000000 | all | r | 0.076 | 0.23 | 112 |
| 10000000 | 1 | datastat | 2.882 | 2.90 | 288 |
| 10000000 | 1 | python | 1.072 | 1.31 | 784 |
| 10000000 | 1 | r | 0.820 | 0.95 | 486 |
| 10000000 | all | datastat | 2.896 | 2.91 | 288 |
| 10000000 | all | python | 0.606 | 0.88 | 821 |
| 10000000 | all | r | 0.892 | 1.06 | 486 |

### group_by

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.027 | 0.04 | 24 |
| 100000 | 1 | python | 0.020 | 0.25 | 77 |
| 100000 | 1 | r | 0.017 | 0.15 | 77 |
| 100000 | all | datastat | 0.029 | 0.04 | 24 |
| 100000 | all | python | 0.018 | 0.30 | 77 |
| 100000 | all | r | 0.017 | 0.19 | 77 |
| 1000000 | 1 | datastat | 0.305 | 0.32 | 48 |
| 1000000 | 1 | python | 0.143 | 0.36 | 130 |
| 1000000 | 1 | r | 0.103 | 0.24 | 120 |
| 1000000 | all | datastat | 0.291 | 0.30 | 48 |
| 1000000 | all | python | 0.119 | 0.39 | 176 |
| 1000000 | all | r | 0.099 | 0.26 | 120 |
| 10000000 | 1 | datastat | 3.143 | 3.16 | 288 |
| 10000000 | 1 | python | 1.431 | 1.66 | 603 |
| 10000000 | 1 | r | 0.994 | 1.14 | 548 |
| 10000000 | all | datastat | 2.789 | 2.81 | 288 |
| 10000000 | all | python | 1.044 | 1.31 | 821 |
| 10000000 | all | r | 1.043 | 1.21 | 549 |

### load_describe

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.033 | 0.04 | 25 |
| 100000 | 1 | python | 0.015 | 0.25 | 77 |
| 100000 | 1 | r | 0.013 | 0.14 | 76 |
| 100000 | all | datastat | 0.032 | 0.04 | 25 |
| 100000 | all | python | 0.015 | 0.29 | 76 |
| 100000 | all | r | 0.014 | 0.20 | 76 |
| 1000000 | 1 | datastat | 0.291 | 0.30 | 56 |
| 1000000 | 1 | python | 0.108 | 0.33 | 115 |
| 1000000 | 1 | r | 0.089 | 0.23 | 112 |
| 1000000 | all | datastat | 0.301 | 0.31 | 56 |
| 1000000 | all | python | 0.075 | 0.35 | 151 |
| 1000000 | all | r | 0.101 | 0.26 | 112 |
| 10000000 | 1 | datastat | 2.931 | 2.95 | 365 |
| 10000000 | 1 | python | 1.105 | 1.38 | 527 |
| 10000000 | 1 | r | 0.967 | 1.10 | 486 |
| 10000000 | all | datastat | 3.008 | 3.02 | 365 |
| 10000000 | all | python | 0.712 | 1.00 | 821 |
| 10000000 | all | r | 0.976 | 1.15 | 486 |

### ols_fe

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 100000 | 1 | datastat | 0.087 | 0.10 | 38 |
| 100000 | 1 | python | 0.859 | 1.20 | 216 |
| 100000 | 1 | r | 0.090 | 0.31 | 120 |
| 100000 | all | datastat | 0.097 | 0.11 | 38 |
| 100000 | all | python | 0.989 | 1.39 | 223 |
| 100000 | all | r | 0.103 | 0.35 | 120 |
| 1000000 | 1 | datastat | 0.980 | 0.99 | 183 |
| 1000000 | 1 | python | 1.727 | 2.11 | 651 |
| 1000000 | 1 | r | 0.613 | 0.83 | 330 |
| 1000000 | all | datastat | 1.010 | 1.02 | 183 |
| 1000000 | all | python | 1.563 | 1.94 | 745 |
| 1000000 | all | r | 0.641 | 0.90 | 330 |
| 10000000 | 1 | datastat | 9.816 | 9.84 | 1633 |
| 10000000 | 1 | python | 12.166 | 12.60 | 4202 |
| 10000000 | 1 | r | 5.563 | 5.85 | 2605 |
| 10000000 | all | datastat | 9.715 | 9.74 | 1633 |
| 10000000 | all | python | 11.902 | 16.00 | 4827 |
| 10000000 | all | r | 5.641 | 5.96 | 2605 |

### polychoric

| Linhas | Núcleos | Ferramenta | Carga + cálculo (s) | Processo inteiro (s) | Pico de memória (MB) |
|---|---|---|---|---|---|
| 10000 | 1 | datastat | 0.019 | 0.03 | 24 |
| 10000 | 1 | r | 0.348 | 0.53 | 90 |
| 10000 | all | datastat | 0.021 | 0.03 | 24 |
| 10000 | all | r | 0.333 | 0.54 | 90 |
| 100000 | 1 | datastat | 0.091 | 0.10 | 44 |
| 100000 | 1 | r | 0.404 | 0.59 | 134 |
| 100000 | all | datastat | 0.082 | 0.09 | 44 |
| 100000 | all | r | 0.420 | 0.64 | 135 |


## Entre versões do datastat

Medido em 2026-12-28, na mesma máquina e com os mesmos arquivos, versões alternadas, mediana de 5 execuções. `ext.php` carrega, descreve uma coluna e agrupa; `load.php` só carrega. Saídas idênticas e mesmo pico de memória em todas as versões. Reproduzir: `sh bench/versions.sh 2bb47d8 0.4.0 HEAD` (`2bb47d8` é a v0.1; os passos intermediários são os commits `41a489d` , `54b53ef` e `6b12e92`).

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
