use async_trait::async_trait;
use reqwest::{Client, Response};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;

use crate::{ApiConfig, QuoteRequest, QuoteResponse, BuildRequest, BuildResponse, ApiError, ApiResult};

#[async_trait]
pub trait ProtocolinkApi: Send + Sync {
    async fn get_quote(&self, request: QuoteRequest) -> ApiResult<QuoteResponse>;
    async fn build_transaction(&self, request: BuildRequest) -> ApiResult<BuildResponse>;
    async fn get_tokens(&self, chain_id: u64) -> ApiResult<Vec<String>>;
    async fn get_networks(&self) -> ApiResult<Vec<u64>>;
}

pub struct ProtocolinkClient {
    client: Client,
    config: ApiConfig,
    request_count: AtomicU64,
    last_reset: Instant,
    semaphore: Semaphore,
}

impl ProtocolinkClient {
    pub fn new(config: ApiConfig) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout))
            .build()
            .expect("Failed to build HTTP client");
        
        Self { 
            client, 
            config,
            request_count: AtomicU64::new(0),
            last_reset: Instant::now(),
            semaphore: Semaphore::new(config.max_concurrent_requests as usize),
        }
    }

    pub fn with_default_config() -> Self {
        Self::new(ApiConfig::default())
    }
    
    fn check_rate_limit(&self) -> Result<(), ApiError> {
        let current_time = Instant::now();
        
        // Reset counter every minute
        if current_time.duration_since(self.last_reset) > Duration::from_secs(60) {
            self.request_count.store(0, Ordering::SeqCst);
        }
        
        let count = self.request_count.fetch_add(1, Ordering::SeqCst);
        
        if count >= self.config.max_requests_per_minute {
            return Err(ApiError::RateLimitExceeded(format!(
                "Rate limit exceeded: {} requests per minute",
                self.config.max_requests_per_minute
            )));
        }
        
        Ok(())
    }

    async fn make_request<T>(&self, endpoint: &str, body: Option<&T>) -> ApiResult<Response>
    where
        T: Serialize + ?Sized,
    {
        // Check rate limit
        self.check_rate_limit()?;
        
        // Acquire semaphore for concurrent request limiting
        let _permit = self.semaphore.acquire().await
            .map_err(|e| ApiError::ConcurrencyError(e.to_string()))?;

        let url = format!("{}{}", self.config.base_url, endpoint);
        let mut request = self.client.post(&url);

        if let Some(api_key) = &self.config.api_key {
            request = request.header("X-API-Key", api_key);
        }

        if let Some(body) = body {
            request = request.json(body);
        }

        let response = request
            .send()
            .await
            .map_err(|e| ApiError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(ApiError::HttpError(format!(
                "HTTP {}: {}",
                response.status(),
                response.text().await.unwrap_or_default()
            )));
        }

        Ok(response)
    }
}

#[async_trait]
impl ProtocolinkApi for ProtocolinkClient {
    async fn get_quote(&self, request: QuoteRequest) -> ApiResult<QuoteResponse> {
        let response = self.make_request("/v1/quote", Some(&request)).await?;
        let quote_response: QuoteResponse = response
            .json()
            .await
            .map_err(|e| ApiError::DeserializationError(e.to_string()))?;
        Ok(quote_response)
    }

    async fn build_transaction(&self, request: BuildRequest) -> ApiResult<BuildResponse> {
        let response = self.make_request("/v1/build", Some(&request)).await?;
        let build_response: BuildResponse = response
            .json()
            .await
            .map_err(|e| ApiError::DeserializationError(e.to_string()))?;
        Ok(build_response)
    }

    async fn get_tokens(&self, chain_id: u64) -> ApiResult<Vec<String>> {
        let response = self.make_request(&format!("/v1/tokens/{}", chain_id), None).await?;
        let tokens: Vec<String> = response
            .json()
            .await
            .map_err(|e| ApiError::DeserializationError(e.to_string()))?;
        Ok(tokens)
    }

    async fn get_networks(&self) -> ApiResult<Vec<u64>> {
        let response = self.make_request("/v1/networks", None).await?;
        let networks: Vec<u64> = response
            .json()
            .await
            .map_err(|e| ApiError::DeserializationError(e.to_string()))?;
        Ok(networks)
    }
}