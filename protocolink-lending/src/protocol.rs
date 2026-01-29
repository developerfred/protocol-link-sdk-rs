use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LendingPosition {
    pub protocol: String,
    pub token: String,
    pub supplied_amount: String,
    pub borrowed_amount: String,
    pub collateral_factor: f64,
    pub health_factor: f64,
    pub liquidation_threshold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LendingQuote {
    pub protocol: String,
    pub token: String,
    pub action: LendingAction,
    pub amount: String,
    pub interest_rate: f64,
    pub apy: f64,
    pub gas_estimate: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LendingAction {
    Supply,
    Withdraw,
    Borrow,
    Repay,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LendingProtocol {
    pub name: String,
    pub version: String,
    pub chain_id: u64,
    pub supported_tokens: Vec<String>,
    pub max_borrow_limit: f64,
    pub liquidation_threshold: f64,
    pub interest_rate_model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LendingPortfolio {
    pub positions: HashMap<String, LendingPosition>,
    pub total_supplied: String,
    pub total_borrowed: String,
    pub net_worth: String,
    pub health_factor: f64,
}

impl LendingPortfolio {
    pub fn new() -> Self {
        Self {
            positions: HashMap::new(),
            total_supplied: "0".to_string(),
            total_borrowed: "0".to_string(),
            net_worth: "0".to_string(),
            health_factor: 0.0,
        }
    }

    pub fn add_position(&mut self, token: String, position: LendingPosition) {
        self.positions.insert(token, position);
        self.recalculate_totals();
    }

    pub fn remove_position(&mut self, token: &str) {
        self.positions.remove(token);
        self.recalculate_totals();
    }

    fn recalculate_totals(&mut self) {
        self.total_supplied = self
            .positions
            .values()
            .map(|p| p.supplied_amount.parse::<f64>().unwrap_or(0.0))
            .sum::<f64>()
            .to_string();

        self.total_borrowed = self
            .positions
            .values()
            .map(|p| p.borrowed_amount.parse::<f64>().unwrap_or(0.0))
            .sum::<f64>()
            .to_string();

        let supplied: f64 = self.total_supplied.parse().unwrap_or(0.0);
        let borrowed: f64 = self.total_borrowed.parse().unwrap_or(0.0);
        self.net_worth = (supplied - borrowed).to_string();

        self.health_factor = if borrowed > 0.0 {
            supplied / borrowed
        } else {
            f64::MAX
        };
    }
}

impl Default for LendingPortfolio {
    fn default() -> Self {
        Self::new()
    }
}
