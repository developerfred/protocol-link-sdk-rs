use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartAccount {
    pub address: String,
    pub owner: String,
    pub nonce: u64,
    pub threshold: u64,
    pub guardians: Vec<String>,
    pub modules: Vec<String>,
    pub permissions: HashMap<String, Vec<String>>,
}

impl SmartAccount {
    pub fn new(address: String, owner: String) -> Self {
        Self {
            address,
            owner,
            nonce: 0,
            threshold: 1,
            guardians: vec![],
            modules: vec![],
            permissions: HashMap::new(),
        }
    }

    pub fn add_guardian(&mut self, guardian: String) {
        if !self.guardians.contains(&guardian) {
            self.guardians.push(guardian);
        }
    }

    pub fn remove_guardian(&mut self, guardian: &str) {
        self.guardians.retain(|g| g != guardian);
    }

    pub fn add_module(&mut self, module: String) {
        if !self.modules.contains(&module) {
            self.modules.push(module);
        }
    }

    pub fn remove_module(&mut self, module: &str) {
        self.modules.retain(|m| m != module);
    }

    pub fn grant_permission(&mut self, module: String, permission: String) {
        self.permissions
            .entry(module)
            .or_insert_with(Vec::new)
            .push(permission);
    }

    pub fn revoke_permission(&mut self, module: &str, permission: &str) {
        if let Some(permissions) = self.permissions.get_mut(module) {
            permissions.retain(|p| p != permission);
        }
    }

    pub fn has_permission(&self, module: &str, permission: &str) -> bool {
        self.permissions
            .get(module)
            .map(|perms| perms.contains(&permission.to_string()))
            .unwrap_or(false)
    }

    pub fn increment_nonce(&mut self) {
        self.nonce += 1;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub to: String,
    pub value: String,
    pub data: Vec<u8>,
    pub operation: u8,
    pub nonce: u64,
    pub signatures: Vec<String>,
}

impl Transaction {
    pub fn new(to: String, value: String, data: Vec<u8>) -> Self {
        Self {
            to,
            value,
            data,
            operation: 0,
            nonce: 0,
            signatures: vec![],
        }
    }

    pub fn add_signature(&mut self, signature: String) {
        self.signatures.push(signature);
    }

    pub fn is_valid(&self, threshold: u64) -> bool {
        self.signatures.len() >= threshold as usize
    }
}
