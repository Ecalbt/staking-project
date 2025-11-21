use anchor_lang::prelude::*;
use crate::{
    constant::*,
    error::*,
    state::*,
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct UpdateVault<'info> {
    #[account(
        mut,
        constraint = authority.admin == signer.key() @StakingError::IncorrectAuthority
    )]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [AUTHORITY_SEED],
        bump,
    )]
    pub authority: Account<'info, Authority>,

    #[account(
        mut,
        seeds = [VAULT_CONFIG_SEED],
        bump,
    )]
    pub vault_config: Account<'info, VaultConfig>,

    #[account(
        mut,
        seeds = [VAULT_SEED],
        bump,
    )]
    pub vault: Account<'info, Vault>,

    pub system_program: Program<'info, System>,
}

impl<'info> UpdateVault<'info> {
    pub fn process(ctx: Context<UpdateVault>, rps: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let vault_config = &mut ctx.accounts.vault_config;

        //update vault before changing config
        vault.update_global_index(vault_config)?;

        //update vault_config:
        vault_config.rps = rps;
        
        Ok(())
    }
}