use serde::{Deserialize, Serialize};
use strum_macros::EnumString;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum WrapMode {
    None = 0,
    WrapBefore = 1,
    UnwrapAfter = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum TradeType {
    ExactIn,
    ExactOut,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalOptions {
    pub account: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Logic {
    pub to: String,
    pub data: Vec<u8>,
    pub inputs: Vec<Input>,
    pub wrap_mode: WrapMode,
    pub approve_to: Option<String>,
    pub callback: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fee {
    pub token: String,
    pub amount: String,
    pub metadata: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Input {
    pub token: String,
    pub balance_bps: u64,
    pub amount_or_offset: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogicBatch {
    pub logics: Vec<Logic>,
    pub fees: Vec<Fee>,
    pub referrals: Vec<String>,
    pub deadline: String,
}
