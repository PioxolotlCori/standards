//! Entry point: `cori-service-template` (or `run`) runs the service, `cori-service-template health` checks liveness.

use std::time::SystemTime;

use anyhow::bail;
use cori_service_template::config::Config;
use cori_service_template::health;
use tokio::signal::unix::{SignalKind, signal};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    // In release builds `panic = "abort"`: the hook logs the panic, then the process ends and the supervisor
    // (container or node) restarts it.
    std::panic::set_hook(Box::new(|info| {
        tracing::error!(panic = %info, "panic");
    }));
    let config = Config::from_env()?;
    match std::env::args().nth(1).as_deref() {
        None | Some("run") => run(&config).await,
        Some("health") => {
            let max_age = config.heartbeat_every * health::MISSED_BEATS;
            if health::is_fresh(&config.heartbeat, SystemTime::now(), max_age) {
                Ok(())
            } else {
                bail!("heartbeat missing or older than {max_age:?}")
            }
        }
        Some(other) => bail!("unknown command {other}; use run or health"),
    }
}

/// Works until SIGTERM or Ctrl+C; the only work of the template is the heartbeat.
async fn run(config: &Config) -> anyhow::Result<()> {
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "service started");
    let mut terminate = signal(SignalKind::terminate())?;
    let mut tick = tokio::time::interval(config.heartbeat_every);
    loop {
        tokio::select! {
            _ = tick.tick() => match health::beat(&config.heartbeat) {
                Ok(()) => tracing::debug!("heartbeat written"),
                Err(e) => tracing::warn!(error = %e, "cannot write heartbeat"),
            },
            _ = terminate.recv() => break,
            result = tokio::signal::ctrl_c() => {
                result?;
                break;
            }
        }
    }
    tracing::info!("shutdown requested, stopping");
    Ok(())
}
