# --- STAGE 1: Build ---
FROM rust:1.75-slim-bookworm as builder

WORKDIR /usr/src/kadirga
COPY . .

# Install dependencies for compilation (if any)
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Compile the project in release mode
RUN cargo build --release

# --- STAGE 2: Runtime ---
FROM debian:bookworm-slim

WORKDIR /usr/bin/kadirga

# Install runtime dependencies (OpenSSL is required by ethers/reqwest)
RUN apt-get update && apt-get install -y libssl3 ca-certificates && rm -rf /var/lib/apt/lists/*

# Copy the binary from the builder stage
COPY --from=builder /usr/src/kadirga/target/release/mev-sniffer .
# Also copy the pairs.rs/config if they are needed as external files, 
# but currently everything is compiled into the binary.

# Environment variables (Defaults, should be overridden in docker-compose or .env)
ENV RUST_LOG=info
ENV QUIET_MODE=false
ENV PROD_MODE=true

# Launch the ghost
CMD ["./mev-sniffer"]
