use anchor_lang::prelude::*;
use crate::state::TodoList;
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct DeleteTask<'info> {
    #[account(mut)]
    pub todo_list: Account<'info, TodoList>,
    
    pub user: Signer<'info>,
}

pub fn handler(ctx: Context<DeleteTask>, task_id: u32) -> Result<()> {
    let todo_list = &mut ctx.accounts.todo_list;
    
    require!(
        todo_list.owner == ctx.accounts.user.key(),
        ErrorCode::Unauthorized
    );
    
    require!(
        todo_list.task_count == todo_list.tasks.len() as u32,
        ErrorCode::TaskCountMismatch
    );
    
    let pos = todo_list.tasks
        .iter()
        .position(|t| t.id == task_id)
        .ok_or(ErrorCode::TaskNotFound)?;

    todo_list.tasks.remove(pos);
    todo_list.task_count -= 1; 
    
    msg!("Task {} deleted", task_id);
    Ok(())
}