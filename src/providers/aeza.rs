use std::time::Duration;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize };
use serde_json::Value;
use tracing::{ info, debug };
use async_trait::async_trait;
use crate::config::AezaConfig;
use super::{VPSProvider, ProviderInfo };

const API_BASE_URL: &str = "https://my.aeza.net/api/v2";

// --- AEZA data types ---
#[derive(Deserialize, Serialize, Debug)]
pub struct Service {
    pub id: i64,
    pub name: String,
    pub status: String,
    #[serde(rename = "productId")]
    pub product_id: Option<i64>,
    #[serde(rename = "expireAt")]
    pub expire_at: Option<String>,
    pub ip: Option<String>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Product {
    pub id: i64,
    pub name: String,
    #[serde(rename = "isAvailable")]
    pub is_available: bool,
    #[serde(rename = "type")]
    pub product_type: ProductType,
    pub group: Option<ProductGroup>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct ProductType {
    pub slug: String,
    pub name: String,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct ProductGroup {
    pub id: i64,
    pub name: String,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct SshKey {
    pub id: i64,
    pub name: String,
    pub body: String,
}

#[derive(Serialize, Debug)]
pub struct CreateOrderRequest {
    pub method: String,
    pub orders: Vec<CreateOrderParams>,
}

#[derive(Serialize, Debug)]
pub struct CreateOrderParams {
    #[serde(rename = "productId")]
    pub product_id: i64,
    pub term: String,
    #[serde(rename = "termCount")]
    pub term_count: u32,
    pub name: String,
    pub count: u32,
    pub parameters: serde_json::Value,
    #[serde(rename = "sshKeysIds", skip_serializing_if = "Option::is_none")]
    pub ssh_keys: Option<Vec<i64>>,
    #[serde(rename = "userData", skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,
    #[serde(rename = "autoProlong", skip_serializing_if = "Option::is_none")]
    pub auto_prolong: Option<bool>,
}

// --- API list wrapper ---
#[derive(Deserialize, Debug)]
struct AezaList<T>{
    items: Vec<T>,
}

#[derive(Deserialize, Debug)]
struct AezaResponse<T> {
    data: T,
}

// --- Client ---
pub struct AezaClient {
    http: reqwest::Client,
    api_key: String,
    config: AezaConfig,
}

impl AezaClient {
    pub fn new(
        api_key: String,
        config: AezaConfig) -> Self {
        Self {
            http: reqwest::Client::new(),
            api_key,
            config,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}",
                API_BASE_URL,
                path.trim_start_matches('/'))
    }


    async fn get<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Result<T> {
        let url = format!("{}/{}", API_BASE_URL, path.trim_start_matches('/'));
        let resp = self.http
            .get(&url)
            .header("X-API-Key", &self.api_key)
            .send()
            .await?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow!("GET {} -> {}: {}", url, status, body));
        }

        Ok(resp.json::<T>().await?)
    }

    async fn post<B: Serialize, T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        body: &B
    ) -> Result<T> {
        let url = format!("{}/{}", API_BASE_URL, path.trim_start_matches('/'));
        let resp = self.http
            .post(&url)
            .header("X-API-Key", &self.api_key)
            .json(body)
            .send()
            .await?;

        let status = resp.status();
        if !status.is_success() {
            let body_text = resp.text().await.unwrap_or_default();
            return Err(anyhow!("POST {} -> {}: {}", url, status, body_text));
        }

        let wrapper: AezaResponse<T> = resp.json().await?;
        Ok(wrapper.data)
    }

