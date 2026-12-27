# Installation

Supported: PHP 8.4 and 8.5.

## Release binaries

Available from version 0.2.0 on the [releases page](https://github.com/tecnical/datastat/releases).

| System | Architectures | Thread safety | File name ends with |
|---|---|---|---|
| Linux, Debian/Ubuntu (glibc 2.36+) | x86_64, arm64 | NTS | `-linux-glibc-nts.zip` |
| Linux, Alpine (musl) | x86_64, arm64 | NTS | `-linux-musl-nts.zip` |
| macOS | arm64, x86_64 | NTS | `-darwin-bsdlibc-nts.zip` |
| Windows | x86_64 | NTS and TS | `php_datastat-...-nts-...zip` / `-ts-...zip` |

The file must match your PHP version, architecture and thread safety. Check with `php -v` and `php -i | grep -E "Thread Safety|extension_dir"`. XAMPP on Windows uses TS.

**Alpine:** run `apk add libgcc` first.

**Linux and macOS:** unzip, copy `datastat.so` to the `extension_dir` and add `extension=datastat` to `php.ini`.

**Windows:** unzip, copy the `.dll` to the `ext` folder, rename it to `php_datastat.dll` and add `extension=datastat` to `php.ini`.

Verify: `php -r "echo phpversion('datastat');"`

The package metadata for [PIE](https://github.com/php/pie) is included, but installation through PIE has not been tested yet.

## Docker (Alpine)

```bash
git clone https://github.com/tecnical/datastat.git
cd datastat
docker build --build-arg PHP_IMAGE=php:8.5-cli-alpine -t my-php-datastat .
```

`PHP_IMAGE` accepts any Alpine-based PHP image.

## From source (Linux, macOS)

Requires Rust (stable), PHP development headers and libclang.

```bash
cargo build --release -p datastat
php -d extension=$PWD/target/release/libdatastat.so tests/extension.php   # .dylib on macOS
```

Windows needs Rust nightly and the official PHP from windows.php.net: `cargo +nightly build --release -p datastat`.
