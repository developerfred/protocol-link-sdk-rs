use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
pub struct NetworkConfig {
    pub chain_id: u64,
    pub name: String,
    pub symbol: String,
    pub rpc_url: String,
    pub block_explorer: String,
    pub is_testnet: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenConfig {
    pub address: String,
    pub symbol: String,
    pub name: String,
    pub decimals: u8,
    pub chain_id: u64,
    pub is_stablecoin: bool,
    pub is_wrapped_native: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProtocolConfig {
    pub name: String,
    pub version: String,
    pub supported_chains: Vec<u64>,
    pub supported_tokens: Vec<String>,
    pub max_swap_amount: String,
    pub fees: HashMap<String, u64>,
}
