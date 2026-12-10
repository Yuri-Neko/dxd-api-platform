# ── Stage 1: Build SvelteKit Static SPA ───────────────────────────────────────
FROM node:22-slim AS frontend-builder

WORKDIR /app/frontend
RUN corepack enable && corepack prepare pnpm@latest --activate

COPY frontend/package.json frontend/pnpm-lock.yaml frontend/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile

COPY frontend/ ./
RUN pnpm build

# ── Stage 2: Build Rust Axum + SQLx Release Binary ────────────────────────────
FROM rust:1-bookworm AS backend-builder

WORKDIR /app/backend

# Cache Cargo dependencies first
COPY backend/Cargo.toml backend/Cargo.lock backend/build.rs ./
RUN mkdir -p src/lib \
    && echo "pub fn dummy() {}" > src/lib.rs \
    && echo "fn main() {}" > src/main.rs \
    && cargo build --release \
    && rm -rf src

# Build actual backend
COPY backend/src ./src
RUN touch src/lib.rs src/main.rs && cargo build --release

# ── Stage 3: Minimal Debian Slim Runtime ──────────────────────────────────────
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --shell /usr/sbin/nologin dxd

WORKDIR /app

COPY --from=backend-builder /app/backend/target/release/api-rust-stats /app/api-rust-stats
COPY --from=frontend-builder /app/frontend/build /app/frontend/build

RUN mkdir -p /app/data && chown -R dxd:dxd /app

USER dxd

ENV HOST=0.0.0.0 \
    PORT=19133 \
    APP_ENV=production \
    COOKIE_SECURE=false \
    DATABASE_PATH=/app/data/dxd_api.db \
    FRONTEND_DIST=/app/frontend/build \
    RUST_LOG=api_rust_stats=info,tower_http=info

EXPOSE 19133
VOLUME ["/app/data"]

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:19133/health >/dev/null || exit 1

CMD ["/app/api-rust-stats"]
