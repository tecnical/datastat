ARG PHP_IMAGE=php:8.5-cli-alpine

FROM ${PHP_IMAGE} AS base
USER root
RUN apk add --no-cache cargo rust clang-dev $PHPIZE_DEPS
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY .cargo .cargo
COPY crates crates

FROM base AS test
RUN cargo test --locked -p datastat-core

FROM base AS build
RUN cargo build --locked --release -p datastat

FROM ${PHP_IMAGE}
USER root
# A extensão precisa da libgcc, que nem toda imagem Alpine traz (arm64, por exemplo).
RUN apk add --no-cache libgcc
COPY --from=build /src/target/release/libdatastat.so /tmp/datastat.so
RUN mv /tmp/datastat.so "$(php-config --extension-dir)/datastat.so" \
    && echo "extension=datastat" > "$(php -r 'echo PHP_CONFIG_FILE_SCAN_DIR;')/datastat.ini"
WORKDIR /app
