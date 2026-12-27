# Extensão PHP de análise de dados em Rust: design v0.1

Data: 2026-12-27. Estado: **aprovado em 2026-12-27**.
Nome: `datastat` (disponibilidade no GitHub/Packagist não verificada). Licença: MIT.

## Intenção

Permitir que aplicações PHP façam análise de dados dentro do próprio PHP, reduzindo a dependência de microsserviços (por exemplo, um serviço Python só para estatísticas). Projeto open source no GitHub, começando pequeno.

## Objetivos

- Ler um CSV grande e calcular estatísticas sem montar arrays PHP com todas as linhas.
- API simples, usável por quem não conhece Rust.
- Funcionar em PHP 8.4 e 8.5, em Docker.
- Resultados numéricos conferidos contra NumPy/pandas.

## Fora do escopo

- Reimplementar o pandas ou expor um DataFrame completo (já existe [polars-php](https://packagist.org/packages/pjpawel/polars-php)).
- Machine learning, gráficos, séries temporais.
- Windows nativo, PHP 8.1 a 8.3, PHP ZTS.

## Anti-objetivo

Ser apenas uma versão mais difícil de instalar do [MathPHP](https://github.com/markrogoyski/math-php). Se não houver ganho medido de memória ou tempo em arquivos grandes, a extensão não se justifica.

## Abordagens consideradas

| | Abordagem | A favor | Contra |
|---|---|---|---|
| A | Funções sobre `statrs` recebendo arrays PHP | Muito simples | Duplica o MathPHP; os dados continuam na memória do PHP |
| **B** | Objeto `Dataset`: o Rust lê o CSV, guarda as colunas e calcula | Resolve o caso de arquivo grande; escopo pequeno | Precisa de leitura de CSV, tipos e limites |
| C | Binding do Polars | Muito recurso de imediato | API enorme; já há quem faça |

**Escolhida: B**, aprovada pelo autor.

## API proposta

```php
$ds = DataStat\Dataset::fromCsv('/data/vendas.csv', [
    'delimiter' => ';',
    'decimal'   => ',',      // padrão: '.'
    'header'    => true,
    'maxRows'   => 5_000_000,
]);

$ds->rowCount();
$ds->columns();                       // ['data', 'loja', 'valor', ...]
$ds->describe('valor');               // count, missing, mean, std, min, q1, median, q3, max
$ds->groupBy('loja', 'valor');        // por loja: count, sum, mean, min, max
$ds->correlation('preco', 'qtd');     // Pearson
$ds->linearRegression('preco', 'qtd');// slope, intercept, r2
```

Regras (decisões propostas):

- `std` é amostral (n-1) e os quartis usam interpolação linear, como o padrão do pandas.
- Célula vazia conta como ausente. Texto em coluna usada como número gera exceção com linha e coluna.
- `correlation` e `linearRegression` descartam a linha se um dos dois valores faltar.
- Passar de `maxRows` gera exceção; o arquivo nunca é truncado em silêncio.
- BOM UTF-8 é ignorado.
- Acrescentado após a revisão: inteiros com mais de 15 dígitos são texto; `maxGroups` (padrão 100 000) limita `groupBy`; registro limitado a 16 MiB; opção `quoting`.
- Casos de borda (chave de grupo ausente, `std` com menos de 2 valores) seguem o pandas.
- Erros viram `DataStat\Exception`. Um panic do Rust não pode derrubar o processo PHP.

## Arquitetura

```
crates/core   Rust puro: CSV, colunas, estatísticas. Testado com `cargo test`, sem PHP.
crates/php    Camada fina com ext-php-rs: converte tipos e exceções.
docker/       Build em múltiplos estágios, versão do PHP por argumento.
tests/        Testes PHPT ou PHPUnit contra a extensão carregada.
bench/        Comparação com PHP puro / MathPHP.
```

Dependências previstas (índice do crates.io em 2026-12-27): `ext-php-rs` 0.17.4, `csv` 1.4.0, `statrs` 0.19.1 (exige Rust 1.89 ou mais novo). Na v0.1 o `statrs` só entra se for necessário.

## Ambiente

- Imagens: PHP 8.4 e 8.5, Alpine 3.24, NTS, Linux amd64. O Dockerfile recebe a imagem base por argumento, com as imagens oficiais `php:*-cli-alpine` como padrão no repositório público.
- A compilação acontece dentro do Docker, com Rust e libclang no estágio de build. A imagem final leva só o `.so`.
- Como o alvo é Linux, não é preciso o Rust nightly exigido no Windows. Rust no host é opcional (editor e `cargo test` do core).

## Dados para benchmark e validação

Nenhum dado de trabalho entra no projeto (há nomes e localização de pessoas). São usadas duas fontes:

1. **Sintética:** gerador com semente fixa (nome, idade, latitude, longitude, quantidade, cidade), em 100 mil, 1 milhão e 10 milhões de linhas. Máquina de referência com 32 GB de RAM.
2. **Pública:** [GeoNames](https://geonames.org/export/) `allCountries` (CC BY 4.0, exige crédito; UTF-8 separado por tabulação, sem cabeçalho). Número de linhas e tamanho atuais a conferir no download.

Os dados são baixados ou gerados por script em `bench/data/`, fora do git.

Comparação contra duas versões em PHP puro: carregando em arrays e lendo em streaming com `fgetcsv`. A segunda usa pouca memória, então o ganho contra ela tende a ser de tempo. Todos os números são publicados, inclusive os desfavoráveis.

Meta proposta, contra a versão com arrays e 1 milhão de linhas: 5x menos memória ou 3x mais rápido.

## Segurança e limites

- A memória do Rust não é contada no `memory_limit` do PHP. Por isso `maxRows` tem um valor padrão, e o limite do contêiner continua sendo necessário.
- A leitura de arquivo feita em Rust não passa pelo `open_basedir`. A extensão precisa verificar essa configuração ou recusar a leitura quando ela estiver ativa.
- O caminho do arquivo nunca deve vir direto de entrada do usuário; o README deve avisar.

## Riscos a verificar primeiro

1. `ext-php-rs` compila e carrega em PHP 8.5 (o README diz "8.1 ou mais novo"; não foi testado aqui).
2. Build em Alpine (musl) com libclang.
3. Ganho real sobre PHP puro.

O primeiro passo da implementação é uma função mínima carregando em 8.4 e 8.5.

## Critérios de sucesso da v0.1

- `docker build` gera a extensão para 8.4 e 8.5.
- Resultados iguais aos do pandas, com tolerância relativa de 1e-9.
- Benchmark publicado com 1 milhão de linhas (tempo e pico de memória do processo), comparado a PHP puro.
- README com instalação e exemplo.

## A critério de quem implementar

Estrutura interna das colunas, organização dos testes, CI (sugestão: GitHub Actions com matriz 8.4/8.5). Licença proposta: MIT. Documentação em português, README também em inglês.
