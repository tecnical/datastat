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

## Tabelas

#1 [internal] load local bake definitions
#1 reading from stdin 558B done
#1 DONE 0.0s

#2 [internal] load build definition from python.Dockerfile
#2 transferring dockerfile: 260B done
#2 DONE 0.0s

#3 [internal] load metadata for docker.io/library/python:3.12-slim
#3 DONE 1.4s

#4 [internal] load .dockerignore
#4 transferring context: 2B done
#4 DONE 0.0s

#5 [1/3] FROM docker.io/library/python:3.12-slim@sha256:df5f432ededef71dda688441d1e57f631b2427541ac6cce5cf65da41745d3f76
#5 resolve docker.io/library/python:3.12-slim@sha256:df5f432ededef71dda688441d1e57f631b2427541ac6cce5cf65da41745d3f76 0.0s done
#5 sha256:7e491ac8ab84d7386bdafa69ec97ad3503f4e0f958386f3b4174afb4d3ed9158 0B / 248B 0.2s
#5 sha256:7e491ac8ab84d7386bdafa69ec97ad3503f4e0f958386f3b4174afb4d3ed9158 248B / 248B 0.2s done
#5 sha256:00bfd61f23e6dc859d54b11457108667a7c8e9714bb6d694d7b09b95d9da4964 0B / 12.13MB 0.3s
#5 sha256:a60f705b6f2be224b2b7e953f0ca53465e9738ff1e549a65b77864c3252bdfcd 0B / 1.25MB 0.2s
#5 sha256:00bfd61f23e6dc859d54b11457108667a7c8e9714bb6d694d7b09b95d9da4964 3.15MB / 12.13MB 0.6s
#5 sha256:a60f705b6f2be224b2b7e953f0ca53465e9738ff1e549a65b77864c3252bdfcd 1.25MB / 1.25MB 0.7s done
#5 sha256:00bfd61f23e6dc859d54b11457108667a7c8e9714bb6d694d7b09b95d9da4964 8.39MB / 12.13MB 0.9s
#5 extracting sha256:a60f705b6f2be224b2b7e953f0ca53465e9738ff1e549a65b77864c3252bdfcd 0.1s done
#5 sha256:00bfd61f23e6dc859d54b11457108667a7c8e9714bb6d694d7b09b95d9da4964 11.53MB / 12.13MB 1.1s
#5 sha256:00bfd61f23e6dc859d54b11457108667a7c8e9714bb6d694d7b09b95d9da4964 12.13MB / 12.13MB 1.1s done
#5 extracting sha256:00bfd61f23e6dc859d54b11457108667a7c8e9714bb6d694d7b09b95d9da4964
#5 extracting sha256:00bfd61f23e6dc859d54b11457108667a7c8e9714bb6d694d7b09b95d9da4964 0.3s done
#5 DONE 1.4s

#5 [1/3] FROM docker.io/library/python:3.12-slim@sha256:df5f432ededef71dda688441d1e57f631b2427541ac6cce5cf65da41745d3f76
#5 extracting sha256:7e491ac8ab84d7386bdafa69ec97ad3503f4e0f958386f3b4174afb4d3ed9158 0.0s done
#5 DONE 1.4s

