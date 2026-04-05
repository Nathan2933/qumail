# QuMail backend — SQLite + Rust (matches current codebase; no Postgres/Redis required)
FROM rust:1.83-bookworm AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock* ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/qumail /usr/local/bin/qumail

WORKDIR /data
VOLUME ["/data"]

ENV HOST=0.0.0.0
ENV PORT=8080
ENV DATABASE_URL=sqlite:/data/qumail.db

EXPOSE 8080
CMD ["qumail"]
