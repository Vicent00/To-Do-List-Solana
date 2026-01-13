use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("You are not authorized")]
    Unauthorized,
    
    #[msg("Task not found")]
    TaskNotFound,
}
