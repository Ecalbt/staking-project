use anchor_lang::{
    prelude::*,
    solana_program::{
        program::{invoke, invoke_signed},
        system_instruction::transfer,
    },
};
use anchor_spl::{
    token::{self, Token},
    token_interface::{self, TokenInterface, TokenAccount, Mint, TransferChecked, transfer_checked},
};


//get price from pyth oracle

//  transfer SOL from user
pub fn sol_transfer_from_user<'info>(
    signer: &Signer<'info>,
    destination: AccountInfo<'info>,
    system_program: &Program<'info, System>,
    amount: u64,
) -> Result<()> {
    let ix = transfer(signer.key, destination.key, amount);
    invoke(
        &ix,
        &[
            signer.to_account_info(),
            destination,
            system_program.to_account_info(),
        ],
    )?;
    Ok(())
}

// transfer sol from PDA
pub fn sol_transfer_from_pda<'info>(
    source: AccountInfo<'info>,
    destination: AccountInfo<'info>,
    system_program: &Program<'info, System>,
    signers_seeds: &[&[&[u8]]],
    amount: u64,
) -> Result<()> {
    //Your code here
    let ix = transfer(source.key, destination.key, amount);
    invoke_signed(
        &ix,
        &[
            source,
            destination,
            system_program.to_account_info(),
        ],
        signers_seeds,
    )?;
    Ok(())
}

pub fn token_transfer_from_user<'info>(
    from: AccountInfo<'info>,
    authority: &Signer<'info>,
    to: AccountInfo<'info>,
    token_program: &Interface<'info, TokenInterface>,
    amount: u64,
) -> Result<()> {
    let cpi_ctx: CpiContext<_> = CpiContext::new(
        token_program.to_account_info(),
        token::Transfer {
            from,
            authority: authority.to_account_info(),
            to,
        },
    );
    token::transfer(cpi_ctx, amount)?;

    Ok(())
}


/// Hàm chuyển token từ PDA sang user.
/// - Hỗ trợ cả SPL Token v1 và Token-2022.
/// - Có thể gọi từ bất kỳ instruction nào.
pub fn token_transfer_from_pda<'info>(
    from: AccountInfo<'info>,              // ATA nguồn (vault)
    mint: AccountInfo<'info>,              // Mint account của token
    to: AccountInfo<'info>,                // ATA đích (user)
    authority: AccountInfo<'info>,         // PDA signer
    token_program: &Interface<'info, TokenInterface>,
    signer_seeds: &[&[&[u8]]],
    amount: u64,
) -> Result<()> {
    // Dữ liệu CPI
    let cpi_accounts = TransferChecked {
        from,
        mint: mint.clone(),
        to,
        authority,
    };

    // Context cho CPI (có signer PDA)
    let cpi_ctx = CpiContext::new_with_signer(
        token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );

    // Đọc decimals từ mint account
    let mint_data = anchor_spl::token_interface::Mint::try_deserialize(&mut mint.data.borrow().as_ref())?;
    let decimals = mint_data.decimals;

    // Gọi CPI chuyển token (checked = dùng decimals)
    token_interface::transfer_checked(cpi_ctx, amount, decimals)
}
