mod config;
pub mod bot;
mod providers;

use anyhow::Result;
use tracing::info;
use crate::config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    info!("starting");
    let config = Config::from_file()?;

    tokio::try_join!(
        bot::start(config.clone()),
    )?;

    Ok(())
}