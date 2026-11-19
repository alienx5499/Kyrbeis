FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY skeleton/crates skeleton/crates
# Every workspace member must be present for cargo to load the workspace.
COPY skeleton/test-support skeleton/test-support
COPY apps/agent-witness/crates apps/agent-witness/crates
COPY apps/invoice-trail/crates apps/invoice-trail/crates
COPY e2e e2e
RUN cargo build --release --locked -p kyrbeis-api

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home --shell /usr/sbin/nologin kyrbeis
COPY --from=build /src/target/release/kyrbeis-api /usr/local/bin/kyrbeis-api
ENV KYRBEIS_API_ADDR=0.0.0.0:8080
EXPOSE 8080
USER kyrbeis
CMD ["kyrbeis-api"]
