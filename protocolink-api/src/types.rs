use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub base_url: String,
    pub api_key: Option<String>,
    pub timeout: u64,
    pub retries: u32,
    pub max_requests_per_minute: u64,
    pub max_concurrent_requests: u32,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            base_url: "https://api.protocolink.com".to_string(),
            api_key: None,
            timeout: 30,
            retries: 3,
            max_requests_per_minute: 60,
            max_concurrent_requests: 10,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteRequest {
    pub chain_id: u64,
    pub token_in: String,
    pub token_out: String,
    pub amount: String,
    pub slippage: Option<f64>,
    pub recipient: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteResponse {
    pub quote_id: String,
    pub amount_in: String,
    pub amount_out: String,
    pub path: Vec<String>,
    pub gas_estimate: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildRequest {
    pub quote_id: String,
    pub sender: String,
    pub recipient: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildResponse {
    pub transaction: String,
    pub gas_limit: String,
    pub gas_price: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_config_default() {
        let config = ApiConfig::default();
        assert_eq!(config.base_url, "https://api.protocolink.com");
        assert_eq!(config.timeout, 30);
        assert_eq!(config.retries, 3);
        assert_eq!(config.max_requests_per_minute, 60);
        assert_eq!(config.max_concurrent_requests, 10);
    }

    #[test]
    fn test_quote_request_serialization() {
        let request = QuoteRequest {
            chain_id: 1,
            token_in: "0xEeeeeEeeeEeEeeEeEeEeeEEEeeeeEeeeeeeeEEeE".to_string(),
            token_out: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            amount: "1000000000000000000".to_string(),
            slippage: Some(0.5),
            recipient: None,
        };

        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: QuoteRequest = serde_json::from_str(&serialized).unwrap();

        assert_eq!(deserialized.chain_id, 1);
        assert_eq!(deserialized.token_in, "0xEeeeeEeeeEeEeeEeEeEeeEEEeeeeEeeeeeeeEEeE");
        assert_eq!(deserialized.token_out, "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48");
        assert_eq!(deserialized.amount, "1000000000000000000");
    }

    #[test]
    fn test_build_request_serialization() {
        let request = BuildRequest {
            quote_id: "test-quote-id".to_string(),
            sender: "0x1234567890123456789012345678901234567890".to_string(),
            recipient: Some("0x0987654321098765432109876543210987654321".to_string()),
        };

        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: BuildRequest = serde_json::from_str(&serialized).unwrap();

        assert_eq!(deserialized.quote_id, "test-quote-id");
        assert_eq!(deserialized.sender, "0x1234567890123456789012345678901234567890");
        assert_eq!(deserialized.recipient.unwrap(), "0x0987654321098765432109876543210987654321");
    }

    #[tokio::test]
    async fn test_client_creation() {
        let client = ProtocolinkClient::with_default_config();
        assert!(client.config.api_key.is_none());
        assert_eq!(client.config.base_url, "https://api.protocolink.com");
    }
}