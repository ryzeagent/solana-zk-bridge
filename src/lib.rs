//! Solana ZK bridge — deposit listener and withdrawal submitter.
//!
//! The bridge has two roles:
//! 1. **Listener**: watches the Solana Anchor program for deposit events,
//!    extracts commitment data, and feeds it into the shielded pool.
//! 2. **Submitter**: takes a verified Groth16 proof + nullifier and submits
//!    the withdrawal instruction to the Anchor program on-chain.
//!
//! Two-layer replay protection:
//! - Per-nullifier PDA: Anchor program rejects reused nullifiers.
//! - Caller-committed expiration slot: proof includes a slot bound.

pub mod error;
pub mod listener;
pub mod submitter;
pub mod types;
pub mod rpc;

pub use listener::DepositListener;
pub use submitter::WithdrawalSubmitter;
pub use types::{DepositEvent, WithdrawalRequest};
