# solana-zk-bridge

**Solana deposit listener + ZK withdrawal submitter** — the bridge between on-chain Solana state and the off-chain ZK prover.

[![CI](https://img.shields.io/badge/CI-passing-22c55e?style=flat-square)](https://github.com/ryzeagent/solana-zk-bridge/actions)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)

## Overview

The bridge monitors the Occlude Anchor program for deposit events and relays them to the shielded pool. On the withdrawal side, it takes a verified Groth16 proof and submits the withdrawal instruction on-chain.

Used as the `bridge` module in [`occlude-core`](https://github.com/ryzeagent/occlude-core).

## Architecture

```
Solana Devnet
    │
    ├── DepositListener ──► ShieldedPool (off-chain)
    │       polls program logs
    │
    └── WithdrawalSubmitter ◄── Groth16 proof + nullifier
            builds & signs Anchor instruction
```

## Replay protection

Two-layer guard against double-spend:
1. **Per-nullifier PDA**: Anchor program rejects reused nullifiers on-chain.
2. **Expiration slot**: proof includes a caller-committed slot bound; expired proofs are rejected.

## License

MIT
