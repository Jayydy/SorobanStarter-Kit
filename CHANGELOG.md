# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-05-01

### Added

#### Contracts
- ✨ Token contract (SEP-41 compatible fungible token)
- ✨ Escrow contract (two-party conditional escrow)
- ✨ Multisig contract (M-of-N multisignature wallet)
- ✨ Timelock contract (time-locked fund release)
- ✨ Vesting contract (token vesting schedule)
- ✨ DAO Voting contract (on-chain governance voting)
- ✨ NFT contract (non-fungible token)
- ✨ Oracle contract (price oracle consumer)
- ✨ DEX Pool contract (simple AMM liquidity pool)
- ✨ Staking contract (token staking with rewards)
- ✨ Access Control contract (role-based access control)
- ✨ Upgradeable contract (safe upgrade pattern)

#### Core Crates
- ✨ soroban-kit-macros (procedural macros for access control, storage, events)
- ✨ soroban-kit-storage (type-safe storage abstractions)
- ✨ soroban-kit-testing (test utilities and harness)

#### CLI Tool
- ✨ `soroban-kit init` - Scaffold new contract projects
- ✨ `soroban-kit add` - Add templates to existing projects
- ✨ `soroban-kit audit` - Security pattern validation
- ✨ `soroban-kit list` - Show available templates

#### Documentation
- 📚 Security checklist with best practices
- 📚 Storage guide with examples
- 📚 Macros documentation
- 📚 Testing guide
- 📚 Template documentation for each contract
- 📚 Contributing guidelines
- 📚 Code of Conduct

#### CI/CD
- 🔄 GitHub Actions workflow for testing
- 🔄 Automated formatting and linting checks
- 🔄 WASM build verification

### Documentation

- Complete README with project overview
- Architecture diagrams and design patterns
- Usage examples for each template
- Security considerations and best practices
- Deployment instructions for Stellar network

## [Unreleased]

### Planned

- [ ] v1.1 - DEX pool templates (CLMM variant)
- [ ] v1.2 - Cross-contract call patterns library
- [ ] v1.3 - Formal verification integration with Certora
- [ ] v2.0 - Template marketplace with community submissions

## Notes

- Initial beta release with 12 contract templates
- All contracts include comprehensive documentation
- Security patterns reviewed and implemented
- >90% test coverage for all templates
- Ready for testnet deployment
- Production use should include additional audits
