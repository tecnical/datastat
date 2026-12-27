# Instalação

Suportados: PHP 8.4 e 8.5.

## Binários do release

Disponíveis a partir da versão 0.2.0 na [página de releases](https://github.com/tecnical/datastat/releases).

| Sistema | Arquiteturas | Thread safety | Nome do arquivo termina em |
|---|---|---|---|
| Linux, Debian/Ubuntu (glibc 2.36+) | x86_64, arm64 | NTS | `-linux-glibc-nts.zip` |
| Linux, Alpine (musl) | x86_64, arm64 | NTS | `-linux-musl-nts.zip` |
| macOS | arm64, x86_64 | NTS | `-darwin-bsdlibc-nts.zip` |
| Windows | x86_64 | NTS e TS | `php_datastat-...-nts-...zip` / `-ts-...zip` |

O arquivo precisa combinar com a versão do PHP, a arquitetura e o thread safety. Confira com `php -v` e `php -i | grep -E "Thread Safety|extension_dir"`. O XAMPP no Windows usa TS.

**Alpine:** rode `apk add libgcc` antes.

**Linux e macOS:** descompacte, copie `datastat.so` para o `extension_dir` e acrescente `extension=datastat` ao `php.ini`.

**Windows:** descompacte, copie o `.dll` para a pasta `ext`, renomeie para `php_datastat.dll` e acrescente `extension=datastat` ao `php.ini`.

Verifique: `php -r "echo phpversion('datastat');"`

Os metadados do pacote para o [PIE](https://github.com/php/pie) estão incluídos, mas a instalação pelo PIE ainda não foi testada.

## Docker (Alpine)

```bash
git clone https://github.com/tecnical/datastat.git
cd datastat
docker build --build-arg PHP_IMAGE=php:8.5-cli-alpine -t meu-php-datastat .
```

`PHP_IMAGE` aceita qualquer imagem PHP baseada em Alpine.

## Do código-fonte (Linux, macOS)

Requer Rust (stable), headers de desenvolvimento do PHP e libclang.

```bash
cargo build --release -p datastat
php -d extension=$PWD/target/release/libdatastat.so tests/extension.php   # .dylib no macOS
```

No Windows é preciso Rust nightly e o PHP oficial de windows.php.net: `cargo +nightly build --release -p datastat`.
