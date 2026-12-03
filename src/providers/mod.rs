mod aeza;
use crate::config::Config;
use async_trait::async_trait;

pub struct ProviderInfo {
    pub text: String,
    pub file: Option<(String, Vec<u8>)>,
}

#[async_trait]
pub trait VPSProvider: Send + Sync {
    async fn deploy(&self) -> Result<String, String>;
    async fn status(&self) -> Result<String, String>;
    async fn info(&self) -> Result<ProviderInfo, String>;
    async fn wait_until_active(
        &self,
        interval: std::time::Duration,
        timeout: std::time::Duration,
    ) -> Result<String, String>;
}

#[async_trait]
pub trait CheckpointProvider: Send + Sync {
    async fn set_dns(&self, ip: &str) -> Result<String, String>;
    async fn info(&self) -> Result<ProviderInfo, String>;
}
pub fn build_inbound(cfg: &Config) -> anyhow::Result<Box<dyn VPSProvider>> {
    let selection = &cfg.inbound_vps_config().selection;

    tracing::info!(
        "AEZA provider: {}, API key present: {}, key length: {}",
        selection.provider,
        !selection.api_key.trim().is_empty(),
        selection.api_key.trim().len()
    );

    match selection.provider.as_str() {
        "aeza" => {
            let aeza_config = cfg
                .vps_provider()
                .aeza
                .clone()
                .ok_or_else(|| anyhow::anyhow!("aeza config not found"))?;

            Ok(Box::new(
                aeza::AezaClient::new(
                    selection.api_key.clone(),
                    aeza_config,
                )
            ))
        }
        "vultr" => {
            anyhow::bail!("vultr config not found");
        }
        provider => {
            anyhow::bail!("unknown provider {}", provider);
        }
    }
}