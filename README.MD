# Stablecoin on Solana (Backend Only)

## 📌 Overview
This project implements a **stablecoin program on Solana** using **Rust + Anchor**.
It provides backend smart contract logic for:

- Minting and burning the stablecoin
- Collateralized deposits & withdrawals
- Transfer between accounts
- Checking balances and supply

⚠️ **Note:** This repository does **not** include a frontend. Interaction is done via CLI commands or scripts.

---

## ✨ Features
- Stablecoin minting and burning
- Collateral management logic
- On-chain storage of balances and supply
- Written in **Rust** with **Anchor framework**
- Deployable to **local validator, devnet, or mainnet-beta**

---

## 🛠 Tech Stack
- **Rust** (on-chain program)
- **Anchor** (smart contract framework)
- **Solana CLI** (deployment & interaction)

---

## 🚀 Getting Started

### 1️⃣ Prerequisites
Make sure you have the following installed:
- [Rust](https://www.rust-lang.org/) (nightly recommended)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli)
- [Anchor](https://book.anchor-lang.com/chapter_2/installation.html)

Verify versions:
```bash
solana --version
anchor --version
rustc --version
```

---

### 3️⃣ Start Local Validator
Run Solana local test validator:
```bash
solana-test-validator
```

(Open a new terminal window for the next steps.)

---

### 4️⃣ Build & Deploy Program
```bash
anchor build
anchor deploy
```

This will compile the smart contract and deploy it to your configured Solana cluster (default: localnet).

---

### 5️⃣ Run Migrations
```bash
anchor migrate
```

---

### 6️⃣ Test the Program
Run tests to verify functionality:
```bash
anchor test
```

---


## 📖 Usage
Interact with the stablecoin program using:
- `anchor test` for automated tests
- `solana program invoke` for manual calls
- Custom scripts (e.g., TypeScript/JavaScript clients)

---

## ⚡ Deployment to Devnet
```bash
solana config set --url devnet
anchor build
anchor deploy
```
