# 🧱 Soroban Starter Kit

> **Production-ready Soroban smart contract templates, shared macros, and developer tooling — the fastest path from idea to deployed Stellar contract.**

[![Build Status](https://img.shields.io/github/actions/workflow/status/stellar-oss/soroban-starter-kit/ci.yml?branch=main&style=flat-square&logo=github)](https://github.com/stellar-oss/soroban-starter-kit/actions)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache%202.0-blue?style=flat-square)](LICENSE)
[![Version](https://img.shields.io/github/v/release/stellar-oss/soroban-starter-kit?style=flat-square)](https://github.com/stellar-oss/soroban-starter-kit/releases)
[![Rust](https://img.shields.io/badge/Rust-1.76%2B-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Soroban SDK](https://img.shields.io/badge/Soroban%20SDK-21.x-blueviolet?style=flat-square)](https://soroban.stellar.org)
[![Coverage](https://img.shields.io/codecov/c/github/stellar-oss/soroban-starter-kit?style=flat-square)](https://codecov.io/gh/stellar-oss/soroban-starter-kit)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square)](CONTRIBUTING.md)
[![Status: Beta](https://img.shields.io/badge/Status-Beta-orange?style=flat-square)]()

---

## 📖 Overview

**Soroban Starter Kit** is the canonical open-source template library and shared tooling layer for building Soroban smart contracts on Stellar. It provides a curated collection of battle-tested contract templates — from token standards to governance and escrow — alongside shared Rust macros, storage abstractions, and a powerful CLI scaffold tool that spins up new contract projects in seconds.

Whether you're building your first Soroban contract or architecting a complex DeFi protocol, Soroban Starter Kit eliminates boilerplate, enforces security best practices from day one, and provides a consistent foundation used across the entire Stellar OSS project ecosystem.

---

## ✨ Key Features

- 🗂 **Template Library** — 12+ production-grade contract templates (token, escrow, multisig, DAO voting, vesting, DEX pool, oracle, NFT, and more)
- 🔧 **Shared Rust Macros** — Common procedural macros for access control, storage typing, event emission, and error handling
- 🏗 **CLI Scaffold Tool** — `soroban-kit init` generates a complete contract project from any template in seconds
- 📦 **Storage Abstractions** — Type-safe persistent and temporary storage helpers with TTL management
- 🛡 **Security Patterns** — Built-in reentrancy guards, integer overflow protection, and admin role patterns
- 🧪 **Test Harness Utilities** — Shared test helpers, mock environments, and address factories for fast unit testing
- 📡 **Event Standards** — Consistent event schema definitions for cross-contract composability
- 🔄 **Upgrade Patterns** — Safe contract upgrade flows with migration helpers
- 📖 **Annotated Source** — Every template is thoroughly commented explaining design decisions

---

## 🛠 Tech Stack

| Layer | Technology |
|---|---|
| Smart Contracts | Rust · Soroban SDK 21.x |
| Macros | Rust procedural macros (`proc-macro2`, `quote`, `syn`) |
| Testing | Soroban Test Harness · `cargo test` · `cargo-fuzz` |
| CLI Tool | Rust · `clap` · `handlebars` (templating) |
| Contract Deployment | `stellar-cli` |
| Linting | `clippy` · `rustfmt` |
| CI/CD | GitHub Actions |

---

## 🗂 Project Structure

```
soroban-starter-kit/
│
├── contracts/                          # Contract template library
│   ├── token/                          # SEP-41 compatible fungible token
│   │   ├── src/
│   │   │   ├── lib.rs                  # Contract entry points
│   │   │   ├── storage.rs
│   │   │   ├── admin.rs
│   │   │   └── events.rs
│   │   ├── tests/
│   │   └── Cargo.toml
│   │
│   ├── escrow/                         # Two-party conditional escrow
│   ├── multisig/                       # M-of-N multisignature wallet
│   ├── timelock/                       # Time-locked fund release
│   ├── vesting/                        # Token vesting schedule
│   ├── dao-voting/                     # On-chain DAO governance voting
│   ├── nft/                            # Non-fungible token (SEP-compatible)
│   ├── oracle/                         # Price oracle consumer template
│   ├── dex-pool/                       # Simple AMM liquidity pool
│   ├── staking/                        # Token staking with rewards
│   ├── access-control/                 # Role-based access control
│   └── upgradeable/                    # Safe upgradeable contract pattern
│
├── crates/
│   ├── soroban-kit-macros/             # Procedural macros crate
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── access_control.rs      # #[admin_only] and #[role_required] macros
│   │   │   ├── storage.rs             # #[storage_key] typed storage macros
│   │   │   └── events.rs              # #[emit_event] macro
│   │   └── Cargo.toml
│   │
│   ├── soroban-kit-storage/            # Storage abstraction helpers
│   │   └── src/
│   │       ├── persistent.rs
│   │       ├── temporary.rs
│   │       └── instance.rs
│   │
│   └── soroban-kit-testing/            # Test harness utilities
│       └── src/
│           ├── env.rs                  # Test environment factory
│           ├── addresses.rs            # Test address generators
│           └── assertions.rs          # Contract assertion helpers
│
├── cli/                                # soroban-kit CLI scaffold tool
│   ├── src/
│   │   ├── commands/
│   │   │   ├── init.rs                 # Project scaffolding
│   │   │   ├── add.rs                  # Add template to existing project
│   │   │   └── audit.rs               # Basic security pattern checks
│   │   └── main.rs
│   └── Cargo.toml
│
├── docs/
│   ├── templates/                      # Per-template documentation
│   ├── macros.md
│   ├── storage-guide.md
│   └── security-checklist.md
│
├── examples/                           # Minimal usage examples
├── .github/workflows/
├── Cargo.toml                          # Workspace manifest
└── README.md
```

---

## 🏗 Architecture Overview

```
┌────────────────────────────────────────────┐
│         Your Soroban Contract Project      │
│                                            │
│  use soroban_kit_macros::admin_only;       │
│  use soroban_kit_storage::Persistent;      │
└─────────────────────┬──────────────────────┘
                      │
┌─────────────────────▼──────────────────────┐
│           Soroban Starter Kit              │
│                                            │
│  ┌──────────────┐  ┌────────────────────┐  │
│  │    Macros    │  │  Storage Abstracts │  │
│  └──────────────┘  └────────────────────┘  │
│  ┌──────────────┐  ┌────────────────────┐  │
│  │  Templates   │  │  Testing Utilities │  │
│  └──────────────┘  └────────────────────┘  │
└─────────────────────┬──────────────────────┘
                      │
              Soroban SDK 21.x
              Stellar Network
```

---

## 🔗 Inter-Project Dependencies

Soroban Starter Kit is a **foundational dependency** — it is consumed by other projects but has no internal project dependencies itself.

| Consumer | Type | Repository | Usage |
|---|---|---|---|
| `StellarEscrow Protocol` | Internal | `stellar-oss/stellar-escrow-protocol` | Contract scaffolding & shared macros |
| `AnchorForge` | Internal | `stellar-oss/anchorforge` | Optional Soroban contract extensions |
| Community Projects | External | Various | Public template library usage |
| `soroban-sdk` | External (Peer) | Stellar | Core Soroban contract SDK |
| `stellar-cli` | External | Stellar Dev Tools | Contract deployment |

---

## ✅ Prerequisites

- **Rust** `>= 1.76` (stable channel)
- **`wasm32-unknown-unknown` target** — `rustup target add wasm32-unknown-unknown`
- **stellar-cli** `>= 20.x` — [Install guide](https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli)
- **cargo-expand** (optional, for macro debugging) — `cargo install cargo-expand`

```bash
# Verify Rust version
rustc --version

# Install WASM target
rustup target add wasm32-unknown-unknown

# Install stellar-cli
cargo install --locked stellar-cli --features opt
stellar --version
```

---

## 🚀 Installation & Setup

### Using the CLI (Recommended)

```bash
# Install soroban-kit CLI
cargo install soroban-kit-cli

# Scaffold a new contract project from a template
soroban-kit init my-token-contract --template token
soroban-kit init my-escrow --template escrow

cd my-token-contract
cargo build --target wasm32-unknown-unknown --release
```

### Using Templates Directly

```bash
# Clone the repository
git clone https://github.com/stellar-oss/soroban-starter-kit.git

# Copy a template to your project
cp -r soroban-starter-kit/contracts/token my-token-contract
cd my-token-contract

# Build
cargo build --target wasm32-unknown-unknown --release
```

### As a Crate Dependency

Add to your contract's `Cargo.toml`:

```toml
[dependencies]
soroban-kit-macros = { git = "https://github.com/stellar-oss/soroban-starter-kit", version = "0.x" }
soroban-kit-storage = { git = "https://github.com/stellar-oss/soroban-starter-kit", version = "0.x" }

[dev-dependencies]
soroban-kit-testing = { git = "https://github.com/stellar-oss/soroban-starter-kit", version = "0.x" }
```

---

## 💡 Usage Examples

### Access Control Macro

```rust
use soroban_kit_macros::admin_only;
use soroban_sdk::{contract, contractimpl, Env, Address};

#[contract]
pub struct MyContract;

#[contractimpl]
impl MyContract {
    #[admin_only]  // Automatically checks admin role from storage
    pub fn set_fee(env: Env, new_fee: u64) {
        storage::set_fee(&env, new_fee);
    }
}
```

### Type-Safe Storage

```rust
use soroban_kit_storage::Persistent;

#[storage_key]
pub enum StorageKey {
    Admin,
    Balance(Address),
    Config,
}

// Usage in contract
let balance: i128 = Persistent::get(&env, &StorageKey::Balance(user.clone()))
    .unwrap_or(0);
Persistent::set(&env, &StorageKey::Balance(user), &(balance + amount));
```

### Test Harness

```rust
#[cfg(test)]
mod tests {
    use soroban_kit_testing::{TestEnv, test_address};
    use super::*;

    #[test]
    fn test_transfer() {
        let env = TestEnv::default();
        let admin = test_address(&env, 0);
        let user = test_address(&env, 1);
        let contract_id = env.register_contract(None, MyContract);
        // ... test logic
    }
}
```

---

## 📜 Available Scripts

| Script | Description |
|---|---|
| `cargo build` | Build the workspace |
| `cargo build --target wasm32-unknown-unknown --release` | Build WASM contracts |
| `cargo test` | Run all tests |
| `cargo test -p token` | Test a specific template |
| `cargo clippy` | Lint all crates |
| `cargo fmt` | Format all code |
| `cargo +nightly fuzz run <target>` | Run fuzz tests |
| `soroban-kit init <name> --template <tpl>` | Scaffold new project |
| `soroban-kit add <template>` | Add template to existing project |
| `soroban-kit audit` | Run security pattern checks |

---

## 🧪 Testing

```bash
# All workspace tests
cargo test

# Specific contract template
cargo test -p escrow -- --nocapture

# Fuzz testing (nightly required)
rustup override set nightly
cargo fuzz run token_fuzz -- -max_total_time=120

# Coverage (with cargo-tarpaulin)
cargo tarpaulin --workspace --out Html
```

---

## 🔒 Security Patterns Built Into Templates

All templates include:

- ✅ **Admin role initialization guard** — Prevents re-initialization attacks
- ✅ **Integer overflow checks** — Using Rust's checked arithmetic
- ✅ **Authorization validation** — `env.require_auth(&caller)` on all state-mutating functions
- ✅ **Zero-address checks** — Rejects empty/invalid addresses
- ✅ **Event emission** — All state changes emit auditable events
- ✅ **Storage TTL management** — Proper persistent/temporary storage lifetimes

---

## 🚢 Deployment

```bash
# Deploy a contract to testnet
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/my_contract.wasm \
  --source <account> \
  --network testnet

# Invoke an entry point
stellar contract invoke \
  --id <contract_id> \
  --network testnet \
  -- initialize \
  --admin <admin_address>
```

---

## 🤝 Contributing

Contributions of new contract templates are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md). New templates should:
- Pass `soroban-kit audit` checks
- Include comprehensive tests with >90% coverage
- Include template documentation in `docs/templates/`
- Follow the existing naming and module structure conventions

---

## 📋 Code of Conduct

See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Report issues to **conduct@stellar-oss.dev**.

---

## 📄 License

Licensed under the **Apache License 2.0** — see [LICENSE](LICENSE).

> **Why Apache 2.0?** Smart contract template libraries need to be usable in all downstream projects — commercial, OSS, and research — without license friction. Apache 2.0's patent grant is particularly important for contract-layer infrastructure.

---

## 🙏 Acknowledgments

- [Stellar Development Foundation](https://stellar.org) — Soroban SDK and documentation
- [Soroban Examples](https://github.com/stellar/soroban-examples) — Reference implementations
- [OpenZeppelin Contracts](https://openzeppelin.com/contracts/) — Security pattern inspiration

---

## 🗺 Roadmap

- [ ] **v1.0** — 12 stable templates, CLI, macros crate, full test coverage
- [ ] **v1.1** — DEX pool templates (CLMM variant)
- [ ] **v1.2** — Cross-contract call patterns library
- [ ] **v1.3** — Formal verification integration with Certora
- [ ] **v2.0** — Template marketplace with community submissions

---

## 📝 Changelog

See [CHANGELOG.md](CHANGELOG.md).

---
