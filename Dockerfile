FROM rust:1.87.0-slim-bookworm AS builder

WORKDIR /app

RUN cargo init --vcs none . 

COPY Cargo.toml ./

RUN cargo build --release

COPY . .

RUN find -type f -name "*.rs" -exec touch {} \; \
 && cargo build --release

FROM debian:12.12-slim AS runner

COPY --from=builder /app/target/release/tiermaster-api /usr/local/bin/tiermaster-api

ENTRYPOINT ["/usr/local/bin/tiermaster-api"]