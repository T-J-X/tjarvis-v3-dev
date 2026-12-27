FROM rust:1.96-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY migrations/ migrations/
RUN cargo build --locked --release --bin tjarvisd

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends postgresql-client ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home /app --shell /usr/sbin/nologin tjarvis
WORKDIR /app
COPY --from=builder /app/target/release/tjarvisd /usr/local/bin/tjarvisd
USER tjarvis
EXPOSE 8787
CMD ["tjarvisd"]
