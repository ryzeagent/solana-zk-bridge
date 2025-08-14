use thiserror::Error;

#[derive(Debug, Error)]
pub enum BridgeError {
    #[error("RPC error: {0}")]
    RpcError(String),
    #[error("transaction failed: {0}")]
    TransactionFailed(String),
    #[error("nullifier already spent")]
    NullifierAlreadySpent,
    #[error("proof expired at slot {expiry_slot}")]
    ProofExpired { expiry_slot: u64 },
}
