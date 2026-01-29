use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartAccountConfig {
    pub factory_address: String,
    pub entry_point_address: String,
    pub gas_limit: u64,
    pub gas_price: String,
    pub chain_id: u64,
    pub rpc_url: String,
}

impl Default for SmartAccountConfig {
    fn default() -> Self {
        Self {
            factory_address: "0x...".to_string(),
            entry_point_address: "0x...".to_string(),
            gas_limit: 1000000,
            gas_price: "1000000000".to_string(),
            chain_id: 1,
            rpc_url: "https://mainnet.infura.io/v3/".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployConfig {
    pub salt: String,
    pub initial_guardians: Vec<String>,
    pub initial_threshold: u64,
    pub initial_modules: Vec<String>,
}

impl Default for DeployConfig {
    fn default() -> Self {
        Self {
            salt: "0x0".to_string(),
            initial_guardians: vec![],
            initial_threshold: 1,
            initial_modules: vec![],
        }
    }
}
