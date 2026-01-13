pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("GTpJ1D7TtCfMVGgSqTSGuStBCgVBoMr3VqV824NoM1ub");

#[program]
pub mod simple_todo {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::handler(ctx)
    }

    pub fn add_task(ctx: Context<AddTask>, title: String) -> Result<()> {
        instructions::add_task::handler(ctx, title)
    }
    
    pub fn toggle_task(ctx: Context<ToggleTask>, task_id: u32) -> Result<()> {
        instructions::toggle_task::handler(ctx, task_id)
    }

    pub fn delete_task(ctx: Context<DeleteTask>, task_id: u32) -> Result<()> {
        instructions::delete_task::handler(ctx, task_id)
    }
}
