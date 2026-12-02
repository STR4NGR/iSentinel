mod aeza;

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
}

#[async_trait]
pub trait CheckpointProvider: Send + Sync {
    async fn set_dns(&self, ip: &str) -> Result<String, String>;
    async fn info(&self) -> Result<ProviderInfo, String>;
}