#6 [2/3] RUN apt-get update && apt-get install -y --no-install-recommends time && rm -rf /var/lib/apt/lists/*
#6 0.302 Hit:1 http://deb.debian.org/debian trixie InRelease
#6 0.302 Get:2 http://deb.debian.org/debian trixie-updates InRelease [47.3 kB]
#6 0.309 Get:3 http://deb.debian.org/debian-security trixie-security InRelease [43.4 kB]
#6 0.322 Get:4 http://deb.debian.org/debian trixie/main amd64 Packages [9679 kB]
#6 0.800 Get:5 http://deb.debian.org/debian trixie-updates/main amd64 Packages [1108 B]
#6 0.801 Get:6 http://deb.debian.org/debian-security trixie-security/main amd64 Packages [322 kB]
#6 1.385 Fetched 10.1 MB in 1s (8550 kB/s)
#6 1.385 Reading package lists...
#6 1.856 Reading package lists...
#6 2.300 Building dependency tree...
#6 2.411 Reading state information...
#6 2.570 The following NEW packages will be installed:
#6 2.570   time
#6 2.636 0 upgraded, 1 newly installed, 0 to remove and 0 not upgraded.
#6 2.636 Need to get 50.8 kB of archives.
#6 2.636 After this operation, 132 kB of additional disk space will be used.
#6 2.636 Get:1 http://deb.debian.org/debian trixie/main amd64 time amd64 1.9-0.2 [50.8 kB]
#6 2.757 debconf: unable to initialize frontend: Dialog
#6 2.757 debconf: (TERM is not set, so the dialog frontend is not usable.)
#6 2.757 debconf: falling back to frontend: Readline
#6 2.758 debconf: unable to initialize frontend: Readline
#6 2.758 debconf: (Can't locate Term/ReadLine.pm in @INC (you may need to install the Term::ReadLine module) (@INC entries checked: /etc/perl /usr/local/lib/x86_64-linux-gnu/perl/5.40.1 /usr/local/share/perl/5.40.1 /usr/lib/x86_64-linux-gnu/perl5/5.40 /usr/share/perl5 /usr/lib/x86_64-linux-gnu/perl-base /usr/lib/x86_64-linux-gnu/perl/5.40 /usr/share/perl/5.40 /usr/local/lib/site_perl) at /usr/share/perl5/Debconf/FrontEnd/Readline.pm line 8, <STDIN> line 1.)
#6 2.758 debconf: falling back to frontend: Teletype
#6 2.761 debconf: unable to initialize frontend: Teletype
#6 2.761 debconf: (This frontend requires a controlling tty.)
#6 2.761 debconf: falling back to frontend: Noninteractive
#6 3.225 Fetched 50.8 kB in 0s (874 kB/s)
#6 3.240 Selecting previously unselected package time.
#6 3.240 (Reading database ... (Reading database ... 5%(Reading database ... 10%(Reading database ... 15%(Reading database ... 20%(Reading database ... 25%(Reading database ... 30%(Reading database ... 35%(Reading database ... 40%(Reading database ... 45%(Reading database ... 50%(Reading database ... 55%(Reading database ... 60%(Reading database ... 65%(Reading database ... 70%(Reading database ... 75%(Reading database ... 80%(Reading database ... 85%(Reading database ... 90%(Reading database ... 95%(Reading database ... 100%(Reading database ... 5657 files and directories currently installed.)
#6 3.262 Preparing to unpack .../time_1.9-0.2_amd64.deb ...
#6 3.265 Unpacking time (1.9-0.2) ...
#6 3.287 Setting up time (1.9-0.2) ...
#6 DONE 3.3s

