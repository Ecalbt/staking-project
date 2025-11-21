use anchor_lang::{prelude::*, system_program};
use crate::{
    state::*,
    constant::*,
    error::*,
    utils::*,
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct Stake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        seeds = [VAULT_CONFIG_SEED],
        bump,
    )]
    pub vault_config: Box<Account<'info, VaultConfig>>,

    #[account(
        mut,
        seeds = [VAULT_SEED],
        bump,
    )]
    pub vault_pda: Box<Account<'info, Vault>>, // Vault PDA has the data of the vault

    ///CHECK:
    #[account(
        mut,
        seeds = [VAULT_SOL_SEED],
        bump,
        owner = system_program::ID,
    )]
    pub vault: UncheckedAccount<'info>, // Vault to receive staked tokens

    #[account(
        init_if_needed,
        payer = user,
        seeds = [STAKER_INFO_SEED, user.key().as_ref()],
        bump,
        space = 8 + std::mem::size_of::<StakerInfo>(),
        
    )]
    pub staker_info: Box<Account<'info, StakerInfo>>,

    pub system_program: Program<'info, System>,
}

impl<'info> Stake<'info> {
    pub fn process(ctx: Context<Stake>, amount: u64) -> Result<()> {
        let vault_pda = &mut ctx.accounts.vault_pda;
        let vault_config = &mut ctx.accounts.vault_config;
        let staker_info = &mut ctx.accounts.staker_info;
    
        
        
        // update global index fist
        vault_pda.update_global_index(&ctx.accounts.vault_config)?;
        // Update rewards before changing the staked amount
        staker_info.update_reward(vault_pda);
        staker_info.staker = ctx.accounts.user.key();
        if amount == 0 {
            return Ok(());
        }
        // Transfer tokens from user to vault
        sol_transfer_from_user(
            &ctx.accounts.user,
            ctx.accounts.vault.to_account_info(),
            &ctx.accounts.system_program,
            amount,
        )?;

        // Update staker info
        staker_info.amount += amount;

        // Update vault total staked amount
        vault_pda.total_staked += amount;

        Ok(())
    }
}