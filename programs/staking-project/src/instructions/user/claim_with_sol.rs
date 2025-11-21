use anchor_lang::{prelude::*, system_program};
use crate::{
    constant::*,
    error::*,
    state::*,
    utils::*,
};
#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct ClaimWithSol<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [VAULT_CONFIG_SEED],
        bump,
    )]
    pub vault_config: Box<Account<'info, VaultConfig>>,

    ///CHECK:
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
    pub vault: UncheckedAccount<'info>, // Vault to send claimed rewards

    #[account(
        mut,
        seeds = [STAKER_INFO_SEED, user.key().as_ref()],
        bump,
    )]
    pub staker_info: Box<Account<'info, StakerInfo>>,

    pub system_program: Program<'info, System>,
}
impl<'info> ClaimWithSol<'info> {
    pub fn process(ctx: Context<ClaimWithSol>) -> Result<()> {
        let vault_pda = &mut ctx.accounts.vault_pda;
        let staker_info = &mut ctx.accounts.staker_info;

        // Update rewards before claiming
        vault_pda.update_global_index(&ctx.accounts.vault_config)?;
        staker_info.update_reward(vault_pda);

        let reward_amount = staker_info.pending_reward;
        if reward_amount == 0 {
            return Ok(());
        }

        // Reset pending rewards
        staker_info.pending_reward = 0;
        
        // Transfer rewards from vault PDA to user
        let seeds:&[&[&[u8]]] = &[&[VAULT_SOL_SEED, &[ctx.bumps.vault]]];
        sol_transfer_from_pda(
            ctx.accounts.vault.to_account_info(),
            ctx.accounts.user.to_account_info(),
            &ctx.accounts.system_program,
            seeds,
            reward_amount,
        )?;
        Ok(())
    }
}