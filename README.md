# Protocolink Rust SDK

A Rust implementation of the Protocolink SDK for building DeFi applications.

## Overview

The Protocolink Rust SDK enables developers to build DeFi applications that interact with the Protocolink API without directly handling HTTP requests and responses. The SDK supports a wide range of use cases, including token swaps, flash loans, and supply/borrow actions across multiple blockchain networks.

## Features

- **Modular Architecture**: Independent modules for different functionalities
- **Strong Typing**: Robust type system to prevent errors
- **Async/Await**: Asynchronous operations for high performance
- **Specialized Agents**: Agent system for specific tasks
- **Specialized Skills**: Modular skills for different domains

## Modules

### Core
Fundamental types, constants, and base interfaces.

### Common
Token management, networks, addresses, and amounts.

### API
HTTP client for communication with the Protocolink API.

### Lending
Lending protocols and position management.

### Smart Accounts
Integrated smart account management.

### Test Helpers
Utilities for testing and development.

## Installation

Add the dependencies to your `Cargo.toml`:

```toml
[dependencies]
protocolink-core = { path = "protocolink-core" }
protocolink-common = { path = "protocolink-common" }
protocolink-api = { path = "protocolink-api" }
protocolink-lending = { path = "protocolink-lending" }
protocolink-smart-accounts = { path = "protocolink-smart-accounts" }
```

## Basic Usage

### Get Quote for Swap

```rust
use protocolink_api::{ProtocolinkClient, ProtocolinkApi, QuoteRequest};

#[tokio::main]
async fn main() {
    let client = ProtocolinkClient::with_default_config();
    
    let request = QuoteRequest {
        chain_id: 1,
        token_in: "0xEeeeeEeeeEeEeeEeEeEeeEEEeeeeEeeeeeeeEEeE".to_string(),
        token_out: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        amount: "1000000000000000000".to_string(),
        slippage: Some(0.5),
        recipient: None,
    };
    
    match client.get_quote(request).await {
        Ok(quote) => {
            println!("Quote ID: {}", quote.quote_id);
            println!("Amount In: {}", quote.amount_in);
            println!("Amount Out: {}", quote.amount_out);
        }
        Err(e) => println!("Error: {}", e),
    }
}
```

### Validate Token Address

```rust
use protocolink_common::{Address, Token};

fn validate_token() {
    let address = Address::new("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string());
    
    match address {
        Ok(addr) => {
            let token = Token::new(
                addr.as_str().to_string(),
                "USDC".to_string(),
                "USD Coin".to_string(),
                6,
                1,
            );
            println!("Valid token: {} ({})", token.symbol, token.name);
        }
        Err(e) => println!("Invalid address: {}", e),
    }
}
```

## Agent System

The SDK includes a system of specialized agents that can be combined for complex tasks:

### Available Agents

- **Core Agent**: Fundamentals and basic types
- **Common Data Agent**: Token and network management
- **API Client Agent**: API communication
- **Lending Protocol Agent**: Lending protocols
- **Smart Account Agent**: Smart accounts
- **Testing Agent**: Quality and testing

### Agent Coordination Example

```rust
use protocolink_agents::{AgentCoordinator, AgentTask};

#[tokio::main]
async fn main() {
    let coordinator = AgentCoordinator::new()
        .with_core_agent()
        .with_api_agent()
        .with_lending_agent();
    
    let task = AgentTask::ComplexDeFiOperation {
        chain_id: 1,
        token_in: "ETH",
        token_out: "USDC",
        amount: "1.0",
    };
    
    let result = coordinator.execute_complex_task(task).await;
    
    match result {
        Ok(outcome) => println!("Operation completed: {:?}", outcome),
        Err(e) => println!("Operation error: {}", e),
    }
}
```

## Skill System

Each agent can be equipped with specialized skills:

### Available Skills

- **Token Management**: Token handling
- **Network Configuration**: Network setup
- **API Communication**: HTTP communication
- **Smart Contract**: Contract interaction
- **Risk Assessment**: Risk evaluation
- **Gas Optimization**: Cost optimization

### Skill Usage Example

```rust
use protocolink_skills::{SkillRegistry, SkillTask};

async fn execute_with_skills() {
    let mut registry = SkillRegistry::new();
    registry.register_token_management_skill();
    registry.register_risk_assessment_skill();
    
    let task = SkillTask::ValidateSwap {
        token_in: "ETH",
        token_out: "USDC",
        amount: "1.0",
        chain_id: 1,
    };
    
    let result = registry.execute_task(task).await;
    
    match result {
        Ok(validation) => {
            println!("Valid swap: {}", validation.is_valid);
            println!("Estimated risk: {}", validation.risk_level);
        }
        Err(e) => println!("Validation error: {}", e),
    }
}
```

## Configuration

### Environment Variables

```bash
export PROTOCOLINK_API_KEY=your_api_key
export PROTOCOLINK_BASE_URL=https://api.protocolink.com
export PROTOCOLINK_TIMEOUT=30
```

### Programmatic Configuration

```rust
use protocolink_api::ApiConfig;

let config = ApiConfig {
    base_url: "https://api.protocolink.com".to_string(),
    api_key: Some("your_api_key".to_string()),
    timeout: 30,
    retries: 3,
};

let client = ProtocolinkClient::new(config);
```

## Testing

The SDK includes testing utilities:

```rust
#[cfg(test)]
mod tests {
    use protocolink_test_helpers::TestFixtures;
    use protocolink_api::ProtocolinkClient;
    
    #[tokio::test]
    async fn test_quote_swap() {
        let fixtures = TestFixtures::new();
        let client = ProtocolinkClient::with_default_config();
        
        let request = fixtures.create_swap_request();
        let result = client.get_quote(request).await;
        
        assert!(result.is_ok());
    }
}
```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Commit your changes
4. Push to the branch
5. Open a Pull Request

## License

MIT License - see the LICENSE file for details.

## Support

- Documentation: [docs.protocolink.com](https://docs.protocolink.com)
- Issues: [GitHub Issues](https://github.com/developerfred/protocol-link-sdk-rs/issues)
- Discussions: [GitHub Discussions](https://github.com/developerfred/protocol-link-sdk-rs/discussions)