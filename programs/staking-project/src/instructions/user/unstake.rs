use anchor_lang::{prelude::*, system_program};
use crate::{
    constant::*,
    error::*,
    state::*,
    utils::*,
};
#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct Unstake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [VAULT_CONFIG_SEED],
        bump,
    )]
    pub vault_config: Box<Account<'info, VaultConfig>>,

    #[account(
        mut,
        seeds = [VAULT_SEED],
        bump,
    )]
    pub vault_pda: Box<Account<'info, Vault>>, // Vault PDA has the data

    ///CHECK:
    #[account(
        mut,
        seeds = [VAULT_SOL_SEED],
        bump,
        owner = system_program::ID,
    )]
    pub vault: UncheckedAccount<'info>, // Vault to send unstaked tokens

    #[account(
        mut,
        seeds = [STAKER_INFO_SEED, user.key().as_ref()],
        bump,
    )]
    pub staker_info: Box<Account<'info, StakerInfo>>,

    pub system_program: Program<'info, System>,
}

impl<'info> Unstake<'info> {
    pub fn process(ctx: Context<Unstake>, amount: u64) -> Result<()> {
        let vault_pda = &mut ctx.accounts.vault_pda;
        let staker_info = &mut ctx.accounts.staker_info;

        // Update rewards before changing the staked amount
        vault_pda.update_global_index(&ctx.accounts.vault_config)?;
        staker_info.update_reward(vault_pda);

        // Ensure the staker has enough staked amount
        if staker_info.amount < amount {
            return Err(StakingError::InsufficientStakedAmount.into());
        }

        // Decrease staked amount
        staker_info.amount -= amount;
        vault_pda.total_staked -= amount;

        let seeds: &[&[&[u8]]] = &[&[VAULT_SOL_SEED, &[ctx.bumps.vault]]];
        // Transfer tokens from vault to user
        sol_transfer_from_pda(
            ctx.accounts.vault.to_account_info(),
            ctx.accounts.user.to_account_info(),
            &ctx.accounts.system_program,
            seeds,
            amount,
        )?;

        Ok(())
    }
}