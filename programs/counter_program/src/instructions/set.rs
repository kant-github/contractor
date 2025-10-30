use anchor_lang::prelude::*;
use crate::state::Counter;

#[derive(Accounts)]
pub struct Set<'info> {
    #[account(
        mut,
        has_one = authority
    )]
    pub counter: Account<'info, Counter>,

    pub authority: Signer<'info>,
}

pub fn handler(ctx: Context<Set>, value: u64) -> Result<()> {
    let counter = &mut ctx.accounts.counter;
    counter.count = value;
    msg!("Counter set. New count: {}", counter.count);
    Ok(())
}