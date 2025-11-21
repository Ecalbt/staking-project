use anchor_lang::prelude::*;

#[constant]
pub const VAULT_CONFIG_SEED: &[u8] = b"VAULT_CONFIG_SEED_1";
pub const AUTHORITY_SEED: &[u8] = b"AUTHORITY_SEED_1";
pub const PAUSE_SEED: &[u8] = b"PAUSE_SEED_1";
pub const VAULT_SEED: &[u8] = b"VAULT_SEED_1";
pub const STAKER_INFO_SEED: &[u8] = b"STAKER_INFO_SEED_1";
pub const VAULT_SOL_SEED: &[u8] = b"VAULT_SOL_SEED_1";
pub const SEC_PER_YEAR: u64 = 365 * 86400;
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;
pub const LAMPORTS_PER_USDC: u64 = 1_000_000;