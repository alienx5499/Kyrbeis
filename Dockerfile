# syntax=docker/dockerfile:1

# The same Rust as rust-toolchain.toml. A floating `rust:1` tag moves with each
# Rust release, and every move throws away the whole build cache.
ARG RUST_VERSION=1.100.0

# cargo-chef builds the third-party crates first, from the manifests alone, so
# that layer stays cached until Cargo.toml or Cargo.lock changes. My own
# crates build after it.
FROM rust:${RUST_VERSION}-bookworm AS chef
RUN cargo install cargo-chef --locked --version 0.1.78
WORKDIR /src

# Every workspace member must be present for cargo to load the workspace.
FROM chef AS planner
COPY Cargo.toml Cargo.lock ./
COPY skeleton/crates skeleton/crates
COPY skeleton/test-support skeleton/test-support
COPY apps/agent-witness/crates apps/agent-witness/crates
COPY apps/invoice-trail/crates apps/invoice-trail/crates
COPY e2e e2e
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS build
# recipe.json changes only with a manifest or the lockfile, so a source edit
# reuses this layer.
COPY --from=planner /src/recipe.json recipe.json
RUN cargo chef cook --release --locked -p kyrbeis-api --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY skeleton/crates skeleton/crates
COPY skeleton/test-support skeleton/test-support
COPY apps/agent-witness/crates apps/agent-witness/crates
COPY apps/invoice-trail/crates apps/invoice-trail/crates
COPY e2e e2e
RUN cargo build --release --locked -p kyrbeis-api

FROM debian:bookworm-slim
# Packages and the user come before the binary, so a code change replaces
# only the last layer.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home --shell /usr/sbin/nologin kyrbeis
ENV KYRBEIS_API_ADDR=0.0.0.0:8080
EXPOSE 8080
USER kyrbeis
COPY --from=build /src/target/release/kyrbeis-api /usr/local/bin/kyrbeis-api
CMD ["kyrbeis-api"]
