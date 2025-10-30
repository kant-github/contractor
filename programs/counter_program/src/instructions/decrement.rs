use anchor_lang::prelude::*;
use crate::state::Counter;
use crate::errors::CounterError;

#[derive(Accounts)]
pub struct Decrement<'info> {
    #[account(
        mut,
        has_one = authority
    )]
    pub counter: Account<'info, Counter>,

    pub authority: Signer<'info>,
}

pub fn handler(ctx: Context<Decrement>) -> Result<()> {
    let counter = &mut ctx.accounts.counter;
    
    // Prevent underflow
    counter.count = counter.count.checked_sub(1).ok_or(CounterError::Underflow)?;

    msg!("Counter decremented. New count: {}", counter.count);
    Ok(())
}