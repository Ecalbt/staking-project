use anchor_lang::prelude::*;

use crate::{
    constant::*,
    error::*,
    state::*,
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct QueryApr<'info> {
    #[account(
        seeds = [VAULT_CONFIG_SEED],
        bump,
    )]
    pub vault_config: Box<Account<'info, VaultConfig>>,

    #[account(
        seeds = [VAULT_SEED],
        bump,
    )]
    pub vault: Box<Account<'info, Vault>>,
}

impl<'info> QueryApr<'info> {
    pub fn process(ctx: Context<QueryApr>) -> Result<f64> {
        let vault = & ctx.accounts.vault;
        let vault_config = & ctx.accounts.vault_config;

        //update global index

        //calculate apr
        let apr: f64;
        if vault.total_staked == 0 {
            apr = 0 as f64;
        } else {
            apr = (vault_config.rps as u128)
                .checked_mul(SEC_PER_YEAR as u128)
                .unwrap()
                .checked_div(vault.total_staked as u128)
                .unwrap() as f64;
        }
        msg!("APR calculated: {}", apr);
        //update last_updated_apr
        Ok(apr)
    }
}