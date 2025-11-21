use anchor_lang::{prelude::*, system_program};

use crate::{
    constant::*,
    error::*,
    state::*,
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct CreateVault<'info> {
    #[account(
        mut,
        constraint = authority.admin == signer.key() @StakingError::IncorrectAuthority 
    )]
    pub signer: Signer<'info>,

    #[account(
        seeds = [AUTHORITY_SEED],
        bump,
    )]
    pub authority: Box<Account<'info, Authority>>,

    #[account(
        init,
        seeds = [VAULT_CONFIG_SEED],
        bump,
        payer = signer,
        space = 8 + std::mem::size_of::<VaultConfig>(),
    )]
    pub vault_config: Box<Account<'info, VaultConfig>>,

    #[account(
        init,
        seeds = [VAULT_SEED],
        bump,
        payer = signer,
        space = 8 + std::mem::size_of::<Vault>(),
    )]
    pub vault: Box<Account<'info, Vault>>,

    /// CHECK:
    #[account(
        init,
        seeds = [VAULT_SOL_SEED],
        bump,
        payer = signer,
        space = 0,
    )]
    pub vault_sol: UncheckedAccount<'info>, // Vault to hold SOL tokens

    pub system_program: Program<'info, System>,
}

impl<'info> CreateVault<'info> {
    pub fn process(ctx: Context<CreateVault>, rps: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let vault_config = &mut ctx.accounts.vault_config;

        //vault:
        vault.bump = ctx.bumps.vault;
        vault.total_staked = 0 as u64;
        vault.global_index = 0 as f64;
        vault.last_updated = Clock::get()?.unix_timestamp;

        //vault_config:
        vault_config.bump = ctx.bumps.vault_config;
        vault_config.rps = rps;
        
        Ok(())
    }
}