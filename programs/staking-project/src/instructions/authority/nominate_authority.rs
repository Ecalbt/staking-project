use anchor_lang::prelude::*;

use crate::{
    constant::*,
    state::authority::*,
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct NominateAuthority<'info> {
    #[account(
        constraint = authority.admin == *admin.key,
    )]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [AUTHORITY_SEED],
        bump,
    )]
    pub authority: Account<'info, Authority>,
}

impl<'info> NominateAuthority<'info> {
    pub fn process(ctx: Context<NominateAuthority>, new_admin: Pubkey) -> Result<()> {
        let authority = &mut ctx.accounts.authority;
        authority.pending_admin = new_admin;
        Ok(())
    }
}