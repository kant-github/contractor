use anchor_lang::prelude::*;

#[account]
pub struct Counter {
    pub authority: Pubkey,
    pub count: u64,
    pub bump: u8,
}

impl Counter {
    pub const LEN: usize = 8 + 32 + 8 + 1;
}