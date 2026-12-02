mod config;
pub mod bot;
mod providers;

use anyhow::Result;
use tracing::info;
use crate::config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::from_file()?;
    info!("starting");

    tokio::try_join!(
        bot::start(config.clone()),
    )?;

    Ok(())
}