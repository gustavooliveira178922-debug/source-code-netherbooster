FROM rust:1.85-bookworm AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
COPY static ./static
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/netherboost-site /usr/local/bin/netherboost-site
COPY --from=builder /app/static ./static
ENV BIND_ADDR=0.0.0.0:3000
EXPOSE 3000
CMD ["netherboost-site"]
