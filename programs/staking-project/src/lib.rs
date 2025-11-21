use anchor_lang::prelude::*;

declare_id!("Es8zfJCHW6QAQrZBvE3QNXxqk8bsDps1oNjrWh3gwfeG");
pub mod constant;
pub mod error;
pub mod utils;
pub mod instructions;
pub mod state;

pub use instructions::*;
pub use state::*;

#[program]
pub mod staking_project {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        return Initialize::process(ctx);
    }
    pub fn create_vault(ctx: Context<CreateVault>, rps: u64) -> Result<()> {
        return CreateVault::process(ctx, rps);
    }
    pub fn pause(ctx: Context<Pause>, status: bool) -> Result<()> {
        return Pause::process(ctx, status);
    }
    pub fn nominate_authority(ctx: Context<NominateAuthority>, new_admin: Pubkey) -> Result<()> {
        return NominateAuthority::process(ctx, new_admin);
    }
    pub fn accept_authority(ctx: Context<AcceptAuthority>) -> Result<()> {
        return AcceptAuthority::process(ctx);
    }
    pub fn update_vault(ctx: Context<UpdateVault>, rps: u64) -> Result<()> {
        return UpdateVault::process(ctx, rps);
    }
    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        return Stake::process(ctx, amount);
    }
    pub fn unstake(ctx: Context<Unstake>, amount: u64) -> Result<()> {
        return Unstake::process(ctx, amount);
    }
    pub fn claim_with_sol(ctx: Context<ClaimWithSol>) -> Result<()> {
        return ClaimWithSol::process(ctx);
    }
    pub fn claim_with_spl(ctx: Context<ClaimWithSpl>) -> Result<()> {
        return ClaimWithSpl::process(ctx);
    }
    pub fn query_apr(ctx: Context<QueryApr>) -> Result<f64> {
        return QueryApr::process(ctx);
    }
}

