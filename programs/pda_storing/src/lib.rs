#![allow(unexpected_cfgs)]
#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;

declare_id!("564hkiqzySfMD5NVtxeMjAbd6J4rf2FNnL2bt2HPh3QW");

#[program]
pub mod pda_storing {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.init_account.owner = ctx.accounts.payer.key();
        msg!("Vault initialized for owner: {:?}", ctx.accounts.payer.key());
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        require!(
            ctx.accounts.payer.key() == ctx.accounts.init_account.owner,
            CustomError::Unauthorized
        );

        let ix = anchor_lang::system_program::Transfer {
            from: ctx.accounts.payer.to_account_info(),
            to: ctx.accounts.init_account.to_account_info(),
        };

        anchor_lang::system_program::transfer(
            CpiContext::new(ctx.accounts.system_program.to_account_info(), ix),
            amount,
        )?;

        msg!(
            "Deposit successful: {} lamports, new balance = {}",
            amount,
            ctx.accounts.init_account.to_account_info().lamports()
        );

        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        require!(
            ctx.accounts.payer.key() == ctx.accounts.init_account.owner,
            CustomError::Unauthorized
        );

        require!(
            ctx.accounts.init_account.to_account_info().lamports() >= amount,
            CustomError::InsufficientFunds
        );

        let ix = anchor_lang::system_program::Transfer {
            from: ctx.accounts.init_account.to_account_info(),
            to: ctx.accounts.payer.to_account_info(),
        };

        let payer_key = ctx.accounts.payer.key();
        let seeds = &[b"vault", payer_key.as_ref(), &[ctx.bumps.init_account]];
        let signer_seeds = &[&seeds[..]];

        anchor_lang::system_program::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                ix,
                signer_seeds,
            ),
            amount,
        )?;

        msg!(
            "Withdraw successful: {} lamports, new balance = {}",
            amount,
            ctx.accounts.init_account.to_account_info().lamports()
        );

        Ok(())
    }

    pub fn check_balance(ctx: Context<Balance>) -> Result<()> {
        let balance = ctx.accounts.init_account.to_account_info().lamports();
        msg!("Current balance is {}", balance);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 +DataStruct::INIT_SPACE, 
        seeds = [b"vault", payer.key().as_ref()],
        bump
    )]
    pub init_account: Account<'info, DataStruct>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"vault", payer.key().as_ref()],
        bump
    )]
    pub init_account: Account<'info, DataStruct>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"vault", payer.key().as_ref()],
        bump
    )]
    pub init_account: Account<'info, DataStruct>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Balance<'info> {
    #[account(
        seeds = [b"vault", payer.key().as_ref()],
        bump
    )]
    pub init_account: Account<'info, DataStruct>,

    pub payer: Signer<'info>,
}

#[account]
#[derive(InitSpace)]

pub struct DataStruct {
    pub owner: Pubkey,
}

#[error_code]
pub enum CustomError {
    #[msg("You are not authorized to access this vault")]
    Unauthorized,
    #[msg("Insufficient funds in vault")]
    InsufficientFunds,
}