#7 [3/3] RUN pip install --no-cache-dir pandas==3.1.2 numpy==2.5.5 pingouin==0.7.0 pyfixest==0.70.1
#7 1.253 Collecting pandas==3.1.2
#7 1.346   Downloading pandas-3.1.2-cp312-cp312-manylinux_2_24_x86_64.manylinux_2_28_x86_64.whl.metadata (16 kB)
#7 1.489 Collecting numpy==2.5.5
#7 1.497   Downloading numpy-2.5.5-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl.metadata (6.6 kB)
#7 1.640 Collecting pingouin==0.7.0
#7 1.647   Downloading pingouin-0.7.0-py3-none-any.whl.metadata (19 kB)
#7 1.828 Collecting pyfixest==0.70.1
#7 1.835   Downloading pyfixest-0.70.1-cp312-cp312-manylinux2014_x86_64.manylinux_2_17_x86_64.whl.metadata (38 kB)
#7 1.851 Collecting python-dateutil>=2.9.0 (from pandas==3.1.2)
#7 1.857   Downloading python_dateutil-4.0.0-py3-none-any.whl.metadata (7.3 kB)
#7 1.934 Collecting matplotlib>=3.10.1 (from pingouin==0.7.0)
#7 1.940   Downloading matplotlib-3.11.2-cp312-cp312-manylinux2014_x86_64.manylinux_2_17_x86_64.whl.metadata (80 kB)
#7 2.102 Collecting pandas_flavor (from pingouin==0.7.0)
#7 2.109   Downloading pandas_flavor-0.8.1-py3-none-any.whl.metadata (6.6 kB)
#7 2.301 Collecting scikit-learn>=1.6.1 (from pingouin==0.7.0)
#7 2.307   Downloading scikit_learn-1.10.0-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl.metadata (9.3 kB)
#7 2.393 Collecting scipy>=1.15.0 (from pingouin==0.7.0)
#7 2.401   Downloading scipy-1.18.1-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl.metadata (62 kB)
#7 2.423 Collecting seaborn>=0.13.2 (from pingouin==0.7.0)
#7 2.428   Downloading seaborn-0.13.2-py3-none-any.whl.metadata (5.4 kB)
#7 2.460 Collecting statsmodels>=0.14.5 (from pingouin==0.7.0)
#7 2.466   Downloading statsmodels-0.15.0-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl.metadata (9.6 kB)
#7 2.480 Collecting tabulate (from pingouin==0.7.0)
#7 2.486   Downloading tabulate-0.10.0-py3-none-any.whl.metadata (40 kB)
#7 2.504 Collecting formulaic<1.3,>=1.2.2 (from pyfixest==0.70.1)
#7 2.511   Downloading formulaic-1.2.2-py3-none-any.whl.metadata (7.0 kB)
#7 2.530 Collecting joblib>=1.4.2 (from pyfixest==0.70.1)
#7 2.535   Downloading joblib-1.6.0-py3-none-any.whl.metadata (6.5 kB)
#7 2.676 Collecting maketables>=0.1.4 (from pyfixest==0.70.1)
#7 2.682   Downloading maketables-0.2.0-py3-none-any.whl.metadata (10 kB)
#7 2.718 Collecting narwhals>=1.17 (from pyfixest==0.70.1)
#7 2.724   Downloading narwhals-2.31.0-py3-none-any.whl.metadata (15 kB)
#7 2.776 Collecting tqdm>=4.0.0 (from pyfixest==0.70.1)
#7 2.783   Downloading tqdm-4.70.2-py3-none-any.whl.metadata (57 kB)
#7 2.936 Collecting within-py<0.5.0,>=0.4.0 (from pyfixest==0.70.1)
#7 2.942   Downloading within_py-0.4.0-cp39-abi3-manylinux_2_17_x86_64.manylinux2014_x86_64.whl.metadata (16 kB)
#7 2.953 Collecting interface-meta>=1.2.0 (from formulaic<1.3,>=1.2.2->pyfixest==0.70.1)
#7 2.958   Downloading interface_meta-2.0.1-py3-none-any.whl.metadata (6.4 kB)
#7 2.981 Collecting typing-extensions>=4.2.0 (from formulaic<1.3,>=1.2.2->pyfixest==0.70.1)
#7 2.987   Downloading typing_extensions-4.16.0-py3-none-any.whl.metadata (3.3 kB)
#7 3.173 Collecting wrapt>=1.0 (from formulaic<1.3,>=1.2.2->pyfixest==0.70.1)
#7 3.181   Downloading wrapt-2.5.2-cp312-cp312-manylinux1_x86_64.manylinux_2_28_x86_64.manylinux_2_5_x86_64.whl.metadata (7.6 kB)
#7 3.195 Collecting cloudpickle>=3.0 (from joblib>=1.4.2->pyfixest==0.70.1)
#7 3.200   Downloading cloudpickle-3.1.3-py3-none-any.whl.metadata (7.1 kB)
#7 3.345 Collecting great-tables>=0.2 (from maketables>=0.1.4->pyfixest==0.70.1)
#7 3.352   Downloading great_tables-1.3.0-py3-none-any.whl.metadata (23 kB)
#7 3.390 Collecting ipython>=7 (from maketables>=0.1.4->pyfixest==0.70.1)
#7 3.398   Downloading ipython-9.19.1-py3-none-any.whl.metadata (4.6 kB)
#7 3.412 Collecting python-docx>=0.8.11 (from maketables>=0.1.4->pyfixest==0.70.1)
#7 3.418   Downloading python_docx-1.2.0-py3-none-any.whl.metadata (2.0 kB)
#7 3.458 Collecting contourpy>=1.0.1 (from matplotlib>=3.10.1->pingouin==0.7.0)
#7 3.467   Downloading contourpy-1.4.0-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl.metadata (3.8 kB)
#7 3.477 Collecting cycler>=0.10 (from matplotlib>=3.10.1->pingouin==0.7.0)
#7 3.483   Downloading cycler-0.12.1-py3-none-any.whl.metadata (3.8 kB)
#7 3.596 Collecting fonttools>=4.28.2 (from matplotlib>=3.10.1->pingouin==0.7.0)
#7 3.603   Downloading fonttools-4.69.1-cp312-cp312-manylinux2014_x86_64.manylinux_2_17_x86_64.whl.metadata (147 kB)
#7 3.660 Collecting kiwisolver>=1.3.1 (from matplotlib>=3.10.1->pingouin==0.7.0)
#7 3.668   Downloading kiwisolver-1.5.1-cp312-cp312-manylinux2014_x86_64.manylinux_2_17_x86_64.whl.metadata (5.2 kB)
#7 3.687 Collecting packaging>=20.0 (from matplotlib>=3.10.1->pingouin==0.7.0)
#7 3.694   Downloading packaging-26.4-py3-none-any.whl.metadata (3.5 kB)
#7 3.822 Collecting pillow>=9 (from matplotlib>=3.10.1->pingouin==0.7.0)
#7 3.829   Downloading pillow-13.0.0-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl.metadata (9.1 kB)
#7 3.850 Collecting pyparsing>=3 (from matplotlib>=3.10.1->pingouin==0.7.0)
#7 3.858   Downloading pyparsing-3.3.4-py3-none-any.whl.metadata (5.8 kB)
#7 3.874 Collecting tzdata (from python-dateutil>=2.9.0->pandas==3.1.2)
#7 3.880   Downloading tzdata-2026.6-py2.py3-none-any.whl.metadata (1.4 kB)
#7 3.915 Collecting threadpoolctl>=3.5.0 (from scikit-learn>=1.6.1->pingouin==0.7.0)
#7 3.922   Downloading threadpoolctl-3.8.0-py3-none-any.whl.metadata (29 kB)
#7 3.967 Collecting patsy>=0.5.6 (from statsmodels>=0.14.5->pingouin==0.7.0)
#7 3.974   Downloading patsy-1.0.3-py2.py3-none-any.whl.metadata (3.7 kB)
#7 4.140 Collecting xarray (from pandas_flavor->pingouin==0.7.0)
#7 4.147   Downloading xarray-2026.12.0-py3-none-any.whl.metadata (12 kB)
#7 4.297 Collecting multimark>=0.1.3 (from great-tables>=0.2->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.304   Downloading multimark-0.8.0-cp39-abi3-manylinux_2_17_x86_64.manylinux2014_x86_64.whl.metadata (18 kB)
#7 4.445 Collecting nokap>=0.1.0 (from great-tables>=0.2->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.452   Downloading nokap-0.3.0-py3-none-any.whl.metadata (23 kB)
#7 4.467 Collecting Babel>=2.13.1 (from great-tables>=0.2->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.474   Downloading babel-2.19.0-py3-none-any.whl.metadata (2.6 kB)
#7 4.495 Collecting ipython-pygments-lexers>=1.0.0 (from ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.501   Downloading ipython_pygments_lexers-1.2.0-py3-none-any.whl.metadata (1.5 kB)
#7 4.511 Collecting jedi>=0.18.2 (from ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.518   Downloading jedi-0.20.2-py2.py3-none-any.whl.metadata (24 kB)
#7 4.532 Collecting matplotlib-inline>=0.1.6 (from ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.537   Downloading matplotlib_inline-0.2.2-py3-none-any.whl.metadata (2.4 kB)
#7 4.547 Collecting pexpect>4.6 (from ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.554   Downloading pexpect-4.9.0-py2.py3-none-any.whl.metadata (2.5 kB)
#7 4.575 Collecting prompt_toolkit<3.1.0,>=3.0.41 (from ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.580   Downloading prompt_toolkit-3.0.53-py3-none-any.whl.metadata (6.4 kB)
#7 4.623 Collecting psutil>=7 (from ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.629   Downloading psutil-7.2.2-cp36-abi3-manylinux2010_x86_64.manylinux_2_12_x86_64.manylinux_2_28_x86_64.whl.metadata (22 kB)
#7 4.645 Collecting pygments>=2.14.0 (from ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.651   Downloading pygments-2.21.1-py3-none-any.whl.metadata (2.5 kB)
#7 4.659 Collecting stack_data>=0.6.0 (from ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.665   Downloading stack_data-0.6.3-py3-none-any.whl.metadata (18 kB)
#7 4.680 Collecting traitlets>=5.13.0 (from ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.685   Downloading traitlets-5.16.1-py3-none-any.whl.metadata (10 kB)
#7 4.859 Collecting lxml>=3.1.0 (from python-docx>=0.8.11->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.866   Downloading lxml-6.2.1-cp312-cp312-manylinux_2_26_x86_64.manylinux_2_28_x86_64.whl.metadata (4.6 kB)
#7 4.894 Collecting parso<0.9.0,>=0.8.7 (from jedi>=0.18.2->ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.901   Downloading parso-0.8.8-py2.py3-none-any.whl.metadata (8.4 kB)
#7 4.971 Collecting cffi>=1.15 (from multimark>=0.1.3->great-tables>=0.2->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.978   Downloading cffi-2.1.1-cp312-cp312-manylinux2014_x86_64.manylinux_2_17_x86_64.whl.metadata (2.5 kB)
#7 4.992 Collecting click>=8.0 (from multimark>=0.1.3->great-tables>=0.2->maketables>=0.1.4->pyfixest==0.70.1)
#7 4.997   Downloading click-8.5.1-py3-none-any.whl.metadata (2.6 kB)
#7 5.073 Collecting websockets>=12.0 (from nokap>=0.1.0->great-tables>=0.2->maketables>=0.1.4->pyfixest==0.70.1)
#7 5.081   Downloading websockets-17.4-cp312-cp312-manylinux1_x86_64.manylinux_2_28_x86_64.manylinux_2_5_x86_64.whl.metadata (6.3 kB)
#7 5.093 Collecting ptyprocess>=0.5 (from pexpect>4.6->ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 5.100   Downloading ptyprocess-0.7.0-py2.py3-none-any.whl.metadata (1.3 kB)
#7 5.118 Collecting wcwidth>=0.1.4 (from prompt_toolkit<3.1.0,>=3.0.41->ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 5.125   Downloading wcwidth-0.9.6-cp310-abi3-manylinux2014_x86_64.manylinux_2_17_x86_64.whl.metadata (26 kB)
#7 5.142 Collecting executing>=1.2.0 (from stack_data>=0.6.0->ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 5.149   Downloading executing-2.3.0-py3-none-any.whl.metadata (9.1 kB)
#7 5.163 Collecting asttokens>=2.1.0 (from stack_data>=0.6.0->ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 5.169   Downloading asttokens-3.0.2-py3-none-any.whl.metadata (5.7 kB)
#7 5.178 Collecting pure-eval (from stack_data>=0.6.0->ipython>=7->maketables>=0.1.4->pyfixest==0.70.1)
#7 5.186   Downloading pure_eval-0.2.4-py3-none-any.whl.metadata (6.4 kB)
#7 5.200 Collecting pycparser (from cffi>=1.15->multimark>=0.1.3->great-tables>=0.2->maketables>=0.1.4->pyfixest==0.70.1)
#7 5.206   Downloading pycparser-3.12-py3-none-any.whl.metadata (9.7 kB)
#7 5.222 Downloading pandas-3.1.2-cp312-cp312-manylinux_2_24_x86_64.manylinux_2_28_x86_64.whl (12.0 MB)
#7 5.839    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 12.0/12.0 MB 19.5 MB/s eta 0:00:00
#7 5.846 Downloading numpy-2.5.5-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl (15.7 MB)
#7 6.661    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 15.7/15.7 MB 19.3 MB/s eta 0:00:00
#7 6.671 Downloading pingouin-0.7.0-py3-none-any.whl (206 kB)
#7 6.685 Downloading pyfixest-0.70.1-cp312-cp312-manylinux2014_x86_64.manylinux_2_17_x86_64.whl (2.7 MB)
#7 6.820    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 2.7/2.7 MB 20.4 MB/s eta 0:00:00
#7 6.826 Downloading formulaic-1.2.2-py3-none-any.whl (118 kB)
#7 6.837 Downloading joblib-1.6.0-py3-none-any.whl (306 kB)
#7 6.858 Downloading maketables-0.2.0-py3-none-any.whl (80 kB)
#7 6.869 Downloading matplotlib-3.11.2-cp312-cp312-manylinux2014_x86_64.manylinux_2_17_x86_64.whl (9.9 MB)
#7 7.350    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 9.9/9.9 MB 20.6 MB/s eta 0:00:00
#7 7.357 Downloading narwhals-2.31.0-py3-none-any.whl (510 kB)
#7 7.389 Downloading python_dateutil-4.0.0-py3-none-any.whl (92 kB)
#7 7.399 Downloading scikit_learn-1.10.0-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl (9.6 MB)
#7 7.821    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 9.6/9.6 MB 22.9 MB/s eta 0:00:00
#7 7.828 Downloading scipy-1.18.1-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl (35.3 MB)
#7 9.587    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 35.3/35.3 MB 20.1 MB/s eta 0:00:00
#7 9.595 Downloading seaborn-0.13.2-py3-none-any.whl (294 kB)
#7 9.614 Downloading statsmodels-0.15.0-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl (12.0 MB)
#7 10.17    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 12.0/12.0 MB 21.7 MB/s eta 0:00:00
#7 10.18 Downloading tabulate-0.10.0-py3-none-any.whl (39 kB)
#7 10.18 Downloading tqdm-4.70.2-py3-none-any.whl (80 kB)
#7 10.19 Downloading within_py-0.4.0-cp39-abi3-manylinux_2_17_x86_64.manylinux2014_x86_64.whl (866 kB)
#7 10.24    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 866.3/866.3 kB 19.4 MB/s eta 0:00:00
#7 10.25 Downloading pandas_flavor-0.8.1-py3-none-any.whl (8.5 kB)
#7 10.25 Downloading cloudpickle-3.1.3-py3-none-any.whl (22 kB)
#7 10.26 Downloading contourpy-1.4.0-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl (383 kB)
#7 10.28 Downloading cycler-0.12.1-py3-none-any.whl (8.3 kB)
#7 10.29 Downloading fonttools-4.69.1-cp312-cp312-manylinux2014_x86_64.manylinux_2_17_x86_64.whl (6.7 MB)
#7 10.63    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 6.7/6.7 MB 19.8 MB/s eta 0:00:00
#7 10.63 Downloading great_tables-1.3.0-py3-none-any.whl (2.5 MB)
#7 10.76    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 2.5/2.5 MB 20.1 MB/s eta 0:00:00
#7 10.76 Downloading interface_meta-2.0.1-py3-none-any.whl (15 kB)
#7 10.77 Downloading ipython-9.19.1-py3-none-any.whl (649 kB)
#7 10.80    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 649.9/649.9 kB 21.3 MB/s eta 0:00:00
#7 10.81 Downloading kiwisolver-1.5.1-cp312-cp312-manylinux2014_x86_64.manylinux_2_17_x86_64.whl (1.5 MB)
#7 10.88    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 1.5/1.5 MB 23.1 MB/s eta 0:00:00
#7 10.88 Downloading packaging-26.4-py3-none-any.whl (140 kB)
#7 10.89 Downloading patsy-1.0.3-py2.py3-none-any.whl (233 kB)
#7 10.92 Downloading pillow-13.0.0-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl (7.1 MB)
#7 11.41    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 7.1/7.1 MB 16.8 MB/s eta 0:00:00
#7 11.42 Downloading pyparsing-3.3.4-py3-none-any.whl (124 kB)
#7 11.43 Downloading python_docx-1.2.0-py3-none-any.whl (252 kB)
#7 11.45 Downloading threadpoolctl-3.8.0-py3-none-any.whl (32 kB)
#7 11.45 Downloading typing_extensions-4.16.0-py3-none-any.whl (45 kB)
#7 11.46 Downloading wrapt-2.5.2-cp312-cp312-manylinux1_x86_64.manylinux_2_28_x86_64.manylinux_2_5_x86_64.whl (250 kB)
#7 11.48 Downloading tzdata-2026.6-py2.py3-none-any.whl (348 kB)
#7 11.50 Downloading xarray-2026.12.0-py3-none-any.whl (1.5 MB)
#7 11.58    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 1.5/1.5 MB 18.7 MB/s eta 0:00:00
#7 11.59 Downloading babel-2.19.0-py3-none-any.whl (11.0 MB)
#7 12.13    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 11.0/11.0 MB 20.2 MB/s eta 0:00:00
#7 12.14 Downloading ipython_pygments_lexers-1.2.0-py3-none-any.whl (8.7 kB)
#7 12.15 Downloading jedi-0.20.2-py2.py3-none-any.whl (4.9 MB)
#7 12.35    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 4.9/4.9 MB 24.0 MB/s eta 0:00:00
#7 12.36 Downloading lxml-6.2.1-cp312-cp312-manylinux_2_26_x86_64.manylinux_2_28_x86_64.whl (5.3 MB)
#7 12.60    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 5.3/5.3 MB 21.9 MB/s eta 0:00:00
#7 12.60 Downloading matplotlib_inline-0.2.2-py3-none-any.whl (9.5 kB)
#7 12.61 Downloading multimark-0.8.0-cp39-abi3-manylinux_2_17_x86_64.manylinux2014_x86_64.whl (572 kB)
#7 12.65    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 573.0/573.0 kB 17.2 MB/s eta 0:00:00
#7 12.65 Downloading nokap-0.3.0-py3-none-any.whl (92 kB)
#7 12.66 Downloading pexpect-4.9.0-py2.py3-none-any.whl (63 kB)
#7 12.67 Downloading prompt_toolkit-3.0.53-py3-none-any.whl (392 kB)
#7 12.70 Downloading psutil-7.2.2-cp36-abi3-manylinux2010_x86_64.manylinux_2_12_x86_64.manylinux_2_28_x86_64.whl (155 kB)
#7 12.72 Downloading pygments-2.21.1-py3-none-any.whl (1.3 MB)
#7 12.78    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 1.3/1.3 MB 20.5 MB/s eta 0:00:00
#7 12.79 Downloading stack_data-0.6.3-py3-none-any.whl (24 kB)
#7 12.79 Downloading traitlets-5.16.1-py3-none-any.whl (86 kB)
#7 12.81 Downloading asttokens-3.0.2-py3-none-any.whl (28 kB)
#7 12.82 Downloading cffi-2.1.1-cp312-cp312-manylinux2014_x86_64.manylinux_2_17_x86_64.whl (221 kB)
#7 12.83 Downloading click-8.5.1-py3-none-any.whl (126 kB)
#7 12.85 Downloading executing-2.3.0-py3-none-any.whl (29 kB)
#7 12.86 Downloading parso-0.8.8-py2.py3-none-any.whl (107 kB)
#7 12.87 Downloading ptyprocess-0.7.0-py2.py3-none-any.whl (13 kB)
#7 12.88 Downloading wcwidth-0.9.6-cp310-abi3-manylinux2014_x86_64.manylinux_2_17_x86_64.whl (827 kB)
#7 12.92    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 827.3/827.3 kB 20.0 MB/s eta 0:00:00
#7 12.93 Downloading websockets-17.4-cp312-cp312-manylinux1_x86_64.manylinux_2_28_x86_64.manylinux_2_5_x86_64.whl (226 kB)
#7 12.95 Downloading pure_eval-0.2.4-py3-none-any.whl (11 kB)
#7 12.95 Downloading pycparser-3.12-py3-none-any.whl (62 kB)
#7 13.36 Installing collected packages: pure-eval, ptyprocess, wrapt, websockets, wcwidth, tzdata, typing-extensions, traitlets, tqdm, threadpoolctl, tabulate, pyparsing, pygments, pycparser, psutil, pillow, pexpect, parso, packaging, numpy, narwhals, lxml, kiwisolver, interface-meta, fonttools, executing, cycler, cloudpickle, click, Babel, asttokens, within-py, stack_data, scipy, python-docx, python-dateutil, prompt_toolkit, patsy, nokap, matplotlib-inline, joblib, jedi, ipython-pygments-lexers, contourpy, cffi, scikit-learn, pandas, multimark, matplotlib, ipython, xarray, seaborn, great-tables, formulaic, statsmodels, pandas_flavor, maketables, pyfixest, pingouin
#7 32.53 Successfully installed Babel-2.19.0 asttokens-3.0.2 cffi-2.1.1 click-8.5.1 cloudpickle-3.1.3 contourpy-1.4.0 cycler-0.12.1 executing-2.3.0 fonttools-4.69.1 formulaic-1.2.2 great-tables-1.3.0 interface-meta-2.0.1 ipython-9.19.1 ipython-pygments-lexers-1.2.0 jedi-0.20.2 joblib-1.6.0 kiwisolver-1.5.1 lxml-6.2.1 maketables-0.2.0 matplotlib-3.11.2 matplotlib-inline-0.2.2 multimark-0.8.0 narwhals-2.31.0 nokap-0.3.0 numpy-2.5.5 packaging-26.4 pandas-3.1.2 pandas_flavor-0.8.1 parso-0.8.8 patsy-1.0.3 pexpect-4.9.0 pillow-13.0.0 pingouin-0.7.0 prompt_toolkit-3.0.53 psutil-7.2.2 ptyprocess-0.7.0 pure-eval-0.2.4 pycparser-3.12 pyfixest-0.70.1 pygments-2.21.1 pyparsing-3.3.4 python-dateutil-4.0.0 python-docx-1.2.0 scikit-learn-1.10.0 scipy-1.18.1 seaborn-0.13.2 stack_data-0.6.3 statsmodels-0.15.0 tabulate-0.10.0 threadpoolctl-3.8.0 tqdm-4.70.2 traitlets-5.16.1 typing-extensions-4.16.0 tzdata-2026.6 wcwidth-0.9.6 websockets-17.4 within-py-0.4.0 wrapt-2.5.2 xarray-2026.12.0
#7 32.53 WARNING: Running pip as the 'root' user can result in broken permissions and conflicting behaviour with the system package manager, possibly rendering your system unusable. It is recommended to use a virtual environment instead: https://pip.pypa.io/warnings/venv. Use the --root-user-action option if you know what you are doing and want to suppress this warning.
#7 32.68 
#7 32.68 [notice] A new release of pip is available: 25.0.1 -> 26.3.1
#7 32.68 [notice] To update, run: pip install --upgrade pip
#7 DONE 33.0s

