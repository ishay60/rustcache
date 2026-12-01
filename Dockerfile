# Build stage
FROM rust:1-alpine AS builder

# Install build dependencies
RUN apk add --no-cache musl-dev

WORKDIR /app

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Create dummy main.rs to cache dependencies
RUN mkdir -p src benches && \
    echo "fn main() {}" > src/main.rs && \
    echo "pub fn dummy() {}" > src/lib.rs && \
    echo "fn main() {}" > benches/throughput.rs

# Build dependencies (this layer will be cached)
RUN cargo build --release && rm -rf src benches

# Copy source code
COPY src ./src
COPY benches ./benches
COPY tests ./tests

# Build the actual application
RUN touch src/main.rs src/lib.rs && cargo build --release

# Runtime stage
FROM alpine:3.19

# Install runtime dependencies (including netcat for health check)
RUN apk add --no-cache ca-certificates netcat-openbsd

# Create non-root user
RUN addgroup -g 1000 rustcache && \
    adduser -D -u 1000 -G rustcache rustcache

# Copy binary from builder
COPY --from=builder /app/target/release/rustcache /usr/local/bin/rustcache

# Set ownership
RUN chown rustcache:rustcache /usr/local/bin/rustcache

# Switch to non-root user
USER rustcache

# Expose ports
EXPOSE 6379 9090

# Set default environment variables
ENV RUST_LOG=info

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD echo "PING" | nc -w 1 localhost 6379 | grep -q "PONG" || exit 1

# Run the server
ENTRYPOINT ["rustcache"]
CMD ["--host", "0.0.0.0", "--port", "6379", "--metrics-port", "9090"]
