use anchor_lang::prelude::*;

mod errors;
mod instructions;
mod state; // 状态定义模块。
use instructions::*; // 使用重新导出的指令账户类型。

declare_id!("22222222222222222222222222222222222222222222");
//declare_id!("GJ8BsHZGNotmnRB33t6V1nygeWvmB5WNA7uQooQtzoEk");

#[program]
pub mod blueshift_anchor_escrow {
    use super::*;

    #[instruction(discriminator = 0)] // make 指令自定义鉴别器。
    pub fn make(ctx: Context<Make>, seed: u64, deposit: u64, receive: u64) -> Result<()> {
        // make 入口函数。
        instructions::make::handler(ctx, seed, deposit, receive) // 调用 make 处理器。
    }

    // 指令：take（鉴别器 = 1）。
    #[instruction(discriminator = 1)]
    pub fn take(ctx: Context<Take>) -> Result<()> {
        // take 入口函数。
        instructions::take::handler(ctx) // 调用 take 处理器。
    }

    #[instruction(discriminator = 2)] // refund 指令自定义鉴别器。
    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        // refund 入口函数。
        instructions::refund::handler(ctx) // 调用 refund 处理器。
    }
}
