//! Server module - TCP server and connection handling.

mod connection;
mod handler;

pub use connection::Connection;
pub use handler::CommandHandler;

use crate::protocol::RespValue;
use crate::storage::Store;
use prometheus::{
    Counter, Encoder, Histogram, HistogramOpts, IntGauge, Opts, Registry, TextEncoder,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::signal;
use tokio::sync::broadcast;
use tracing::{debug, error, info, warn};

/// Server configuration
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// Address to bind to
    pub addr: SocketAddr,
    /// Metrics address
    pub metrics_addr: SocketAddr,
    /// Maximum memory (0 = unlimited)
    pub max_memory: usize,
    /// Number of shards
    pub num_shards: usize,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            addr: "127.0.0.1:6379".parse().unwrap(),
            metrics_addr: "127.0.0.1:9090".parse().unwrap(),
            max_memory: 0,
            num_shards: 64,
        }
    }
}

/// Metrics for monitoring
pub struct Metrics {
    pub registry: Registry,
    pub commands_total: Counter,
    pub commands_failed: Counter,
    pub connections_total: Counter,
    pub active_connections: IntGauge,
    pub command_duration: Histogram,
    pub keys_total: IntGauge,
    pub memory_used: IntGauge,
}

impl Metrics {
    pub fn new() -> Self {
        let registry = Registry::new();

        let commands_total = Counter::with_opts(Opts::new(
            "rustcache_commands_total",
            "Total number of commands processed",
        ))
        .unwrap();

        let commands_failed = Counter::with_opts(Opts::new(
            "rustcache_commands_failed",
            "Total number of failed commands",
        ))
        .unwrap();

        let connections_total = Counter::with_opts(Opts::new(
            "rustcache_connections_total",
            "Total number of connections",
        ))
        .unwrap();

        let active_connections = IntGauge::with_opts(Opts::new(
            "rustcache_active_connections",
            "Number of active connections",
        ))
        .unwrap();

        let command_duration = Histogram::with_opts(HistogramOpts::new(
            "rustcache_command_duration_seconds",
            "Command execution duration in seconds",
        ))
        .unwrap();

        let keys_total = IntGauge::with_opts(Opts::new(
            "rustcache_keys_total",
            "Total number of keys in cache",
        ))
        .unwrap();

        let memory_used = IntGauge::with_opts(Opts::new(
            "rustcache_memory_used_bytes",
            "Memory used by cache in bytes",
        ))
        .unwrap();

        registry.register(Box::new(commands_total.clone())).unwrap();
        registry
            .register(Box::new(commands_failed.clone()))
            .unwrap();
        registry
            .register(Box::new(connections_total.clone()))
            .unwrap();
        registry
            .register(Box::new(active_connections.clone()))
            .unwrap();
        registry
            .register(Box::new(command_duration.clone()))
            .unwrap();
        registry.register(Box::new(keys_total.clone())).unwrap();
        registry.register(Box::new(memory_used.clone())).unwrap();

        Self {
            registry,
            commands_total,
            commands_failed,
            connections_total,
            active_connections,
            command_duration,
            keys_total,
            memory_used,
        }
    }

