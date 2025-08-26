use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};
use anchor_spl::token_2022::{Burn, burn};
use anchor_spl::token_interface::{Mint, Token2022, TokenAccount};

use crate::constants::SEED_SOL_ACCOUNT;

pub fn withdraw_sol<'info>(
    bump: u8,
    depositor: &Pubkey,
    system_program: &Program<'info, System>,
    to: &AccountInfo<'info>,
    from: &AccountInfo<'info>,
    amount: u64,
) -> Result<()> {
    let signer_seeds: &[&[&[u8]]] = &[&[
        SEED_SOL_ACCOUNT,
        depositor.as_ref(),
        &[bump],
    ]];

    let cpi_ctx: CpiContext<'_, '_, '_, '_, Transfer<'_>> = CpiContext::new_with_signer(
        system_program.to_account_info(),
        Transfer {
            from: from.clone(),
            to: to.clone(),
        },
        signer_seeds,
    );
    transfer(cpi_ctx, amount)
}

pub fn burn_tokens<'info>(
    token_program: &Program<'info, Token2022>,
    mint_account: &InterfaceAccount<'info, Mint>,
    token_account: &InterfaceAccount<'info, TokenAccount>,
    authority: &Signer<'info>,
    amount: u64,
) -> Result<()> {
    let cpi_ctx: CpiContext<'_, '_, '_, '_, Burn<'_>> = CpiContext::new(
        token_program.to_account_info(),
        Burn {
            mint: mint_account.to_account_info(),
            from: token_account.to_account_info(),
            authority: authority.to_account_info(),
        },
    );
    burn(cpi_ctx, amount)
}
