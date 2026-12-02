use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize };
use serde_json::Value;
use tracing::{ info, debug };
use async_trait::async_trait;
use super::{ VPSProvider, ProviderInfo };

const API_BASE_URL: &str = "https://my.aeza.net/api/v2";

// --- AEZA data types ---
#[derive(Deserialize, Serialize, Debug)]
pub struct Service {
    pub id: i64,
    pub name: String,
    pub status: String,
    #[serde(rename = "productId")]
    pub product_id: i64,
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
    pub period: String,
    pub name: String,
    #[serde(rename = "osId", skip_serializing_if = "Option::is_none")]
    pub os_id: Option<i64>,
    #[serde(rename = "sshKeys", skip_serializing_if = "Option::is_none")]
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
}

impl AezaClient {
    pub fn new(api_key: String) -> Self {
        let http = reqwest::Client::new();
        debug!("AezaClient created");
        Self { http, api_key }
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
        self.post("services/orders", &request).await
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
        todo!()
    }

    async fn status(&self) -> std::result::Result<String, String> {
        todo!()
    }

    async fn info(&self) -> std::result::Result<ProviderInfo, String> {
        todo!()
    }
}