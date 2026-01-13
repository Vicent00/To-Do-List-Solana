use anchor_lang::prelude::*;
use crate::state::{TodoList, Task};
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct AddTask<'info> {
    #[account(mut)]
    pub todo_list: Account<'info, TodoList>,
    
    pub user: Signer<'info>,
}

pub fn handler(ctx: Context<AddTask>, title: String) -> Result<()> {
    let todo_list = &mut ctx.accounts.todo_list;
    
    require!(
        todo_list.owner == ctx.accounts.user.key(),
        ErrorCode::Unauthorized
    );
    
    require!(
        !title.is_empty(),
        ErrorCode::EmptyTitle
    );
    
    require!(
        title.len() <= 200,
        ErrorCode::TitleTooLong
    );
    
    let new_task = Task {
        id: todo_list.task_count + 1,
        title: title.clone(),
        completed: false,
    };
    
    todo_list.tasks.push(new_task);
    todo_list.task_count += 1;
    
    msg!("Task added: {}", title);
    Ok(())
}
