use anchor_lang::prelude::*;

#[account]
pub struct PauseState{
    pub is_paused: bool,
}

#[account]
pub struct Authority{
    pub admin: Pubkey,
    // use this for 2 step ownership transfer
    pub pending_admin: Pubkey,
}