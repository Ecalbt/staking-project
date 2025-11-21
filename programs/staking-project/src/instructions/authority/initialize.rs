use anchor_lang::{prelude::*, AnchorDeserialize, AnchorSerialize};

use crate::{
    constant::*,
    state::authority::*,
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        seeds = [
            AUTHORITY_SEED
        ],
        bump,
        space = 8 + std::mem::size_of::<Authority>(),
        payer = signer
    )]
    pub authority: Account<'info, Authority>,

    #[account(
        init,
        seeds = [PAUSE_SEED],
        bump,
        space = 8 + std::mem::size_of::<PauseState>(),
        payer = signer
    )]
    pub pause: Account<'info, PauseState>,
    pub system_program: Program<'info, System>,
}

impl<'info> Initialize<'info> {
    pub fn process(ctx: Context<Initialize>) -> Result<()> {
        let authority = &mut ctx.accounts.authority;
        authority.admin = ctx.accounts.signer.key();
        authority.pending_admin = Pubkey::default();
        Ok(())
    }
}