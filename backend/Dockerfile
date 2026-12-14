# syntax=docker/dockerfile:1

# Tour de Cloud has no build `target` option and always builds the LAST stage,
# so the production runtime stage must stay at the bottom of this file.

ARG RUST_VERSION=1.96
ARG DEBIAN_RELEASE=bookworm

# ---- Shared base: manifests + a dummy main ----------------------------------
# Dependencies are compiled against the dummy main first, so those layers are
# reused as long as Cargo.toml / Cargo.lock don't change.
FROM rust:${RUST_VERSION}-${DEBIAN_RELEASE} AS base
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs

# ---- Development image (used by compose.yaml) -------------------------------
FROM base AS debug
RUN cargo build --locked
COPY src ./src
RUN touch src/main.rs && cargo build --locked
EXPOSE 8000
HEALTHCHECK --interval=5s --timeout=3s --start-period=60s \
    CMD ["/app/target/debug/backend", "healthcheck"]
CMD ["/app/target/debug/backend"]

# ---- Release build -----------------------------------------------------------
FROM base AS build
RUN cargo build --locked --release
COPY src ./src
RUN touch src/main.rs && cargo build --locked --release

# ---- Production runtime (must be the last stage) -----------------------------
FROM debian:${DEBIAN_RELEASE}-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --no-create-home app
COPY --from=build /app/target/release/backend /usr/local/bin/backend
USER app
EXPOSE 8000
HEALTHCHECK --interval=10s --timeout=3s --start-period=60s \
    CMD ["backend", "healthcheck"]
CMD ["backend"]
