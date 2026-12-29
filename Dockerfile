FROM --platform=$BUILDPLATFORM oven/bun:1 AS frontend
WORKDIR /app/spa
COPY spa/package.json spa/bun.lock ./
RUN bun install --frozen-lockfile
COPY spa/ .
RUN bun run build

FROM rust:1-alpine3.23 AS builder
ARG TARGETARCH
WORKDIR /app
RUN apk add --no-cache build-base cmake
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,id=k-radio-target-$TARGETARCH,target=/app/target \
    cargo build --release --locked --bin k-radio && cp target/release/k-radio /k-radio

FROM alpine:3.23
RUN apk add --no-cache ca-certificates ffmpeg
COPY --from=builder /k-radio /usr/local/bin/k-radio
COPY --from=frontend /app/spa/dist /spa/dist

RUN mkdir -p /data
VOLUME /data
WORKDIR /data

ENV KRADIO_STORAGE__DATA_DIR=/data
ENV KRADIO_SERVER__SPA_DIR=/spa/dist

EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s CMD wget -qO- http://127.0.0.1:3000/health || exit 1
ENTRYPOINT ["k-radio"]
