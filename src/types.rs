use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositEvent {
    pub commitment: [u8; 32],
    pub amount_lamports: u64,
    pub slot: u64,
    pub tx_signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithdrawalRequest {
    pub proof_bytes: [u8; 192],
    pub nullifier_hash: [u8; 32],
    pub recipient: String,
    pub amount_lamports: u64,
    pub expiry_slot: u64,
    pub merkle_root: [u8; 32],
}