    pub fn export(&self) -> String {
        let encoder = TextEncoder::new();
        let metric_families = self.registry.gather();
        let mut buffer = Vec::new();
        encoder.encode(&metric_families, &mut buffer).unwrap();
        String::from_utf8(buffer).unwrap()
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

/// The main server struct
pub struct Server {
    config: ServerConfig,
    store: Arc<Store>,
    metrics: Arc<Metrics>,
    shutdown_tx: broadcast::Sender<()>,
}

impl Server {
    /// Create a new server with the given configuration
    pub fn new(config: ServerConfig) -> Self {
        let store = Arc::new(Store::new(config.max_memory, config.num_shards));
        let metrics = Arc::new(Metrics::new());
        let (shutdown_tx, _) = broadcast::channel(1);

        Self {
            config,
            store,
            metrics,
            shutdown_tx,
        }
    }

    /// Get a reference to the store
    pub fn store(&self) -> Arc<Store> {
        Arc::clone(&self.store)
    }

    /// Get a reference to metrics
    pub fn metrics(&self) -> Arc<Metrics> {
        Arc::clone(&self.metrics)
    }

    /// Run the server
    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let listener = TcpListener::bind(self.config.addr).await?;

        // Spawn metrics server
        let metrics = Arc::clone(&self.metrics);
        let metrics_addr = self.config.metrics_addr;
        let shutdown_rx = self.shutdown_tx.subscribe();

        tokio::spawn(async move {
            Self::run_metrics_server(metrics_addr, metrics, shutdown_rx).await;
        });

        // Spawn TTL expiration background task
        let store = Arc::clone(&self.store);
        let shutdown_rx = self.shutdown_tx.subscribe();
        tokio::spawn(async move {
            Self::run_expiration_task(store, shutdown_rx).await;
        });

        // Main accept loop
        let store = Arc::clone(&self.store);
        let metrics = Arc::clone(&self.metrics);
        let shutdown_tx = self.shutdown_tx.clone();

        loop {
            tokio::select! {
                result = listener.accept() => {
                    match result {
                        Ok((socket, addr)) => {
                            debug!("Accepted connection from {}", addr);
                            metrics.connections_total.inc();
                            metrics.active_connections.inc();

                            let store = Arc::clone(&store);
                            let metrics = Arc::clone(&metrics);
                            let shutdown_rx = shutdown_tx.subscribe();

                            tokio::spawn(async move {
                                if let Err(e) = Self::handle_connection(socket, store, metrics.clone(), shutdown_rx).await {
                                    debug!("Connection error: {}", e);
                                }
                                metrics.active_connections.dec();
                            });
                        }
                        Err(e) => {
                            error!("Failed to accept connection: {}", e);
                        }
                    }
                }
                _ = signal::ctrl_c() => {
                    info!("Received shutdown signal");
                    let _ = shutdown_tx.send(());
                    break;
                }
            }
        }

        info!("Server shutting down gracefully");
        Ok(())
    }

    async fn handle_connection(
        socket: TcpStream,
        store: Arc<Store>,
        metrics: Arc<Metrics>,
        mut shutdown_rx: broadcast::Receiver<()>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut connection = Connection::new(socket);
        let handler = CommandHandler::new(store);

        loop {
            tokio::select! {
                result = connection.read_command() => {
                    match result {
                        Ok(Some(cmd)) => {
                            let timer = metrics.command_duration.start_timer();

                            let response = handler.execute(&cmd).await;
                            metrics.commands_total.inc();

                            if matches!(response, RespValue::Error(_)) {
                                metrics.commands_failed.inc();
                            }

                            connection.write_response(&response).await?;
                            timer.observe_duration();
                        }
                        Ok(None) => {
                            // Connection closed
                            break;
                        }
                        Err(e) => {
                            // Unparseable input stays in the buffer, so carrying on would
                            // re-read it forever. Like Redis: reply with the error, then close.
                            warn!("Error reading command: {}", e);
                            let response = RespValue::Error(format!("ERR {}", e));
                            connection.write_response(&response).await?;
                            connection.flush().await?;
                            break;
                        }
                    }
                }
                _ = shutdown_rx.recv() => {
                    debug!("Connection received shutdown signal");
                    break;
                }
            }
        }

        Ok(())
    }

    async fn run_metrics_server(
        addr: SocketAddr,
        metrics: Arc<Metrics>,
        mut shutdown_rx: broadcast::Receiver<()>,
    ) {
        let listener = match TcpListener::bind(addr).await {
            Ok(l) => l,
            Err(e) => {
                error!("Failed to bind metrics server: {}", e);
                return;
            }
        };

        loop {
            tokio::select! {
                result = listener.accept() => {
                    if let Ok((mut socket, _)) = result {
                        let metrics_data = metrics.export();
                        let response = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
                            metrics_data.len(),
                            metrics_data
                        );
                        let _ = socket.write_all(response.as_bytes()).await;
                    }
                }
                _ = shutdown_rx.recv() => {
                    break;
                }
            }
        }
    }

    async fn run_expiration_task(store: Arc<Store>, mut shutdown_rx: broadcast::Receiver<()>) {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(100));

        loop {
            tokio::select! {
                _ = interval.tick() => {
                    store.expire_keys();
                }
                _ = shutdown_rx.recv() => {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_config_default() {
        let config = ServerConfig::default();
        assert_eq!(config.addr.port(), 6379);
        assert_eq!(config.num_shards, 64);
    }

    #[test]
    fn test_metrics_creation() {
        let metrics = Metrics::new();
        assert!(metrics.export().contains("rustcache_commands_total"));
    }
}
