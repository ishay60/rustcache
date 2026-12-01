//! RustCache - High-performance in-memory cache server
//!
//! A Redis-compatible cache server written in Rust for maximum performance.

use clap::Parser;
use rustcache::server::Server;
use std::net::SocketAddr;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

/// RustCache - A high-performance, Redis-compatible in-memory cache server
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Port to listen on
    #[arg(short, long, default_value = "6379")]
    port: u16,

    /// Host to bind to
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// Maximum memory in bytes (0 = unlimited)
    #[arg(long, default_value = "0")]
    maxmemory: usize,

    /// Number of shards for concurrent access
    #[arg(long, default_value = "64")]
    shards: usize,

    /// Metrics port for Prometheus endpoint
    #[arg(long, default_value = "9090")]
    metrics_port: u16,

    /// Log level (trace, debug, info, warn, error)
    #[arg(long, default_value = "info")]
    log_level: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let args = Args::parse();

    // Initialize logging
    let level = match args.log_level.to_lowercase().as_str() {
        "trace" => Level::TRACE,
        "debug" => Level::DEBUG,
        "info" => Level::INFO,
        "warn" => Level::WARN,
        "error" => Level::ERROR,
        _ => Level::INFO,
    };

    let subscriber = FmtSubscriber::builder()
        .with_max_level(level)
        .with_target(false)
        .with_thread_ids(true)
        .finish();

    tracing::subscriber::set_global_default(subscriber)?;

    info!("Starting RustCache v{}", env!("CARGO_PKG_VERSION"));

    let addr: SocketAddr = format!("{}:{}", args.host, args.port).parse()?;
    let metrics_addr: SocketAddr = format!("{}:{}", args.host, args.metrics_port).parse()?;

    let config = rustcache::server::ServerConfig {
        addr,
        metrics_addr,
        max_memory: args.maxmemory,
        num_shards: args.shards,
    };

    let server = Server::new(config);

    info!("RustCache listening on {}", addr);
    info!("Metrics available on http://{}/metrics", metrics_addr);

    server.run().await?;

    Ok(())
}
