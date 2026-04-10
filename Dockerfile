FROM rust:1.86-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY frontend ./frontend
COPY resources.db ./resources.db

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/openlearn-hub /usr/local/bin/openlearn-hub
COPY --from=builder /app/frontend ./frontend
COPY --from=builder /app/resources.db ./resources.db

ENV DATABASE_URL=sqlite:resources.db
ENV BIND_ADDR=0.0.0.0:3000

EXPOSE 3000

CMD ["openlearn-hub"]
