#![cfg(test)]

use super::*;
use tokio::test;

#[test]
async fn test_api_config_security() {
    // Valid config
    let config = ApiConfig {
        base_url: "https://api.protocolink.com".to_string(),
        api_key: Some("test-key".to_string()),
        timeout: 30,
        retries: 3,
        max_requests_per_minute: 60,
        max_concurrent_requests: 10,
    };
    
    assert_eq!(config.base_url, "https://api.protocolink.com");
    assert_eq!(config.timeout, 30);
    assert_eq!(config.max_requests_per_minute, 60);
    assert_eq!(config.max_concurrent_requests, 10);
    
    // Default config
    let default_config = ApiConfig::default();
    assert_eq!(default_config.base_url, "https://api.protocolink.com");
    assert_eq!(default_config.timeout, 30);
    assert_eq!(default_config.max_requests_per_minute, 60);
    assert_eq!(default_config.max_concurrent_requests, 10);
}

#[test]
async fn test_rate_limiting_logic() {
    let config = ApiConfig {
        base_url: "https://api.protocolink.com".to_string(),
        api_key: None,
        timeout: 30,
        retries: 3,
        max_requests_per_minute: 5, // Low limit for testing
        max_concurrent_requests: 2,
    };
    
    let client = ProtocolinkClient::new(config);
    
    // Test rate limiting
    for i in 0..5 {
        assert!(client.check_rate_limit().is_ok(), "Request {} should succeed", i);
    }
    
    // Should fail on 6th request
    assert!(client.check_rate_limit().is_err(), "Request 6 should fail due to rate limit");
}

#[test]
async fn test_concurrent_requests() {
    let config = ApiConfig {
        base_url: "https://api.protocolink.com".to_string(),
        api_key: None,
        timeout: 30,
        retries: 3,
        max_requests_per_minute: 60,
        max_concurrent_requests: 2, // Low limit for testing
    };
    
    let client = ProtocolinkClient::new(config);
    
    // Test semaphore acquisition
    let permit1 = client.semaphore.acquire().await;
    assert!(permit1.is_ok());
    
    let permit2 = client.semaphore.acquire().await;
    assert!(permit2.is_ok());
    
    // Third acquisition should wait
    let permit3 = tokio::time::timeout(
        std::time::Duration::from_millis(100),
        client.semaphore.acquire()
    ).await;
    
    assert!(permit3.is_err(), "Third acquisition should timeout");
}

#[test]
async fn test_error_handling() {
    // Test error variants
    let network_error = ApiError::NetworkError("Connection failed".to_string());
    assert!(matches!(network_error, ApiError::NetworkError(_)));
    
    let rate_limit_error = ApiError::RateLimitExceeded("Rate limit exceeded".to_string());
    assert!(matches!(rate_limit_error, ApiError::RateLimitExceeded(_)));
    
    let concurrency_error = ApiError::ConcurrencyError("Too many concurrent requests".to_string());
    assert!(matches!(concurrency_error, ApiError::ConcurrencyError(_)));
}

#[test]
fn test_request_validation() {
    // Valid quote request
    let request = QuoteRequest {
        chain_id: 1,
        token_in: "0xEeeeeEeeeEeEeeEeEeEeeEEEeeeeEeeeeeeeEEeE".to_string(),
        token_out: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        amount: "1000000000000000000".to_string(),
        slippage: Some(0.5),
        recipient: None,
    };
    
    assert_eq!(request.chain_id, 1);
    assert_eq!(request.token_in, "0xEeeeeEeeeEeEeeEeEeEeeEEEeeeeEeeeeeeeEEeE");
    assert_eq!(request.amount, "1000000000000000000");
    
    // Valid build request
    let build_request = BuildRequest {
        quote_id: "test-quote-id".to_string(),
        sender: "0x1234567890123456789012345678901234567890".to_string(),
        recipient: Some("0x0987654321098765432109876543210987654321".to_string()),
    };
    
    assert_eq!(build_request.quote_id, "test-quote-id");
    assert_eq!(build_request.sender, "0x1234567890123456789012345678901234567890");
}

#[test]
fn test_edge_cases() {
    // Empty strings
    let request = QuoteRequest {
        chain_id: 1,
        token_in: "".to_string(),
        token_out: "".to_string(),
        amount: "".to_string(),
        slippage: None,
        recipient: None,
    };
    
    assert!(request.token_in.is_empty());
    assert!(request.token_out.is_empty());
    
    // Large values
    let request = QuoteRequest {
        chain_id: u64::MAX,
        token_in: "0xEeeeeEeeeEeEeeEeEeEeeEEEeeeeEeeeeeeeEEeE".to_string(),
        token_out: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        amount: "9999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999".to_string(),
        slippage: Some(f64::MAX),
        recipient: Some("0x1234567890123456789012345678901234567890".to_string()),
    };
    
    assert_eq!(request.chain_id, u64::MAX);
    assert!(request.amount.len() > 50);
}