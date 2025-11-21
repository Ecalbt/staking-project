use anchor_lang::prelude::*;
use crate::{
    constant::*,
    error::*,
    state::*,
    utils::*,
};
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{TokenInterface, TokenAccount, Mint, TransferChecked, transfer_checked},
};

// use switchboard_solana::AggregatorAccountData;

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct ClaimWithSpl<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        associated_token::mint = reward_mint,
        associated_token::authority = user,
    )]
    pub user_ata: InterfaceAccount<'info, TokenAccount>,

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

    #[account(
        mut,
        associated_token::mint = reward_mint,
        associated_token::authority = vault_config,
    )]
    pub vault_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [STAKER_INFO_SEED, user.key().as_ref()],
        bump,
    )]
    pub staker_info: Box<Account<'info, StakerInfo>>,

    pub reward_mint: InterfaceAccount<'info, Mint>,

    /// CHECK: Oracle account for SOL/USD price feed
    //pub sol_price_feed: AccountInfo<'info>,

    /// CHECK: Oracle account for SPL token/USD price feed
    //pub reward_price_feed: AccountInfo<'info>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}
impl<'info> ClaimWithSpl<'info> {
    pub fn process(ctx: Context<ClaimWithSpl>) -> Result<()> {
        let vault_pda = &mut ctx.accounts.vault_pda;
        let staker_info = &mut ctx.accounts.staker_info;

        // Update rewards before claiming
        vault_pda.update_global_index(&ctx.accounts.vault_config)?;
        staker_info.update_reward(vault_pda);

        let mut reward_amount = staker_info.pending_reward;
        
        // Reset pending rewards
        staker_info.pending_reward = 0;
        
        //Take SOL/USD, SPL Token/USD
        // let sol_feed = AggregatorAccountData::load(&ctx.accounts.sol_price_feed)?;
        // let reward_feed = AggregatorAccountData::load(&ctx.accounts.reward_price_feed)?;

        
        // let sol_price = sol_feed.get_result()?.try_into().unwrap() as f64;
        // let reward_price = reward_feed.get_result()?.try_into().unwrap() as f64;

        // let sol_to_reward_rate = sol_price / reward_price; // How many SPL tokens per 1 SOL
        
        let decimals = ctx.accounts.reward_mint.decimals;
        reward_amount = reward_amount;

        // Transfer rewards from vault PDA to user
        let seeds: &[&[u8]] = &[
            VAULT_CONFIG_SEED,
            &[ctx.bumps.vault_config],
        ];

        let signer = &[seeds];
        let cpi_ctx= CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.vault_ata.to_account_info(),
                to: ctx.accounts.user_ata.to_account_info(),
                mint: ctx.accounts.reward_mint.to_account_info(),
                authority: ctx.accounts.vault_config.to_account_info(),
            },
            signer,
        );
        transfer_checked(
            cpi_ctx,
            reward_amount,
            ctx.accounts.reward_mint.decimals,
        )?;
        
        Ok(())
    }
}