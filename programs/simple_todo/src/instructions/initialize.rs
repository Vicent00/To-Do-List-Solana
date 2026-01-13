use anchor_lang::prelude::*;
use crate::state::TodoList;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = user, space = 8 + 32 + 4 + 1000)]
    pub todo_list: Account<'info, TodoList>,
    
    #[account(mut)]
    pub user: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Initialize>) -> Result<()> {
    let todo_list = &mut ctx.accounts.todo_list;
    todo_list.owner = ctx.accounts.user.key();
    todo_list.tasks = Vec::new();
    todo_list.task_count = 0;
    
    msg!("TodoList created for: {:?}", todo_list.owner);
    Ok(())
}
