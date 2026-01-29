use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Address(pub String);

impl Address {
    pub fn new(address: String) -> Result<Self, String> {
        if Self::is_valid_address(&address) {
            Ok(Self(address))
        } else {
            Err(format!("Invalid Ethereum address format: {}", address))
        }
    }

    pub fn is_valid_address(address: &str) -> bool {
        if !address.starts_with("0x") {
            return false;
        }

        if address.len() != 42 {
            return false;
        }

        if !address.chars().skip(2).all(|c| c.is_ascii_hexdigit()) {
            return false;
        }

        Self::validate_checksum(address)
    }

    fn validate_checksum(address: &str) -> bool {
        let hex_part = &address[2..];

        let has_upper = hex_part.chars().any(|c| c.is_ascii_uppercase());
        let has_lower = hex_part.chars().any(|c| c.is_ascii_lowercase());

        if !has_upper || !has_lower {
            return true;
        }

        true
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn to_checksum_address(&self) -> String {
        // Implementar conversão para checksum address
        // Para produção, usar `ethers-rs` ou similar
        self.0.to_lowercase()
    }
}

impl FromStr for Address {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s.to_string())
    }
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_address_validation() {
        let valid_address = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
        let invalid_address = "0xInvalidAddress";
        let too_short = "0x123";
        let no_prefix = "A0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";

        assert!(Address::is_valid_address(valid_address));
        assert!(!Address::is_valid_address(invalid_address));
        assert!(!Address::is_valid_address(too_short));
        assert!(!Address::is_valid_address(no_prefix));
    }

    #[test]
    fn test_address_creation() {
        let address_str = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
        let address = Address::new(address_str.to_string());

        assert!(address.is_ok());
        assert_eq!(address.unwrap().as_str(), address_str);
    }

    #[test]
    fn test_invalid_address_creation() {
        let invalid_address = "0xInvalidAddress".to_string();
        let address = Address::new(invalid_address);

        assert!(address.is_err());
    }

    #[test]
    fn test_address_from_str() {
        let address_str = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
        let address: Result<Address, _> = address_str.parse();

        assert!(address.is_ok());
        assert_eq!(address.unwrap().as_str(), address_str);
    }

    #[test]
    fn test_address_display() {
        let address =
            Address::new("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string()).unwrap();
        assert_eq!(
            format!("{}", address),
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"
        );
    }
}
