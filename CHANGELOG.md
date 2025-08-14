# Changelog

## [0.6.2] — 2026-01-05
- fix: handle RPC timeout during high-congestion periods

## [0.6.0] — 2025-12-10
- feat: exponential backoff on submission retry
- feat: expiry-slot enforcement in WithdrawalSubmitter

## [0.5.0] — 2025-11-01
- feat: WithdrawalSubmitter with Anchor instruction builder
- feat: two-layer replay protection (nullifier PDA + slot expiry)

## [0.1.0] — 2025-09-10
- Initial release: DepositListener polling Solana program logs