#8 exporting to image
#8 exporting layers
#8 exporting layers 16.8s done
#8 exporting manifest sha256:2a7db6c58431b435d5764d3e2916c51fac338b42484341a62d1f7ce9a4767bee done
#8 exporting config sha256:9a3b9da5e6fa4db1f1428a63e934507b34d94e0f0265d1683410bbe77b1e159d done
#8 exporting attestation manifest sha256:b08c771af770356c0906e59c02f9622500971fbf5187f593695af531495501aa 0.0s done
#8 exporting manifest list sha256:b8b26420274a906c6688357ee08b0e2a1234cf5fa853e0d099bd9705af16328f done
#8 naming to docker.io/library/datastat:python-bench done
#8 unpacking to docker.io/library/datastat:python-bench
#8 unpacking to docker.io/library/datastat:python-bench 4.3s done
#8 DONE 21.2s

#9 resolving provenance for metadata file
#9 DONE 0.0s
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

Mesma máquina, mesmo arquivo, versões alternadas, mediana de 5 execuções de `bench/ext.php` (estatísticas de uma coluna e agrupamento). Saídas idênticas e mesmo pico de memória (30, 78 e 558 MB).

| Linhas | v0.1 | v0.2 | v0.4 (antes das correções da revisão) |
|---|---|---|---|
| 100 mil | 0,07 s | 0,07 s | 0,08 s |
| 1 milhão | 0,56 s | 0,62 s | 0,64 s |
| 10 milhões | 5,55 s | 5,95 s | 6,25 s |

A leitura ficou cerca de 7% mais lenta na v0.2 e 13% na v0.4, em relação à v0.1. A causa ainda não foi investigada.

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
