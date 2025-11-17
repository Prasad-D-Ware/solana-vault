use anchor_lang::prelude::*;

declare_id!("65yK3C8GWHp5uJTG5i3RfGn2wSX7E4StUMvqtqbXwcyL");

#[program]
pub mod vault {
    use anchor_lang::system_program::{transfer, Transfer};

    use super::*;
    pub fn deposit(ctx: Context<VaultAction>, amount: u64) -> Result<()> {
        require_eq!(ctx.accounts.vault.lamports(),0,VaultError::VaultAlreadyExists);
        require_gt!(amount,Rent::get()?.minimum_balance(0),VaultError::InvalidAmount);

        let transfer_ctx= CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
             Transfer{ 
            from  : ctx.accounts.signer.to_account_info(),
            to : ctx.accounts.vault.to_account_info()
        });

        transfer(transfer_ctx,amount)
    }
    pub fn withdraw(ctx: Context<VaultAction>) -> Result<()> {
        require_neq!(ctx.accounts.vault.lamports(),0,VaultError::InvalidAmount);

        let signer_key = ctx.accounts.signer.key();

        let bump = [ctx.bumps.vault];
        let seeds: &[&[u8]] = &[
            b"vault",
            signer_key.as_ref(),
            &bump,
        ];
        let signer = &[seeds];

        let withdraw_ctx = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from : ctx.accounts.vault.to_account_info(),
                to : ctx.accounts.signer.to_account_info(),
            }, 
            signer
        );

        transfer(withdraw_ctx, ctx.accounts.vault.lamports())
    }
}

#[derive(Accounts)]
pub struct VaultAction <'info>{
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault", signer.key().as_ref()],
        bump,
    )]
    pub vault :  SystemAccount<'info>,
    pub system_program : Program<'info, System>
}

#[error_code]
pub enum VaultError {
    #[msg("Vault Already Exists!")]
    VaultAlreadyExists,
    #[msg("Invalid amount")]
    InvalidAmount
}
