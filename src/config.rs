use std::sync::Arc;
use anyhow::{ Context, Result };
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct Config(Arc<Inner>);

#[derive(Debug, Deserialize, Clone)]
struct Inner {
    pub telegram_config: TelegramConfig,
    pub bootstrap_config: BootstrapConfig,
    pub inbound_vps_config: InboundVpsConfig,
    pub outbound_vps_config: OutboundVpsConfig,
    pub cloudflare_config: CloudflareConfig
}

#[derive(Debug, Deserialize, Clone)]
pub struct TelegramConfig {
    pub token: String,
    pub admin_id: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct BootstrapConfig {
    pub listen: String,
    pub script_dir : String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct InboundVpsConfig {
    pub api_key: String,
    pub name: Option<String>,
    pub product_id: Option<i64>,
    pub os_id: Option<i64>,
    pub ssh_key_id: Option<i64>,
    pub period: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct OutboundVpsConfig {
    pub provider: String,
    pub vultr: Option<VultrConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct VultrConfig {
    pub token: Option<String>,
    pub plan_id: Option<String>,
    pub region: Option<String>,
    pub os_id: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CloudflareConfig {
    pub token: String,
    pub zone_id: String,
    pub record_id: String,
    pub record_name: String,
}

impl Config {
    pub fn from_file() -> Result<Self> {
        let base = std::fs::read_to_string("config.toml")
            .context("cannot read config.toml")?;
        let mut inner: Inner = toml::from_str(&base)
            .context("failed to parse config.toml")?;

        if let Ok(local) = std::fs::read_to_string("config.local.toml") {
            inner = toml::from_str(&local)
                .context("failed to parse config.toml")?;
        }

        Ok(Self(Arc::new(inner)))
    }

    pub fn telegram_config(&self) -> &TelegramConfig { &self.0.telegram_config }
    pub fn bootstrap_config(&self) -> &BootstrapConfig { &self.0.bootstrap_config }
    pub fn inbound_vps_config(&self) -> &InboundVpsConfig { &self.0.inbound_vps_config }
    pub fn outbound_vps_config(&self) -> &OutboundVpsConfig { &self.0.outbound_vps_config }
    pub fn cloudflare_config(&self) -> &CloudflareConfig { &self.0.cloudflare_config }
}