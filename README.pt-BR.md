# datastat

Extensão PHP escrita em Rust para analisar arquivos CSV direto no PHP, sem microsserviço auxiliar.

[English](README.md)

> **Estado: experimental (0.x).** A API pode mudar.

```php
$vendas = DataStat\Dataset::fromCsv('vendas.csv', ['columns' => ['loja', 'valor']]);

$vendas->describe('valor');         // contagem, ausentes, média, desvio, quartis, mínimo, máximo
$vendas->groupBy('loja', 'valor');  // contagem, soma, média, mínimo e máximo por loja
```

## Como funciona

datastat é uma extensão nativa do PHP (`.so` no Linux e macOS, `.dll` no Windows). O PHP a carrega ao iniciar, como `mbstring` ou `gd`. O Rust lê o CSV, guarda as colunas na própria memória e faz as contas; só os resultados viram valores PHP. Não há servidor, Python nem autoload do Composer.

## Documentação

| | |
|---|---|
| [Instalação](docs/pt-BR/instalacao.md) | Binários do release, Docker, compilação |
| [API e equivalentes em Python](docs/pt-BR/api.md) | Todos os métodos e opções, lado a lado com o pandas |
| [Testes e origem dos dados](docs/pt-BR/testes.md) | Como reproduzir testes e benchmarks |
| [Benchmark](bench/RESULTS.md) | Números e método |
| [Stubs para IDE](stubs/datastat.stub.php) | Autocompletar no PhpStorm, VS Code e outros |
| [Histórico de versões](CHANGELOG.md) | Em inglês |

## Desempenho

Com 1 milhão de linhas, o datastat usou cerca de 9x menos memória que PHP puro carregando arrays e foi cerca de 3x mais rápido. PHP puro lendo linha a linha gasta menos memória que o datastat (mas não calcula quartis). Todas as colunas são carregadas, a menos que você informe `columns`. Veja o [benchmark](bench/RESULTS.md).

## Contribuições

Issues e pull requests são bem-vindos. Rode as verificações de [testes](docs/pt-BR/testes.md) antes de abrir.

## Licença

MIT.
