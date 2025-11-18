# Strata Monitor Justfile

# Default recipe - show available commands
default:
    @just --list

# Start PostgreSQL in the background
db:
    docker compose up -d postgresql
    @echo "Waiting for PostgreSQL to be ready..."
    @sleep 2

# Run the monitor (assumes DB is already running)
run:
    cargo run --release -- --indexer

# Start everything: DB + Monitor
start: db
    cargo run --release -- --indexer

# Development mode (unoptimized build, faster compilation)
dev: db
    cargo run -- --indexer

# Development mode with debug logging
dev-debug: db
    RUST_LOG=debug cargo run -- --indexer

# Development mode with trace logging (very verbose, shows RPC calls)
dev-trace: db
    RUST_LOG=trace cargo run -- --indexer

# Stop all services
stop:
    docker compose down

# Reset the database (drops all data and recreates)
db-reset:
    docker compose down -v
    docker compose up -d postgresql
    @echo "Database reset complete. Waiting for PostgreSQL to be ready..."
    @sleep 2

# View database logs
db-logs:
    docker compose logs -f postgresql

# View monitor logs (if running via docker)
logs:
    docker compose logs -f strata-monitor

# Connect to PostgreSQL CLI
db-shell:
    docker compose exec postgresql psql -U postgres -d postgres

# Check database tables
db-tables:
    docker compose exec postgresql psql -U postgres -d postgres -c "\dt strata_timelock_controller.*"

# View recent CallScheduled events
db-events-scheduled:
    docker compose exec postgresql psql -U postgres -d postgres -c "SELECT block_number, target, delay, tx_hash FROM strata_timelock_controller.call_scheduled ORDER BY block_number DESC LIMIT 10;"

# View recent MinDelayChange events
db-events-delay:
    docker compose exec postgresql psql -U postgres -d postgres -c "SELECT block_number, old_duration, new_duration, tx_hash FROM strata_timelock_controller.min_delay_change ORDER BY block_number DESC LIMIT 10;"

# Check health endpoint
health:
    curl -s http://localhost:8080/health | jq .

# Build Docker image
build:
    docker compose build strata-monitor

# Run everything with Docker (full production setup)
docker-start:
    docker compose up -d

# View all container statuses
status:
    docker compose ps

# Clean build artifacts
clean:
    cargo clean
    docker compose down -v

# Regenerate rindexer code from YAML config
codegen:
    rindexer codegen typings
    rindexer codegen indexer

# Format code
fmt:
    cargo fmt

# Run linter
lint:
    cargo clippy
