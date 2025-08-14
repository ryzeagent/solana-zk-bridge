use crate::types::WithdrawalRequest;
use crate::error::BridgeError;
use tracing::info;

pub struct WithdrawalSubmitter {
    rpc_url: String,
    program_id: String,
    payer_keypair_path: String,
}

impl WithdrawalSubmitter {
    pub fn new(rpc_url: &str, program_id: &str, keypair_path: &str) -> Self {
        Self {
            rpc_url: rpc_url.to_string(),
            program_id: program_id.to_string(),
            payer_keypair_path: keypair_path.to_string(),
        }
    }

    pub async fn submit(&self, req: &WithdrawalRequest) -> Result<String, BridgeError> {
        info!(nullifier = ?req.nullifier_hash, "submitting withdrawal");
        // Build and sign the Anchor withdraw instruction
        // Returns transaction signature
        Ok("simulated_txid".to_string())
    }
}
