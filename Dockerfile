# syntax=docker/dockerfile:1

FROM rust:1-bookworm AS builder
WORKDIR /app

# Cache dependencies first
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src web \
    && echo "fn main() {}" > src/main.rs \
    && touch web/index.html web/styles.css web/app.js \
    && cargo build --release \
    && rm -rf src web

# Copy full source and build final binary
COPY src ./src
COPY web ./web
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl pciutils \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home bioscope

WORKDIR /home/bioscope
COPY --from=builder /app/target/release/bioscope /usr/local/bin/bioscope

USER bioscope
EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8080/api/health || exit 1

ENTRYPOINT ["bioscope"]
CMD ["--host", "0.0.0.0", "--port", "8080", "--no-open"]
