use anchor_lang::prelude::*;

#[error_code]
pub enum StakingError {
    #[msg("Tokens not staked")]
    NotStaked,
    #[msg("No Tokens")]
    NoTokens,
    #[msg("Overflow")]
    OverflowError,
    #[msg("IncorrectAuthority")]
    IncorrectAuthority,
    #[msg("InvalidAmount")]
    InvalidAmount,
    #[msg("InsufficientStakedAmount")]
    InsufficientStakedAmount,
    #[msg("InvalidStaker")]
    InvalidStaker
}