    async fn post_no_body(&self, path: &str) -> Result<Value> {
        let url = format!("{}/{}", API_BASE_URL, path.trim_start_matches('/'));
        let resp = self.http
            .post(&url)
            .header("X-API-Key", &self.api_key)
            .header("Content-Length", "0")
            .send()
            .await?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow!("POST {} -> {}: {}", url, status, body));
        }

        let wrapper: AezaResponse<Value> = resp.json().await?;
        Ok(wrapper.data)
    }

    // --- Services (VPS) ---
    pub async fn get_raw(&self, path: &str) -> Result<String> {
        let url = format!("{}/{}", API_BASE_URL, path.trim_start_matches('/'));
        let resp = self.http
            .get(&url)
            .header("X-API-Key", &self.api_key)
            .send()
            .await?;
        Ok(resp.text().await?)
    }
    /// List of all services on the account
    pub async fn list_services(&self) -> Result<Vec<Service>> {
        let list: AezaList<Service> = self.get("services").await?;
        Ok(list.items)
    }

    /// Find a service by name. Return None if not found
    pub async fn service_by_name(&self, name: &str) -> Result<Option<Service>> {
        let list = self.list_services().await?;
        Ok(list.into_iter().find(|service| service.name == name))
    }

    /// Get one service by id
    pub async fn get_service(&self, id: i64) -> Result<Service> {
        self.get(&format!("services/{}", id)).await
    }

    /// Create (order) a new service. Returns the raw API response
    pub async fn create_service(&self, params: CreateOrderParams) -> Result<Value> {
        let request = CreateOrderRequest {
            method: "balance".into(),
            orders: vec![params],
        };

        let url = self.url("/services/orders");

        let resp = self.http
            .post(&url)
            .header("X-API-Key", &self.api_key)
            .json(&request)
            .send()
            .await?;

        let status = resp.status();
        let body = resp.text().await?;

        if !status.is_success() {
            return Err(anyhow!(
                "AEZA API error {}: {}",
                status,
                body
            ));
        }

        let json: Value = serde_json::from_str(&body)
            .unwrap_or_else(|_| panic!("AEZA response: {}", body));

        Ok(json)

    }

    /// Pooling activations status
    pub async fn wait_until_active(
        &self,
        name: &str,
        interval: std::time::Duration,
        timeout: std::time::Duration,
    ) -> Result<Service> {
        let start = std::time::Instant::now();

        loop {
            if start.elapsed() >= timeout {
                return Err(anyhow!(
                    "Timeout waiting for service {} to become active",
                    name
                ));
            }

            match self.service_by_name(name).await {
                Ok(Some(service)) => {
                    info!(
                        "VPS {} status {}",
                        service.name,
                        service.status
                    );

                    if service.status.eq_ignore_ascii_case("active") {
                        return Ok(service);
                    }
                }
                Ok(None) => {
                    debug!("VPS {} not found", name);
                }
                Err(e) => {
                    tracing::warn!("Failed to check VPS status {}", e);
                }
            }
            tokio::time::sleep(interval).await;
        }
    }

    /// Suspend (stop) a service
    pub async fn suspend_service(&self, id: i64) -> Result<()> {
        self.post_no_body(&format!("services/{}/ctl/suspend", id)).await?;
        Ok(())
    }

    /// Resume (start) a service
    pub async fn resume_service(&self, id: i64) -> Result<()> {
        self.post_no_body(&format!("services/{}/ctl/resume", id)).await?;
        Ok(())
    }

    /// Restart a service
    pub async fn restart_service(&self, id: i64) -> Result<()> {
        self.post_no_body(&format!("services/{}/ctl/restart", id)).await?;
        Ok(())
    }

    // --- Product & OS ---
    /// Available VPS products (plans)
    pub async fn list_products(&self) -> Result<Vec<Product>> {
        let list: AezaList<Product> = self.get("services/products").await?;
        Ok(list.items)
    }

    /// Available OS image
    pub async fn list_os(&self) -> Result<Value> {
        self.get("services/operating-systems").await
    }

    // --- SSH keys ---
    /// List SSH keys on the account
    pub async fn list_ssh_keys(&self) -> Result<Vec<SshKey>> {
        let list: AezaList<SshKey> = self.get("services/ssh-keys").await?;
        Ok(list.items)
    }

    /// Add a new SSH key. Returns created key
    pub async fn create_ssh_key(&self, name: &str, public_key: &str) -> Result<SshKey> {
        self.post(
            "services/ssh-keys",
            &serde_json::json!({
                "name": name,
                "body": public_key
            }),
        )
            .await
    }

    // --- Account ---
    /// Account info
    pub async fn account_info(&self) -> Result<Value> {
        self.get("account/me").await
    }
}

