use anchor_lang::prelude::*;

use crate::constant::*;
use std::ops::Div;

const SEC_PER_YEAR: u64 = 365 * 86400;

#[account]
pub struct VaultConfig {
    pub bump: u8,
    pub rps: u64,  // reward per sec

}   

#[account]
pub struct Vault {
    pub bump: u8,
    pub total_staked: u64,
    pub global_index: f64,
    pub last_updated: i64,
}

impl<'info> Vault {
    pub fn update_global_index(
        &mut self,
        vault_config: &Account<'info, VaultConfig>,
    ) -> Result<()> {
        let current_time = Clock::get()?.unix_timestamp;
        let pass_time = current_time - self.last_updated;

        if self.total_staked > 0 {
            let pending_reward = vault_config.rps * pass_time as u64;
            msg!("Pending reward: {}", pending_reward);
            self.global_index += (pending_reward as f64).div(self.total_staked as f64);
        }
        self.last_updated = current_time;
        Ok(())
    }
}