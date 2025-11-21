use anchor_lang::prelude::*;
use crate::Vault;
use std::ops::{Mul, Sub, Add};

#[account]
pub struct StakerInfo{
    pub amount: u64,
    pub staker: Pubkey,
    pub index: f64, 
    pub pending_reward: u64,
}

impl<'info> StakerInfo{
    pub fn update_reward(&mut self, vault: &Account<'info, Vault>) {
        let pending_reward : u64 = vault
            .global_index
            .sub(self.index)
            .mul(self.amount as f64)
            as u64;

        self.pending_reward = self.pending_reward.add(pending_reward);
        self.index = vault.global_index;
    }
}