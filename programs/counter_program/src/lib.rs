use anchor_lang::prelude::*;

declare_id!("EWAMW2g7WytGwmejYRm6xX3rWadrrKjnCyVB4XjLTQS3");

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

#[program]
pub mod counter_program {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::handler(ctx)
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        instructions::increment::handler(ctx)
    }

    pub fn decrement(ctx: Context<Decrement>) -> Result<()> {
        instructions::decrement::handler(ctx)
    }

    pub fn set(ctx: Context<Set>, value: u64) -> Result<()> {
        instructions::set::handler(ctx, value)
    }
}