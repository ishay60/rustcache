# RustCache Makefile
# Provides common development commands

.PHONY: all build release test bench check fmt clippy clean docker docker-build docker-run docker-stop docker-compose-up docker-compose-down install uninstall help

# Default target
all: check build test

# Build debug version
build:
	cargo build

# Build release version
release:
	cargo build --release

# Run all tests
test:
	cargo test

# Run tests with output
test-verbose:
	cargo test -- --nocapture

# Run integration tests (requires running server)
test-integration:
	cargo test --test integration_test -- --ignored

# Run benchmarks
bench:
	cargo bench

# Check code without building
check:
	cargo check --all-features

# Format code
fmt:
	cargo fmt

# Check formatting
fmt-check:
	cargo fmt -- --check

# Run clippy linter
clippy:
	cargo clippy --all-targets --all-features -- -D warnings

# Clean build artifacts
clean:
	cargo clean

# Run the server (debug mode)
run:
	cargo run

# Run the server (release mode)
run-release:
	cargo run --release

# Run with custom options
run-custom:
	cargo run -- --port 6379 --host 0.0.0.0 --metrics-port 9090

# Build Docker image
docker-build:
	docker build -t rustcache:latest .

# Run Docker container
docker-run:
	docker run -d --name rustcache -p 6379:6379 -p 9090:9090 rustcache:latest

# Stop and remove Docker container
docker-stop:
	docker stop rustcache || true
	docker rm rustcache || true

# Start with docker-compose
docker-compose-up:
	docker-compose up -d

# Start with docker-compose including monitoring stack
docker-compose-monitoring:
	docker-compose --profile monitoring up -d

# Stop docker-compose
docker-compose-down:
	docker-compose down

# View docker-compose logs
docker-compose-logs:
	docker-compose logs -f

# Install locally
install:
	cargo install --path .

# Uninstall
uninstall:
	cargo uninstall rustcache

# Generate documentation
doc:
	cargo doc --no-deps --open

# Generate code coverage report (requires cargo-llvm-cov)
coverage:
	cargo llvm-cov --all-features --lcov --output-path lcov.info

# Run all checks (CI pipeline locally)
ci: fmt-check clippy test

# Quick sanity check
quick-check: fmt-check check clippy

# Watch for changes and run tests (requires cargo-watch)
watch:
	cargo watch -x test

# Watch for changes and run (requires cargo-watch)
watch-run:
	cargo watch -x run

# Connect to running server with redis-cli
redis-cli:
	redis-cli -p 6379

# Show metrics from running server
metrics:
	curl -s http://localhost:9090/metrics

# Show server info
info:
	redis-cli -p 6379 INFO

# Ping server
ping:
	redis-cli -p 6379 PING

# Help
help:
	@echo "RustCache Makefile"
	@echo ""
	@echo "Usage: make [target]"
	@echo ""
	@echo "Build targets:"
	@echo "  build              Build debug version"
	@echo "  release            Build release version"
	@echo "  clean              Clean build artifacts"
	@echo "  install            Install locally"
	@echo "  uninstall          Uninstall"
	@echo ""
	@echo "Test targets:"
	@echo "  test               Run all tests"
	@echo "  test-verbose       Run tests with output"
	@echo "  test-integration   Run integration tests (requires running server)"
	@echo "  bench              Run benchmarks"
	@echo "  coverage           Generate code coverage report"
	@echo ""
	@echo "Code quality:"
	@echo "  check              Check code without building"
	@echo "  fmt                Format code"
	@echo "  fmt-check          Check formatting"
	@echo "  clippy             Run clippy linter"
	@echo "  ci                 Run all CI checks locally"
	@echo "  quick-check        Quick sanity check"
	@echo ""
	@echo "Run targets:"
	@echo "  run                Run server (debug mode)"
	@echo "  run-release        Run server (release mode)"
	@echo "  run-custom         Run with custom options"
	@echo "  watch              Watch for changes and run tests"
	@echo "  watch-run          Watch for changes and run server"
	@echo ""
	@echo "Docker targets:"
	@echo "  docker-build       Build Docker image"
	@echo "  docker-run         Run Docker container"
	@echo "  docker-stop        Stop and remove Docker container"
	@echo "  docker-compose-up  Start with docker-compose"
	@echo "  docker-compose-monitoring  Start with monitoring stack"
	@echo "  docker-compose-down  Stop docker-compose"
	@echo "  docker-compose-logs  View docker-compose logs"
	@echo ""
	@echo "Utility targets:"
	@echo "  doc                Generate and open documentation"
	@echo "  redis-cli          Connect to server with redis-cli"
	@echo "  metrics            Show metrics from running server"
	@echo "  ping               Ping server"
	@echo "  info               Show server info"
	@echo "  help               Show this help message"
