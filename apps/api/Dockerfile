# =============================================================================
# Stage 1 — Build
# =============================================================================
FROM rust:1.75-slim AS builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config libssl-dev && \
    rm -rf /var/lib/apt/lists/*

# Copy full workspace (needed for dependency resolution across all crates)
COPY Cargo.toml Cargo.lock* ./
COPY crates/ ./crates/
COPY apps/api/ ./apps/api/
COPY apps/worker/ ./apps/worker/

# Build dependencies (download + compile)
RUN cargo fetch
RUN cargo build --package api --release

# =============================================================================
# Stage 2 — Runtime (minimal, no Rust toolchain)
# =============================================================================
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates libssl3 && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary from builder stage
COPY --from=builder /app/target/release/api /app/api

# Non-root user for security
RUN useradd --create-home --shell /bin/bash botuser && \
    chown -R botuser:botuser /app
USER botuser

EXPOSE 8080

CMD ["/app/api"]