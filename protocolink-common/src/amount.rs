use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

const MAX_DECIMAL_PRECISION: u32 = 18;
const MAX_VALUE: &str = "79228162514264337593543950335"; // Decimal::MAX as string

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Amount(Decimal);

impl Amount {
    pub fn new(value: Decimal) -> Result<Self, String> {
        if value.scale() > MAX_DECIMAL_PRECISION {
            return Err(format!(
                "Decimal precision exceeds maximum allowed: {} > {}",
                value.scale(),
                MAX_DECIMAL_PRECISION
            ));
        }

        if value.is_nan() || value.is_infinite() {
            return Err("Amount cannot be NaN or infinite".to_string());
        }

        let max_value = Decimal::from_str(MAX_VALUE).unwrap();
        if value > max_value {
            return Err(format!(
                "Amount exceeds maximum allowed value: {} > {}",
                value, max_value
            ));
        }

        Ok(Self(value))
    }

    pub fn from_string(value: &str) -> Result<Self, String> {
        if value.is_empty() {
            return Err("Amount string cannot be empty".to_string());
        }

        if value.len() > 100 {
            return Err("Amount string too long".to_string());
        }

        if !value
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '+')
        {
            return Err("Amount string contains invalid characters".to_string());
        }

        match Decimal::from_str(value) {
            Ok(decimal) => Self::new(decimal),
            Err(e) => Err(format!("Failed to parse amount: {}", e)),
        }
    }

    pub fn zero() -> Self {
        Self(Decimal::ZERO)
    }

    pub fn one() -> Self {
        Self(Decimal::ONE)
    }

    pub fn value(&self) -> &Decimal {
        &self.0
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    pub fn is_positive(&self) -> bool {
        self.0.is_sign_positive() && !self.0.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.0.is_sign_negative()
    }

    pub fn safe_add(&self, other: &Self) -> Result<Self, String> {
        let result = self.0 + other.0;
        Self::new(result)
    }

    pub fn safe_sub(&self, other: &Self) -> Result<Self, String> {
        let result = self.0 - other.0;
        Self::new(result)
    }

    pub fn safe_mul(&self, other: &Self) -> Result<Self, String> {
        let result = self.0 * other.0;
        Self::new(result)
    }

    pub fn safe_div(&self, other: &Self) -> Result<Self, String> {
        if other.is_zero() {
            return Err("Division by zero".to_string());
        }
        let result = self.0 / other.0;
        Self::new(result)
    }
}

impl std::ops::Add for Amount {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl std::ops::Sub for Amount {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl std::ops::Mul for Amount {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0)
    }
}

impl std::ops::Div for Amount {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Self(self.0 / rhs.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_amount_validation() {
        // Valid amount
        let amount = Amount::new(Decimal::from(1000));
        assert!(amount.is_ok());

        // Invalid: precision too high
        let high_precision = Decimal::new(1000, 20); // 20 decimal places
        let amount = Amount::new(high_precision);
        assert!(amount.is_err());

        // Invalid: NaN
        let nan_amount = Decimal::from_str("NaN").unwrap();
        let amount = Amount::new(nan_amount);
        assert!(amount.is_err());

        // Invalid: too large
        let huge_amount = Decimal::from_str("100000000000000000000000000000000").unwrap();
        let amount = Amount::new(huge_amount);
        assert!(amount.is_err());
    }

    #[test]
    fn test_amount_from_string() {
        // Valid string
        let amount = Amount::from_string("1000.50");
        assert!(amount.is_ok());

        // Invalid: empty string
        let amount = Amount::from_string("");
        assert!(amount.is_err());

        // Invalid: too long
        let long_string = "1".repeat(101);
        let amount = Amount::from_string(&long_string);
        assert!(amount.is_err());

        // Invalid: contains letters
        let amount = Amount::from_string("100abc");
        assert!(amount.is_err());
    }

    #[test]
    fn test_safe_operations() {
        let amount1 = Amount::new(Decimal::from(1000)).unwrap();
        let amount2 = Amount::new(Decimal::from(500)).unwrap();

        // Safe addition
        let result = amount1.safe_add(&amount2);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().value(), &Decimal::from(1500));

        // Safe subtraction
        let result = amount1.safe_sub(&amount2);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().value(), &Decimal::from(500));

        // Safe multiplication
        let result = amount1.safe_mul(&amount2);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().value(), &Decimal::from(500000));

        // Safe division
        let result = amount1.safe_div(&amount2);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().value(), &Decimal::from(2));

        // Division by zero
        let zero_amount = Amount::zero();
        let result = amount1.safe_div(&zero_amount);
        assert!(result.is_err());
    }

    #[test]
    fn test_amount_operations() {
        let amount1 = Amount::new(Decimal::from(1000)).unwrap();
        let amount2 = Amount::new(Decimal::from(500)).unwrap();

        // Addition
        let result = amount1.clone() + amount2.clone();
        assert_eq!(result.value(), &Decimal::from(1500));

        // Subtraction
        let result = amount1.clone() - amount2.clone();
        assert_eq!(result.value(), &Decimal::from(500));

        // Multiplication
        let result = amount1.clone() * amount2.clone();
        assert_eq!(result.value(), &Decimal::from(500000));

        // Division
        let result = amount1 / amount2;
        assert_eq!(result.value(), &Decimal::from(2));
    }

    #[test]
    fn test_amount_properties() {
        let zero = Amount::zero();
        let positive = Amount::new(Decimal::from(1000)).unwrap();
        let negative = Amount::new(Decimal::from(-1000)).unwrap();

        assert!(zero.is_zero());
        assert!(!zero.is_positive());
        assert!(!zero.is_negative());

        assert!(positive.is_positive());
        assert!(!positive.is_zero());
        assert!(!positive.is_negative());

        assert!(negative.is_negative());
        assert!(!negative.is_zero());
        assert!(!negative.is_positive());
    }
}

impl std::fmt::Display for Amount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
