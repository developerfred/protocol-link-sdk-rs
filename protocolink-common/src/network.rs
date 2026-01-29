use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Network {
    pub chain_id: u64,
    pub name: String,
    pub symbol: String,
    pub rpc_url: String,
    pub block_explorer: String,
    pub is_testnet: bool,
    pub native_token: Token,
}

impl Network {
    pub fn new(
        chain_id: u64,
        name: String,
        symbol: String,
        rpc_url: String,
        block_explorer: String,
        is_testnet: bool,
        native_token: Token,
    ) -> Self {
        Self {
            chain_id,
            name,
            symbol,
            rpc_url,
            block_explorer,
            is_testnet,
            native_token,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkRegistry {
    pub networks: HashMap<u64, Network>,
}

impl NetworkRegistry {
    pub fn new() -> Self {
        Self {
            networks: HashMap::new(),
        }
    }

    pub fn add_network(&mut self, network: Network) {
        self.networks.insert(network.chain_id, network);
    }

    pub fn get_network(&self, chain_id: u64) -> Option<&Network> {
        self.networks.get(&chain_id)
    }

    pub fn get_network_mut(&mut self, chain_id: u64) -> Option<&mut Network> {
        self.networks.get_mut(&chain_id)
    }
}

impl Default for NetworkRegistry {
    fn default() -> Self {
        Self::new()
    }
}
