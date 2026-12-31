FROM rust:1.99-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --home-dir /app snackrack
WORKDIR /app
COPY --from=build /src/target/release/snack-rack ./
COPY public ./public
COPY resources ./resources
RUN mkdir -p storage/logs && chown -R snackrack storage
USER snackrack
ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8000 SESSION_DRIVER=database CACHE_STORE=memory \
    QUEUE_CONNECTION=sync AI_EMBEDDINGS_PROVIDER=ollama OLLAMA_EMBEDDING_MODEL=nomic-embed-text
EXPOSE 8000
CMD ["sh", "-c", "./snack-rack migrate --seed --force && exec ./snack-rack"]
