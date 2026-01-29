#![cfg(test)]

use super::*;

#[test]
fn test_address_security() {
    // Valid addresses
    assert!(Address::is_valid_address(
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"
    ));
    assert!(Address::is_valid_address(
        "0x6B175474E89094C44Da98b954EedeAC495271d0F"
    ));

    // Invalid addresses
    assert!(!Address::is_valid_address(""));
    assert!(!Address::is_valid_address("0x"));
    assert!(!Address::is_valid_address("0x123"));
    assert!(!Address::is_valid_address("0xInvalidAddress"));
    assert!(!Address::is_valid_address(
        "A0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"
    ));
    assert!(!Address::is_valid_address(
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48!"
    ));

    // Address creation validation
    assert!(Address::new("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string()).is_ok());
    assert!(Address::new("invalid".to_string()).is_err());
}

#[test]
fn test_token_security() {
    // Valid token
    let valid_token = Token::new(
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        "USDC".to_string(),
        "USD Coin".to_string(),
        6,
        1,
    );
    assert!(valid_token.is_ok());

    // Invalid: empty symbol
    let invalid_token = Token::new(
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        "".to_string(),
        "USD Coin".to_string(),
        6,
        1,
    );
    assert!(invalid_token.is_err());

    // Invalid: symbol too long
    let invalid_token = Token::new(
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        "A".repeat(21),
        "USD Coin".to_string(),
        6,
        1,
    );
    assert!(invalid_token.is_err());

    // Invalid: invalid symbol characters
    let invalid_token = Token::new(
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        "US-DC".to_string(),
        "USD Coin".to_string(),
        6,
        1,
    );
    assert!(invalid_token.is_err());

    // Invalid: decimals too high
    let invalid_token = Token::new(
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        "USDC".to_string(),
        "USD Coin".to_string(),
        31,
        1,
    );
    assert!(invalid_token.is_err());

    // Invalid: zero chain ID
    let invalid_token = Token::new(
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        "USDC".to_string(),
        "USD Coin".to_string(),
        6,
        0,
    );
    assert!(invalid_token.is_err());
}

#[test]
fn test_amount_security() {
    // Valid amounts
    assert!(Amount::new(Decimal::from(1000)).is_ok());
    assert!(Amount::from_string("1000.50").is_ok());

    // Invalid: empty string
    assert!(Amount::from_string("").is_err());

    // Invalid: too long
    let long_string = "1".repeat(101);
    assert!(Amount::from_string(&long_string).is_err());

    // Invalid: contains letters
    assert!(Amount::from_string("100abc").is_err());

    // Invalid: precision too high
    let high_precision = Decimal::new(1000, 20);
    assert!(Amount::new(high_precision).is_err());

    // Safe operations
    let amount1 = Amount::new(Decimal::from(1000)).unwrap();
    let amount2 = Amount::new(Decimal::from(500)).unwrap();

    assert!(amount1.safe_add(&amount2).is_ok());
    assert!(amount1.safe_sub(&amount2).is_ok());
    assert!(amount1.safe_mul(&amount2).is_ok());
    assert!(amount1.safe_div(&amount2).is_ok());

    // Division by zero
    let zero_amount = Amount::zero();
    assert!(amount1.safe_div(&zero_amount).is_err());
}

#[test]
fn test_token_amounts_security() {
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
    assert_eq!(token_amounts.total_value(), Decimal::from(1500));

    // Test duplicate address handling
    let token_amount3 = TokenAmount::new(token1.clone(), Decimal::from(2000));
    token_amounts.add(token_amount3);

    assert_eq!(token_amounts.amounts.len(), 2);
    assert!(token_amounts
        .get("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48")
        .is_some());
}

#[test]
fn test_edge_cases() {
    // Very small amounts
    assert!(Amount::new(Decimal::from_str("0.000000000000000001").unwrap()).is_ok());

    // Very large amounts
    let large_amount = Decimal::from_str("99999999999999999999999999999999999999").unwrap();
    assert!(Amount::new(large_amount).is_err());

    // Special characters in token names
    let token = Token::new(
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        "USDC".to_string(),
        "USD Coin (USDC)".to_string(),
        6,
        1,
    );
    assert!(token.is_ok());

    // Unicode in token names
    let token = Token::new(
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        "USDC".to_string(),
        "USD Coin 💰".to_string(),
        6,
        1,
    );
    assert!(token.is_ok());
}
