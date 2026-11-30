# ---- Build ----
FROM rust:1-bookworm AS build
WORKDIR /app

# 1) Cache des dépendances : on compile un main vide avec le Cargo.toml
COPY Cargo.toml Cargo.lock* ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src

# 2) Compilation du vrai code (migrations SQL embarquées dans le binaire)
COPY . .
RUN touch src/main.rs && cargo build --release

# ---- Runtime ----
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/release/kineline-api /usr/local/bin/kineline-api
EXPOSE 8080
CMD ["kineline-api"]
