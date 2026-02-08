# Blueshift Anchor Vault

这是一个基于 Solana Anchor 框架的简单 Vault 程序，允许用户存入和提取 SOL。

## 功能特性

- **存入（Deposit）**: 将 SOL 存入由用户公钥派生的 PDA vault
- **提取（Withdraw）**: 从 vault 中提取所有 SOL 回用户账户

## 安装和设置

### 安装 Solana 开发技能

首先，将 Solana 开发技能安装到 opencode 的目录中：

```bash
git clone https://github.com/solana-foundation/solana-dev-skill solana-dev-skill
cp -rf solana-dev-skill/skill ~/.config/opencode/skill/solana-dev
```

### 完成 Blueshift Anchor Vault 挑战

使用安装的 solana-dev skill 完成以下挑战：

1. 访问挑战页面：https://learn.blueshift.gg/zh-CN/challenges/anchor-vault
2. 使用 solana-dev skill 按照挑战要求实现或完善 vault 程序
```
先读https://learn.blueshift.gg/zh-CN/challenges/anchor-vault，然后使用 solana-dev skill 完成。
```
3. 确保程序符合挑战规格，包括正确的存入和提取逻辑

### 找到 so 并提交
文件在：

```
target/deploy/blueshift_anchor_vault.so
```


## 程序说明

Vault 程序使用程序派生地址（PDA）来存储资金，每个用户只能有一个 vault。程序包含基本验证，但仅用于学习目的。
