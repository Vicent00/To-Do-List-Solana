use anchor_lang::prelude::*;
use crate::state::TodoList;
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct ToggleTask<'info> {
    #[account(mut)]
    pub todo_list: Account<'info, TodoList>,
    
    pub user: Signer<'info>,
}

pub fn handler(ctx: Context<ToggleTask>, task_id: u32) -> Result<()> {
    let todo_list = &mut ctx.accounts.todo_list;
    
    require!(
        todo_list.owner == ctx.accounts.user.key(),
        ErrorCode::Unauthorized
    );
    
    require!(
        todo_list.task_count == todo_list.tasks.len() as u32,
        ErrorCode::TaskCountMismatch
    );
    
    let task = todo_list.tasks
        .iter_mut()
        .find(|t| t.id == task_id)
        .ok_or(ErrorCode::TaskNotFound)?;
    
    task.completed = !task.completed;
    
    msg!("Task {} toggled to: {}", task_id, task.completed);
    Ok(())
}
