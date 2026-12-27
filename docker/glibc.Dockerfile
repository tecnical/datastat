# Build para Debian/Ubuntu (glibc). Bookworm, para exigir uma glibc mais antiga.
ARG PHP_VERSION=8.4

FROM php:${PHP_VERSION}-cli-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends clang libclang-dev curl ca-certificates
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
ENV PATH="/root/.cargo/bin:${PATH}"
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY .cargo .cargo
COPY crates crates
RUN cargo build --locked --release -p datastat
