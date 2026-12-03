use std::collections::HashMap;
use std::sync::Arc;
use anyhow::{ Context, Result };
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct Config(Arc<Inner>);

#[derive(Debug, Deserialize, Clone)]
struct Inner {
    pub telegram_config: TelegramConfig,
    pub inbound_vps_config: InboundVpsConfig,
    pub outbound_vps_config: OutboundVpsConfig,
    pub dynamic_dns_config: DynamicDnsConfig,
    pub vps_provider: VPSProviders,
    pub ddns_provider: DDNSProviders,
}

#[derive(Debug, Deserialize, Clone)]
pub struct TelegramConfig {
    pub token: String,
    pub admin_id: u64,
}

// --- Provider selection ---
#[derive(Debug, Deserialize, Clone)]
pub struct ProviderSelection {
    pub provider: String,
    pub api_key: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct InboundVpsConfig {
    #[serde(flatten)]
    pub selection: ProviderSelection,
}

#[derive(Debug, Deserialize, Clone)]
pub struct OutboundVpsConfig {
    #[serde(flatten)]
    pub selection: ProviderSelection,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DynamicDnsConfig {
    pub provider: String,
}

// --- VPS providers ---
#[derive(Debug, Deserialize, Clone)]
pub struct VPSProviders {
    pub aeza: Option<AezaConfig>,
    pub vultr: Option<VultrConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AezaConfig {
    pub name: String,
    pub product_id: i64,
    pub os_id: i64,
    pub ssh_key_id: i64,
    pub period: String
}

#[derive(Debug, Deserialize, Clone)]
pub struct VultrConfig {
    pub token: Option<String>,
    pub plan_id: Option<String>,
    pub region: Option<String>,
    pub os_id: Option<String>,
}

// --- DDNS providers ---
#[derive(Debug, Deserialize, Clone)]
pub struct DDNSProviders {
    pub cloudflare: Option<CloudflareConfig>,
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
        let settings = config::Config::builder()
            .add_source(config::File::with_name("config"))
            .add_source(config::File::with_name("config.local")
                .required(false))
            .build()
            .context("failed to load config")?; 

        let inner: Inner = settings
            .try_deserialize()
            .context("failed to deserialize config")?;

        Ok(Self(Arc::new(inner)))
    }

    pub fn telegram_config(&self) -> &TelegramConfig { &self.0.telegram_config }
    pub fn inbound_vps_config(&self) -> &InboundVpsConfig { &self.0.inbound_vps_config }
    pub fn outbound_vps_config(&self) -> &OutboundVpsConfig { &self.0.outbound_vps_config }
    pub fn dynamic_dns_config(&self) -> &DynamicDnsConfig { &self.0.dynamic_dns_config }
    pub fn vps_provider(&self) -> &VPSProviders { &self.0.vps_provider }
    pub fn ddns_provider(&self) -> &DDNSProviders { &self.0.ddns_provider }
}