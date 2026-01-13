use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("You are not authorized")]
    Unauthorized,
    
    #[msg("Task not found")]
    TaskNotFound,
    
    #[msg("Task title cannot be empty")]
    EmptyTitle,
    
    #[msg("Task title too long")]
    TitleTooLong,
    
    #[msg("Task count mismatch")]
    TaskCountMismatch,
}
