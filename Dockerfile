# QuMail backend — SQLite + Rust.
#
#   docker compose up            -> api (runtime stage)
#   docker compose run --rm test -> unit, HTTP and live tests (test stage)

FROM rust:1.90-bookworm AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs openapi.json ./
COPY src ./src
RUN cargo build --release --locked --bins

# Test stage: the full source tree, run by the compose `test` service.
FROM builder AS test
COPY tests ./tests
COPY scenarios ./scenarios
RUN cargo test --locked --no-run
CMD ["sh", "-c", "cargo test --locked && cargo test --locked --test live -- --ignored --nocapture"]

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y ca-certificates libssl3 curl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/qumail /usr/local/bin/qumail
COPY --from=builder /app/target/release/qumail-cli /usr/local/bin/qumail-cli
COPY scenarios /usr/share/qumail/scenarios

WORKDIR /data
VOLUME ["/data"]

ENV HOST=0.0.0.0
ENV PORT=8080
ENV DATABASE_URL=sqlite:/data/qumail.db
ENV STORAGE_DIR=/data/storage

EXPOSE 8080
HEALTHCHECK --interval=5s --timeout=3s --retries=20 CMD curl -fsS http://localhost:8080/ready || exit 1
CMD ["qumail"]
