use anchor_lang::prelude::*;
use crate::state::Counter;
use crate::errors::CounterError;

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(
        mut,
        has_one = authority
    )]
    pub counter: Account<'info, Counter>,

    pub authority: Signer<'info>,
}

pub fn handler(ctx: Context<Increment>) -> Result<()> {
    let counter = &mut ctx.accounts.counter;
    
    // Prevent overflow
    counter.count = counter.count.checked_add(1).ok_or(CounterError::Overflow)?;

    msg!("Counter incremented. New count: {}", counter.count);
    Ok(())
}