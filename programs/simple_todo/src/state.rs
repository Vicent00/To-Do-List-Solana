use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub completed: bool,
}

#[account]
pub struct TodoList {
    pub owner: Pubkey,
    pub tasks: Vec<Task>,
    pub task_count: u32,
}
