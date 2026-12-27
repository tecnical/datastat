# datastat

Extensão PHP escrita em Rust para analisar arquivos CSV direto no PHP, sem microsserviço auxiliar.

[English](README.en.md)

> **Estado: versão 0.1, experimental.** A API pode mudar.

## Instalação

Requer Docker. Alvo: PHP 8.4 e 8.5 (NTS), Alpine, Linux amd64.

```bash
git clone https://github.com/tecnical/datastat.git
cd datastat
docker build --build-arg PHP_IMAGE=php:8.5-cli-alpine -t meu-php-datastat .
```

`PHP_IMAGE` aceita outra imagem PHP baseada em Alpine.

## Exemplo

```bash
docker run --rm -v "$PWD:/app" meu-php-datastat sh -c '
  php bench/generate.php 100000 /tmp/dados.csv &&
  php -r '\''
    $ds = DataStat\Dataset::fromCsv("/tmp/dados.csv");
    echo $ds->rowCount(), PHP_EOL;
    print_r($ds->describe("quantidade"));
    print_r($ds->groupBy("cidade", "quantidade"));
  '\''
'
```

## API

```php
$ds = DataStat\Dataset::fromCsv('/data/vendas.csv', [
    'delimiter' => ';',   // padrão ','
    'decimal'   => ',',   // padrão '.'
    'header'    => true,  // sem cabeçalho, as colunas são "0", "1", ...
    'quoting'   => true,  // false para arquivos sem aspas, como o GeoNames
    'maxRows'   => 5_000_000,
    'maxGroups' => 100_000, // limite de grupos em groupBy
]);

$ds->rowCount();
$ds->columns();
$ds->describe('valor');                // count, missing, mean, std, min, q1, median, q3, max
$ds->groupBy('loja', 'valor');         // por loja: count, sum, mean, min, max
$ds->correlation('preco', 'qtd');      // float ou null
$ds->linearRegression('preco', 'qtd'); // slope, intercept, r2
```

Erros lançam `DataStat\Exception`.

## Comportamento

- Somente UTF-8. CSV em Windows-1252 (comum no Excel) gera erro com o número da linha.
- Uma coluna é numérica quando todos os valores preenchidos são números. Valores com zero à esquerda (`007`) e inteiros com mais de 15 dígitos (chaves de NF-e, IDs longos) são texto. Separador de milhar não é aceito.
- Célula vazia é valor ausente.
- Aspas não fechadas e registros maiores que 16 MiB geram erro.
- `std` é amostral e os quartis usam interpolação linear, como no pandas.

## Limites e segurança

- A memória usada pelo Rust **não conta no `memory_limit`** do PHP. Use `maxRows` e o limite do contêiner.
- Todas as colunas são carregadas; arquivos largos consomem muita memória.
- `maxRows` limita linhas, não bytes.
- `groupBy` recusa mais grupos que `maxGroups`. Aumentar muito esse valor pode derrubar o processo PHP por falta de memória.
- Com `open_basedir` ativo, a leitura é recusada.
- Nunca passe para `fromCsv` um caminho vindo diretamente do usuário.

## Desempenho

Em 1 milhão de linhas: 9x menos memória e 3,3x mais rápido que PHP carregando arrays. PHP em streaming gasta menos memória que o datastat. Números e método em [bench/RESULTS.md](bench/RESULTS.md).

## Desenvolvimento

```bash
docker build --target test .                             # testes em Rust
docker compose build
docker compose run --rm php85 php tests/extension.php    # testes em PHP
```

[Design](docs/superpowers/specs/2026-12-27-extensao-analise-dados-design.md)

## Licença

MIT.
