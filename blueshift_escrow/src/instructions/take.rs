use super::helpers::{
    AssociatedTokenAccount, MintInterface, ProgramAccount, SignerAccount, TokenAccount,
};
use crate::{state::Escrow, ID};
/**
 * take.rs - 接受托管指令
 *
 * 功能：
 * 1. 关闭托管记录，将其租金 lamports 返还给创建者
 * 2. 将 Token A 从保管库转移到接受者，然后关闭保管库
 * 3. 将约定数量的 Token B 从接受者转移到创建者
 *
 * Discriminator: 1
 */
use pinocchio::{
    cpi::{Seed, Signer},
    error::ProgramError,
    AccountView, Address, ProgramResult,
};
use pinocchio_token::instructions::{CloseAccount, Transfer};
use solana_program::{pubkey::Pubkey, sysvar::rent::Rent};

/// Take 账户结构
pub struct TakeAccounts<'a> {
    pub taker: &'a AccountView,
    pub maker: &'a AccountView,
    pub escrow: &'a AccountView,
    pub mint_a: &'a AccountView,
    pub mint_b: &'a AccountView,
    pub vault: &'a AccountView,
    pub taker_ata_a: &'a AccountView,
    pub taker_ata_b: &'a AccountView,
    pub maker_ata_b: &'a AccountView,
    pub system_program: &'a AccountView,
    pub token_program: &'a AccountView,
    pub rent: &'a AccountView, // 新增：Rent sysvar
}

impl<'a> TakeAccounts<'a> {
    /// 从账户数组解析
    pub fn try_from_accounts(accounts: &'a [AccountView]) -> Result<Self, ProgramError> {
        if accounts.len() < 12 {
            // 增加 Rent sysvar 账户
            return Err(ProgramError::NotEnoughAccountKeys);
        }

        let taker = &accounts[0];
        let maker = &accounts[1];
        let escrow = &accounts[2];
        let mint_a = &accounts[3];
        let mint_b = &accounts[4];
        let vault = &accounts[5];
        let taker_ata_a = &accounts[6];
        let taker_ata_b = &accounts[7];
        let maker_ata_b = &accounts[8];
        let system_program = &accounts[9];
        let token_program = &accounts[10];
        let rent = &accounts[11];

        // 基本账户检查
        SignerAccount::check(taker)?;
        ProgramAccount::check(escrow, &ID)?; // 明确检查程序ID
        MintInterface::check(mint_a)?;
        MintInterface::check(mint_b)?;
        AssociatedTokenAccount::check(taker_ata_b, taker, mint_b, token_program)?;
        AssociatedTokenAccount::check(vault, escrow, mint_a, token_program)?;
        TokenAccount::check(vault, token_program)?; // 验证 vault 是合法 token 账户

        Ok(Self {
            taker,
            maker,
            escrow,
            mint_a,
            mint_b,
            vault,
            taker_ata_a,
            taker_ata_b,
            maker_ata_b,
            system_program,
            token_program,
            rent,
        })
    }
}

/// Take 指令结构
pub struct Take<'a> {
    pub accounts: TakeAccounts<'a>,
}

impl<'a> Take<'a> {
    /// 从账户创建 Take 指令
    pub fn try_from_accounts(accounts: &'a [AccountView]) -> Result<Self, ProgramError> {
        let accounts = TakeAccounts::try_from_accounts(accounts)?;

        // 初始化必要的 ATA（如果不存在）
        AssociatedTokenAccount::init_if_needed(
            accounts.taker_ata_a,
            accounts.mint_a,
            accounts.taker,
            accounts.taker,
            accounts.system_program,
            accounts.token_program,
            accounts.rent,
        )?;

        AssociatedTokenAccount::init_if_needed(
            accounts.maker_ata_b,
            accounts.mint_b,
            accounts.taker,
            accounts.maker,
            accounts.system_program,
            accounts.token_program,
            accounts.rent,
        )?;

        Ok(Self { accounts })
    }

