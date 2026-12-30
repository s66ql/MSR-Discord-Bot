FROM rust:1.101.0-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --locked --release -j 2
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* && useradd --create-home --uid 10001 bot
COPY --from=build /app/target/release/msr-discord-prototype /usr/local/bin/msr-discord-prototype
USER 10001
ENTRYPOINT ["/usr/local/bin/msr-discord-prototype"]
