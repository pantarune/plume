# Builds the Plume backend image for Fly.io (or any Docker host).
#   1. Trunk builds the WebAssembly client in backend mode (PLUME_BACKEND=1).
#   2. Cargo builds the Axum server.
#   3. A slim Debian image runs the server, which also serves the client.

FROM rust:1-bookworm AS build
WORKDIR /app

# Trunk (prebuilt binary via cargo-binstall; falls back to compiling it).
RUN curl -L --proto '=https' --tlsv1.2 -sSf \
      https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash \
 && cargo binstall -y --locked trunk

COPY . .
# rust-toolchain.toml adds the wasm32 target on first use.
RUN PLUME_BACKEND=1 trunk build --release
RUN cargo build --profile server --bin plume-server --no-default-features --features ssr

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/server/plume-server /usr/local/bin/plume-server
COPY --from=build /app/dist /app/dist
ENV SITE_ROOT=/app/dist \
    DATABASE_URL=sqlite:///data/plume.db \
    PORT=8080
EXPOSE 8080
CMD ["plume-server"]
