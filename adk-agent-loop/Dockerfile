FROM rust:1.85-slim-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked || cargo build --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -r -u 10001 aristotele

COPY --from=builder /app/target/release/aristotele-adk-loop /usr/local/bin/aristotele-adk-loop

USER aristotele
ENV PORT=8080 \
    ARISTOTELE_ENV=production \
    FIREBASE_PROJECT_ID=ailogic-74fae

EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/aristotele-adk-loop", "--serve"]
