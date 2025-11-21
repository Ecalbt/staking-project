use anchor_lang::prelude::*;
use crate::{
    constant::*,
    error::*,
    state::*,
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct AcceptAuthority<'info> {
    #[account(
        mut,
        constraint = authority.pending_admin == new_admin.key() @StakingError::IncorrectAuthority
    )]
    pub new_admin: Signer<'info>,

    #[account(
        mut,
        seeds = [AUTHORITY_SEED],
        bump,
    )]
    pub authority: Box<Account<'info, Authority>>,
}

impl<'info> AcceptAuthority<'info> {
    pub fn process(ctx: Context<AcceptAuthority>) -> Result<()> {
        let authority = &mut ctx.accounts.authority;
        authority.admin = authority.pending_admin;
        authority.pending_admin = Pubkey::default();
        Ok(())
    }
}