use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::{LendingQuote, LendingPosition, LendingPortfolio, LendingAction, LendingProtocol};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LendingAdapter {
    pub protocol: LendingProtocol,
    pub supported_actions: Vec<LendingAction>,
}

impl LendingAdapter {
    pub fn new(protocol: LendingProtocol) -> Self {
        Self {
            protocol,
            supported_actions: vec![
                LendingAction::Supply,
                LendingAction::Withdraw,
                LendingAction::Borrow,
                LendingAction::Repay,
            ],
        }
    }

    pub fn supports_action(&self, action: &LendingAction) -> bool {
        self.supported_actions.contains(action)
    }

    pub fn supports_token(&self, token: &str) -> bool {
        self.protocol.supported_tokens.contains(&token.to_string())
    }
}

#[async_trait]
pub trait LendingAdapterTrait: Send + Sync {
    async fn get_quote(
        &self,
        action: LendingAction,
        token: &str,
        amount: &str,
    ) -> Result<LendingQuote, String>;

    async fn get_positions(
        &self,
        account: &str,
    ) -> Result<Vec<LendingPosition>, String>;

    async fn get_portfolio(
        &self,
        account: &str,
    ) -> Result<LendingPortfolio, String>;

    async fn execute_action(
        &self,
        action: LendingAction,
        token: &str,
        amount: &str,
        account: &str,
    ) -> Result<String, String>;
}

pub struct DefaultLendingAdapter {
    adapter: LendingAdapter,
}

impl DefaultLendingAdapter {
    pub fn new(protocol: LendingProtocol) -> Self {
        Self {
            adapter: LendingAdapter::new(protocol),
        }
    }
}

#[async_trait]
impl LendingAdapterTrait for DefaultLendingAdapter {
    async fn get_quote(
        &self,
        action: LendingAction,
        token: &str,
        amount: &str,
    ) -> Result<LendingQuote, String> {
        if !self.adapter.supports_action(&action) {
            return Err(format!("Action {:?} not supported", action));
        }

        if !self.adapter.supports_token(token) {
            return Err(format!("Token {} not supported", token));
        }

        Ok(LendingQuote {
            protocol: self.adapter.protocol.name.clone(),
            token: token.to_string(),
            action,
            amount: amount.to_string(),
            interest_rate: 0.05,
            apy: 5.0,
            gas_estimate: "100000".to_string(),
        })
    }

    async fn get_positions(
        &self,
        _account: &str,
    ) -> Result<Vec<LendingPosition>, String> {
        Ok(vec![])
    }

    async fn get_portfolio(
        &self,
        account: &str,
    ) -> Result<LendingPortfolio, String> {
        let positions = self.get_positions(account).await?;
        let mut portfolio = LendingPortfolio::new();

        for position in positions {
            portfolio.add_position(position.token.clone(), position);
        }

        Ok(portfolio)
    }

    async fn execute_action(
        &self,
        action: LendingAction,
        token: &str,
        amount: &str,
        _account: &str,
    ) -> Result<String, String> {
        if !self.adapter.supports_action(&action) {
            return Err(format!("Action {:?} not supported", action));
        }

        if !self.adapter.supports_token(token) {
            return Err(format!("Token {} not supported", token));
        }

        Ok(format!("Executed {:?} {} {}", action, amount, token))
    }
}