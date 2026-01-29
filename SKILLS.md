# Protocolink Rust SDK - Skills System

This document describes the specialized skills available for Protocolink Rust SDK agents.

## Available Skills

### 1. Token Management Skill
**Domain:** Token and cryptocurrency management
**Capabilities:**
- Token address validation
- Unit conversion (wei ↔ ether)
- Token metadata management
- Network compatibility verification

**Use Cases:**
- Token validation before transactions
- Value conversion for different networks
- Supported token list management

### 2. Network Configuration Skill
**Domain:** Blockchain network configuration and management
**Capabilities:**
- RPC endpoint configuration
- Chain ID validation
- Network configuration management
- Test network detection

**Use Cases:**
- Network connection configuration
- Token and network compatibility validation
- Multiple network simultaneous management

### 3. API Communication Skill
**Domain:** External API communication
**Capabilities:**
- HTTP request management
- Authentication handling
- Automatic failure retry
- JSON response parsing

**Use Cases:**
- Protocolink API integration
- Communication with other DeFi services
- Rate limiting management

### 4. Smart Contract Skill
**Domain:** Smart contract interaction
**Capabilities:**
- Calldata generation
- Gas fee estimation
- Transaction validation
- ABI interaction

**Use Cases:**
- Complex transaction construction
- Gas fee optimization
- Contract validation before execution

### 5. Risk Assessment Skill
**Domain:** DeFi operation risk assessment
**Capabilities:**
- Slippage analysis
- Impermanent loss calculation
- Liquidity evaluation
- Security risk detection

**Use Cases:**
- Swap analysis before execution
- Liquidity pool position evaluation
- Potential attack detection

### 6. Gas Optimization Skill
**Domain:** Transaction cost optimization
**Capabilities:**
- Gas fee estimation
- Batch transaction optimization
- Transaction priority management
- Cost-benefit analysis

**Use Cases:**
- Cost reduction in frequent operations
- Complex transaction optimization
- Gas fee management across different networks

### 7. Data Validation Skill
**Domain:** Data validation and sanitization
**Capabilities:**
- Data format validation
- Input sanitization
- Consistency verification
- Anomaly detection

**Use Cases:**
- User input validation
- Data verification before processing
- Fraud attempt detection

### 8. Error Handling Skill
**Domain:** Error management and recovery
**Capabilities:**
- Error type classification
- Retry strategies
- Logging and monitoring
- Graceful recovery

**Use Cases:**
- Network failure management
- Failed transaction recovery
- System health monitoring

## Skill Implementation

### Skill Structure
```rust
pub trait Skill: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn can_handle(&self, task: &SkillTask) -> bool;
    async fn execute(&self, task: SkillTask) -> SkillResult;
}
```

### Skill Tasks
```rust
pub enum SkillTask {
    ValidateTokenAddress(ValidateTokenAddressTask),
    CalculateGasFee(CalculateGasFeeTask),
    AssessRisk(AssessRiskTask),
    OptimizeTransaction(OptimizeTransactionTask),
}
```

### Skill Registration
```rust
pub struct SkillRegistry {
    skills: HashMap<String, Box<dyn Skill>>,
}

impl SkillRegistry {
    pub fn register_skill(&mut self, skill: Box<dyn Skill>) {
        self.skills.insert(skill.name().to_string(), skill);
    }
    
    pub fn get_skill(&self, skill_name: &str) -> Option<&dyn Skill> {
        self.skills.get(skill_name).map(|s| s.as_ref())
    }
}
```

## Skill Usage

### Assigning Skills to Agents
```rust
let mut agent = CoreAgent::new();
agent.add_skill(Box::new(TokenManagementSkill::new()));
agent.add_skill(Box::new(DataValidationSkill::new()));
```

### Skill Execution
```rust
let task = SkillTask::ValidateTokenAddress(ValidateTokenAddressTask {
    address: "0x...",
    chain_id: 1,
});

let result = agent.execute_skill(task).await;
```

### Multiple Skill Coordination
```rust
let coordinator = SkillCoordinator::new()
    .with_skill("token_management")
    .with_skill("risk_assessment");

let result = coordinator.execute_complex_task(task).await;
```

## Configuration

### Per-Skill Configuration
```rust
let token_skill_config = TokenManagementSkillConfig {
    supported_tokens: vec!["ETH", "USDC", "DAI"],
    validation_strictness: ValidationStrictness::High,
};
```

### Global Configuration
```rust
let skill_config = SkillConfig {
    enable_logging: true,
    max_retries: 3,
    timeout_seconds: 30,
};
```

## Monitoring

### Per-Skill Metrics
- Average execution time
- Success rate
- Most common error types
- Resource utilization

### Detailed Logs
- Each skill's inputs and outputs
- Execution time
- Errors and exceptions
- Performance metrics

## Extensibility

New skills can be added by implementing the `Skill` trait and registering with the system.