#[async_trait]
impl VPSProvider for AezaClient {
    async fn deploy(&self) -> std::result::Result<String, String> {
        let config = &self.config;

        // 1. Check if VPS already exist
        let existing = self
            .service_by_name(&config.name)
            .await
            .map_err(|e| format!("failed to check VPS: {:#}", e))?;

        if let Some(service) = existing {
            return Ok(format!(
                "⚠️ VPS already exists! \n\n\
                Name: {}\n\
                ID: {}\n\
                Status: {}\n\
                IP: {}",
                service.name,
                service.id,
                service.status,
                service.ip.as_deref().unwrap_or("not assigned")
            ));
        }

        // 2. Create VPS
        let params = CreateOrderParams {
            product_id: config.product_id,
            term: config.period.clone(),
            term_count: 1,
            name: config.name.clone(),
            count: 1,
            parameters: serde_json::json!({
                "os": config.os_id,
                "cpu": 1,
                "ram": 2,
                "rom": 30
            }),
            ssh_keys: Some(vec![config.ssh_key_id]),
            user_data: None,
            auto_prolong: Some(false)
        };

        let response = self
            .create_service(params)
            .await
            .map_err(|e| format!("failed to create VPS: {:#}", e))?;

        info!("AEZA VPS deployment requested: {}", config.name);

        Ok(format!(
            "⏳ VPS creation request accepted!\n\n\
            Name: {}\n\
            Waiting for activation...",
            config.name))
    }

    async fn status(&self) -> std::result::Result<String, String> {
        let config = &self.config;

        let service = self
            .service_by_name(&config.name)
            .await
            .map_err(|e| format!("failed to get VPS status: {:#}", e))?;

        match service {
            Some(service) => {
                Ok(format!(
                    "🖥 VPS Status\n\n\
                Name: {}\n\
                ID: {}\n\
                Status: {}\n\
                IP: {}\n\
                Product ID: {}\n\
                Expires: {}",
                    service.name,
                    service.id,
                    service.status,
                    service.ip.as_deref().unwrap_or("not assigned"),
                    service.product_id
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| "unknown".to_string()),
                    service.expire_at.as_deref().unwrap_or("unknown"),
                ))
            }

            None => {
                Ok(format!(
                    "⏳ VPS not found\n\n\
                Name: {}\n\
                The VPS may still be provisioning or the order has not been processed yet.",
                    config.name
                ))
            }
        }
    }

    async fn info(&self) -> std::result::Result<ProviderInfo, String> {
        let config = &self.config;

        let products = self
            .list_products()
            .await
            .map_err(|e| format!("failed to get products: {:#}", e))?;

        let product = products
            .iter()
            .find(|p| p.id == config.product_id);

        let text = match product {
            Some(product) => {
                format!(
                    "AEZA VPS Provider\n\n\
                VPS name: {}\n\
                Product: {}\n\
                Product ID: {}\n\
                Product type: {}\n\
                Available: {}\n\
                OS ID: {}\n\
                Period: {}",
                    config.name,
                    product.name,
                    product.id,
                    product.product_type.name,
                    product.is_available,
                    config.os_id,
                    config.period,
                )
            }

            None => {
                format!(
                    "AEZA VPS Provider\n\n\
                VPS name: {}\n\
                Product ID: {}\n\
                Product not found in available products.",
                    config.name,
                    config.product_id,
                )
            }
        };

        Ok(ProviderInfo {
            text,
            file: None,
        })
    }

    async fn wait_until_active(
        &self,
        interval: Duration,
        timeout: Duration
    ) -> Result<String, String> {
        let service = self
            .wait_until_active(
                &self.config.name,
                interval,
                timeout,
            )
            .await
            .map_err(|e| format!("{:#}", e))?;

        Ok(format!(
            "🚀 VPS successfully activated! \n\n\
            Name: {}\n\
            ID: {}\n\
            Status: {}",
            service.name,
            service.id,
            service.status
        ))
    }
}