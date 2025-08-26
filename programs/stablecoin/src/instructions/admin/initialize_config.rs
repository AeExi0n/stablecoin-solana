use anchor_lang::prelude::*;

use crate::{
    constants::{LIQUIDATION_BONUS, LIQUIDATION_THRESHOLD, MIN_HEALTH_FACTOR},
    Config, MINT_DECIMAL, SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT,
};
use anchor_lang::prelude::Program;
use anchor_spl::token_interface::{Mint, Token2022};

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + Config::INIT_SPACE,
        seeds = [SEED_CONFIG_ACCOUNT],
        bump,
    )]
    pub config_account: Account<'info, Config>,

    #[account(
        init,
        payer = authority,
        seeds = [SEED_MINT_ACCOUNT],
        bump,
        mint::decimals = MINT_DECIMAL,
        mint::authority = authority,
        mint::freeze_authority = authority,
    )]
    pub mint_account: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

pub fn process_initialize_config(ctx: Context<InitializeConfig>) -> Result<()> {
    let config_account: &mut Account<'_, Config> = &mut ctx.accounts.config_account;
    config_account.authority = ctx.accounts.authority.key();
    config_account.mint_account = ctx.accounts.mint_account.key();
    config_account.liquidation_threshold = LIQUIDATION_THRESHOLD;
    config_account.liquidation_bonus = LIQUIDATION_BONUS;
    config_account.min_health_factor = MIN_HEALTH_FACTOR;
    config_account.bump = ctx.bumps.config_account;
    config_account.bump_mint_account = ctx.bumps.mint_account;
    Ok(())
}
