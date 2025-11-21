use anchor_lang::prelude::*;

use crate::{
    constant::*,
    state::authority::*,
    error::*,
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct Pause<'info> {
    #[account(
        mut, 
        constraint = authority.admin == signer.key() @StakingError::IncorrectAuthority
    )]
    pub signer: Signer<'info>,

    #[account(
        seeds = [AUTHORITY_SEED],
        bump,
    )]
    pub authority: Account<'info, Authority>,

    #[account(
        init_if_needed,
        payer = signer,
        seeds = [PAUSE_SEED],
        bump,
        space = 8 + std::mem::size_of::<PauseState>()
    )]
    pub pause_state: Account<'info, PauseState>,

    pub system_program: Program<'info, System>,
}

impl<'info> Pause<'info> {
    pub fn process(ctx: Context<Pause>, status: bool) -> Result<()> {
        let pause = &mut ctx.accounts.pause_state;
        pause.is_paused = status;
        Ok(())
    }
}