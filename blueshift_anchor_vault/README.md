# Blueshift Anchor Vault

This is a simple Vault program built on the Solana Anchor framework, allowing users to deposit and withdraw SOL.

## Features

- **Deposit**: Deposit SOL into a PDA vault derived from the user's public key
- **Withdraw**: Withdraw all SOL from the vault back to the user's account

## Installation and Setup

### Install Solana Development Skill

First, install the Solana development skill into the opencode directory:

```bash
git clone https://github.com/solana-foundation/solana-dev-skill solana-dev-skill
cp -rf solana-dev-skill/skill ~/.config/opencode/skill/solana-dev
```

### Complete the Blueshift Anchor Vault Challenge

Use the installed solana-dev skill to complete the following challenge:

1. Visit the challenge page: https://learn.blueshift.gg/zh-CN/challenges/anchor-vault
2. Use the solana-dev skill to implement or refine the vault program according to the challenge requirements

```
First read https://learn.blueshift.gg/zh-CN/challenges/anchor-vault, then use solana-dev skill to complete it.
```

3. Ensure the program meets the challenge specifications, including correct deposit and withdrawal logic

### Find the .so File and Submit

The file is located at:

```
target/deploy/blueshift_anchor_vault.so
```

## Program Description

The Vault program uses a Program Derived Address (PDA) to store funds, with each user allowed only one vault. The program includes basic validation but is intended for educational purposes only.
