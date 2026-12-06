# syntax=docker/dockerfile:1
# One image for all three servers; docker-compose.yml picks the binary per service.

FROM rust:1.95.0-slim-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
# target/ lives in a cache mount, so the binaries are copied out in the same step
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p lumeris-login -p lumeris-map -p lumeris-validation \
 && install -m 0755 target/release/lumeris-login target/release/lumeris-map target/release/lumeris-validation /usr/local/bin/

FROM debian:trixie-slim
# tzdata: the servers use local time (TZ from .env)
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates tzdata \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --no-create-home lumeris
COPY --from=build /usr/local/bin/lumeris-login /usr/local/bin/lumeris-map /usr/local/bin/lumeris-validation /usr/local/bin/
USER lumeris
WORKDIR /srv/lumeris
