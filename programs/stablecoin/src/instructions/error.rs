use anchor_lang::prelude::*;

#[error_code]
pub enum CustomError {
    #[msg("Invalid Price")]
    InvalidPrice,
    #[msg("Health factor is below the minimum threshold")]
    BelowMinimumHealthFactor,
    #[msg("Can not liquidate a healthy account")]
    AboveMinHealthFactor,
}