    /// 处理指令
    pub fn process(&mut self) -> ProgramResult {
        // 读取 escrow 状态
        let data = self.accounts.escrow.try_borrow()?;
        let escrow = Escrow::load(&data)?;

        // ========== 核心修复：正确验证 PDA ==========
        // 1. 统一类型转换（Address → Pubkey）
        let program_pubkey = Pubkey::new(ID.as_ref());
        let maker_pubkey = Pubkey::new(self.accounts.maker.address().as_ref());
        let escrow_pubkey = Pubkey::new(self.accounts.escrow.address().as_ref());

        // 2. 构造和创建时完全一致的种子（关键！长度/顺序必须和创建 escrow 时一致）
        // 注意：种子数组里不能包含 bump，bump 是 create_with_seed 的返回值
        let seed_bytes = escrow.seed.to_le_bytes();
        let seeds = &[
            b"escrow",             // 固定前缀
            maker_pubkey.as_ref(), // 创建者地址（&[u8]）
            &seed_bytes[..],       // seed 字节（确保长度和创建时一致）
        ];

        // 3. 验证 PDA（使用 try_find_program_address 替代 create_program_address）
        // try_find_program_address 会自动找合法的 bump，避免 "invalid address" 错误
        let (calculated_escrow_key, calculated_bump) =
            Pubkey::try_find_program_address(seeds, &program_pubkey)
                .ok_or(ProgramError::InvalidSeeds)?;

        // 4. 验证 bump 和地址都匹配（双重校验）
        if calculated_escrow_key != escrow_pubkey || calculated_bump != escrow.bump {
            return Err(ProgramError::InvalidProgramAddress);
        }

        // 5. 构造正确的签名种子（包含 bump）
        let bump_bytes = [escrow.bump];
        let escrow_seeds = [
            Seed::from(b"escrow"),
            Seed::from(maker_pubkey.as_ref()),
            Seed::from(&seed_bytes),
            Seed::from(&bump_bytes), // bump 作为最后一个种子
        ];
        let signer = Signer::from(&escrow_seeds);

        // ========== 后续业务逻辑 ==========
        // 获取 vault 余额并验证不为零
        let vault_token_account = TokenAccount::from_account_info(self.accounts.vault)?;
        let amount = vault_token_account.amount()?;
        if amount == 0 {
            return Err(ProgramError::InsufficientFunds);
        }

        // 保存 receive 值，释放 data
        let receive_amount = escrow.receive;
        drop(data);

        // 1. 从 Vault 转移所有 Token A 到 Taker (PDA 签名)
        Transfer {
            from: self.accounts.vault,
            to: self.accounts.taker_ata_a,
            authority: self.accounts.escrow,
            amount,
        }
        .invoke_signed(&[signer.clone()])?;

        // 2. 验证 vault 余额为空
        let updated_vault = TokenAccount::from_account_info(self.accounts.vault)?;
        if updated_vault.amount()? != 0 {
            return Err(ProgramError::TokenAccountNotEmpty);
        }

        // 3. 关闭 Vault（租金返还给 maker）
        CloseAccount {
            account: self.accounts.vault,
            destination: self.accounts.maker,
            authority: self.accounts.escrow,
        }
        .invoke_signed(&[signer.clone()])?;

        // 4. 从 Taker 转移 Token B 到 Maker
        Transfer {
            from: self.accounts.taker_ata_b,
            to: self.accounts.maker_ata_b,
            authority: self.accounts.taker,
            amount: receive_amount,
        }
        .invoke()?;

        // 5. 关闭 Escrow 账户
        ProgramAccount::close(
            self.accounts.escrow,
            self.accounts.maker,
            self.accounts.system_program,
        )?;

        Ok(())
    }
}

/// take 指令入口点
pub fn take(accounts: &[AccountView]) -> ProgramResult {
    let mut take_ix = Take::try_from_accounts(accounts)?;
    take_ix.process()
}
