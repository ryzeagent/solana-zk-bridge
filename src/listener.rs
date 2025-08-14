use crate::types::DepositEvent;
use crate::error::BridgeError;
use solana_client::rpc_client::RpcClient;
use tracing::info;

pub struct DepositListener {
    rpc: RpcClient,
    program_id: String,
    last_slot: u64,
}

impl DepositListener {
    pub fn new(rpc_url: &str, program_id: &str) -> Self {
        Self {
            rpc: RpcClient::new(rpc_url.to_string()),
            program_id: program_id.to_string(),
            last_slot: 0,
        }
    }

    pub async fn poll_deposits(&mut self) -> Result<Vec<DepositEvent>, BridgeError> {
        let slot = self.rpc.get_slot()
            .map_err(|e| BridgeError::RpcError(e.to_string()))?;

        if slot <= self.last_slot {
            return Ok(vec![]);
        }

        info!(from_slot = self.last_slot, to_slot = slot, "polling deposits");
        // Parse program logs for Deposit events
        // In production: use getSignaturesForAddress + getTransaction
        self.last_slot = slot;
        Ok(vec![])
    }
}
