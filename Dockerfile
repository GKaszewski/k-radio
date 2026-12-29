FROM oven/bun:1 AS frontend
WORKDIR /app/spa
COPY spa/package.json spa/bun.lock ./
RUN bun install --frozen-lockfile
COPY spa/ .
RUN bun run build

FROM rust:1-slim-bookworm AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y build-essential cmake pkg-config && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
RUN cargo build --release --locked --bin k-radio

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates ffmpeg wget && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/k-radio /usr/local/bin/k-radio
COPY --from=frontend /app/spa/dist /spa/dist

RUN mkdir -p /data
VOLUME /data
WORKDIR /data

ENV KRADIO_STORAGE__DATA_DIR=/data
ENV KRADIO_SERVER__SPA_DIR=/spa/dist

EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s CMD wget -qO- http://127.0.0.1:3000/health || exit 1
ENTRYPOINT ["k-radio"]
