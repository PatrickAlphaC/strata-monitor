# Build stage - start with Node.js image and add Rust
FROM node:22-alpine AS builder

# Install Rust and build dependencies
RUN apk add --no-cache \
    curl \
    build-base \
    openssl-dev \
    pkgconfig \
    && curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y \
    && source $HOME/.cargo/env

WORKDIR /app

# Copy manifests
COPY Cargo.toml ./

# Copy source code
COPY src ./src
COPY rindexer.yaml ./
COPY abis ./abis

# Add cargo to PATH and build the application in release mode
ENV PATH="/root/.cargo/bin:${PATH}"
RUN cargo build --release

# Runtime stage
FROM alpine:latest

# Install runtime dependencies
RUN apk add --no-cache \
    ca-certificates \
    libgcc \
    libssl3

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/strata /app/strata
COPY --from=builder /app/rindexer.yaml /app/rindexer.yaml
COPY --from=builder /app/abis /app/abis

# Expose health check port
EXPOSE 8080

# Run the application
CMD ["/app/strata", "--indexer"]
