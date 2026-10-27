FROM rust:1.98.1-trixie AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/release/ferreteria-api /usr/local/bin/ferreteria-api
RUN mkdir -p /var/lib/ferreteria-api && chown 10001:10001 /var/lib/ferreteria-api \
    && chmod 700 /var/lib/ferreteria-api
USER 10001:10001
EXPOSE 3000
ENTRYPOINT ["/usr/local/bin/ferreteria-api"]
