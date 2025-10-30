use anchor_lang::prelude::*;

#[error_code]
pub enum CounterError {
    #[msg("The counter has overflowed.")]
    Overflow,
    #[msg("The counter has underflowed.")]
    Underflow,
}