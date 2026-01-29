use crate::address::Address;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Token {
    pub address: Address,
    pub symbol: String,
    pub name: String,
    pub decimals: u8,
    pub chain_id: u64,
}

impl Token {
    pub fn new(
        address: String,
        symbol: String,
        name: String,
        decimals: u8,
        chain_id: u64,
    ) -> Result<Self, String> {
        // Validate address
        let address = Address::new(address)?;

        // Validate symbol
        if symbol.is_empty() {
            return Err("Token symbol cannot be empty".to_string());
        }
        if symbol.len() > 20 {
            return Err("Token symbol cannot exceed 20 characters".to_string());
        }
        if !symbol.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err("Token symbol can only contain alphanumeric characters".to_string());
        }

        // Validate name
        if name.is_empty() {
            return Err("Token name cannot be empty".to_string());
        }
        if name.len() > 100 {
            return Err("Token name cannot exceed 100 characters".to_string());
        }

        // Validate decimals
        if decimals > 30 {
            return Err("Token decimals cannot exceed 30".to_string());
        }

        // Validate chain_id
        if chain_id == 0 {
            return Err("Chain ID cannot be zero".to_string());
        }

        Ok(Self {
            address,
            symbol,
            name,
            decimals,
            chain_id,
        })
    }

    pub fn get_address(&self) -> &str {
        self.address.as_str()
    }

    pub fn format_amount(&self, amount: Decimal) -> String {
        let divisor = Decimal::from(10u64.pow(self.decimals as u32));
        let formatted = amount / divisor;
        format!("{}", formatted)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TokenAmount {
    pub token: Token,
    pub amount: Decimal,
}

impl TokenAmount {
    pub fn new(token: Token, amount: Decimal) -> Self {
        Self { token, amount }
    }

    pub fn format(&self) -> String {
        format!(
            "{} {}",
            self.token.format_amount(self.amount),
            self.token.symbol
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TokenAmounts {
    pub amounts: HashMap<String, TokenAmount>,
}

impl TokenAmounts {
    pub fn new() -> Self {
        Self {
            amounts: HashMap::new(),
        }
    }

    pub fn add(&mut self, token_amount: TokenAmount) {
        self.amounts
            .insert(token_amount.token.get_address().to_string(), token_amount);
    }

    pub fn get(&self, address: &str) -> Option<&TokenAmount> {
        self.amounts.get(address)
    }

    pub fn total_value(&self) -> Decimal {
        self.amounts.values().map(|ta| ta.amount).sum()
    }
}

impl Default for TokenAmounts {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_creation() {
        let token = Token::new(
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            "USDC".to_string(),
            "USD Coin".to_string(),
            6,
            1,
        );

        assert!(token.is_ok());
        let token = token.unwrap();
        assert_eq!(token.symbol, "USDC");
        assert_eq!(token.name, "USD Coin");
        assert_eq!(token.decimals, 6);
        assert_eq!(token.chain_id, 1);
    }

    #[test]
    fn test_token_validation_errors() {
        // Invalid address
        let result = Token::new(
            "invalid_address".to_string(),
            "USDC".to_string(),
            "USD Coin".to_string(),
            6,
            1,
        );
        assert!(result.is_err());

        // Empty symbol
        let result = Token::new(
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            "".to_string(),
            "USD Coin".to_string(),
            6,
            1,
        );
        assert!(result.is_err());

        // Symbol too long
        let result = Token::new(
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            "A".repeat(21),
            "USD Coin".to_string(),
            6,
            1,
        );
        assert!(result.is_err());

        // Invalid symbol characters
        let result = Token::new(
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            "US-DC".to_string(),
            "USD Coin".to_string(),
            6,
            1,
        );
        assert!(result.is_err());

        // Decimals too high
        let result = Token::new(
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            "USDC".to_string(),
            "USD Coin".to_string(),
            31,
            1,
        );
        assert!(result.is_err());

        // Zero chain ID
        let result = Token::new(
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            "USDC".to_string(),
            "USD Coin".to_string(),
            6,
            0,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_token_amount_creation() {
        let token = Token::new(
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            "USDC".to_string(),
            "USD Coin".to_string(),
            6,
            1,
        )
        .unwrap();

        let amount = Decimal::from(1000);
        let token_amount = TokenAmount::new(token, amount);

        assert_eq!(token_amount.amount, Decimal::from(1000));
    }

    #[test]
    fn test_token_amount_formatting() {
        let token = Token::new(
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            "USDC".to_string(),
            "USD Coin".to_string(),
            6,
            1,
        )
        .unwrap();

        let amount = Decimal::from(1000000); // 1 USDC
        let token_amount = TokenAmount::new(token.clone(), amount);

        assert_eq!(token_amount.format(), "1 USDC");

        // Test token formatting
        assert_eq!(token.format_amount(Decimal::from(1000000)), "1");
        assert_eq!(token.format_amount(Decimal::from(500000)), "0.5");
    }

    #[test]
    fn test_token_amounts_operations() {
        let token1 = Token::new(
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            "USDC".to_string(),
            "USD Coin".to_string(),
            6,
            1,
        )
        .unwrap();

        let token2 = Token::new(
            "0x6B175474E89094C44Da98b954EedeAC495271d0F".to_string(),
            "DAI".to_string(),
            "Dai Stablecoin".to_string(),
            18,
            1,
        )
        .unwrap();

        let mut token_amounts = TokenAmounts::new();

        let amount1 = Decimal::from(1000);
        let token_amount1 = TokenAmount::new(token1.clone(), amount1);

        let amount2 = Decimal::from(500);
        let token_amount2 = TokenAmount::new(token2.clone(), amount2);

        token_amounts.add(token_amount1);
        token_amounts.add(token_amount2);

        assert_eq!(token_amounts.amounts.len(), 2);
        assert!(token_amounts
            .get("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48")
            .is_some());
        assert!(token_amounts
            .get("0x6B175474E89094C44Da98b954EedeAC495271d0F")
            .is_some());

        assert_eq!(token_amounts.total_value(), Decimal::from(1500));
    }
}
