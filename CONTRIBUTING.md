# Contribution Guidelines

## Getting Started

1. Clone the repository
2. Install Rust 1.76+ and WASM target
3. Read this guide

## Development Workflow

### Setting up your environment

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install WASM target
rustup target add wasm32-unknown-unknown

# Clone and enter repo
git clone https://github.com/stellar-oss/soroban-starter-kit.git
cd soroban-starter-kit
```

### Making changes

```bash
# Create a feature branch
git checkout -b feature/my-feature

# Make your changes
# ...

# Run tests locally
cargo test

# Format code
cargo fmt --all

# Run linter
cargo clippy --all-targets --all-features

# Push to your fork
git push origin feature/my-feature
```

## Adding a New Contract Template

To add a new contract template:

1. **Create directory structure**
   ```bash
   mkdir -p contracts/my-contract/src
   mkdir -p contracts/my-contract/tests
   ```

2. **Create Cargo.toml**
   ```toml
   [package]
   name = "my-contract"
   version.workspace = true
   edition.workspace = true
   
   [lib]
   crate-type = ["cdylib", "rlib"]
   
   [dependencies]
   soroban-sdk = "21.0"
   soroban-kit-storage = { path = "../../crates/soroban-kit-storage" }
   
   [dev-dependencies]
   soroban-kit-testing = { path = "../../crates/soroban-kit-testing" }
   ```

3. **Implement contract in src/lib.rs**
   - Follow security patterns from security-checklist.md
   - Include comprehensive comments
   - Add TODO comments for future developers

4. **Add tests**
   - Aim for >90% code coverage
   - Test all error cases
   - Test authorization checks

5. **Create documentation**
   - Create `docs/templates/MY_CONTRACT.md`
   - Document all public functions
   - Explain security considerations

6. **Update workspace Cargo.toml**
   ```toml
   members = [
       # ... existing members
       "contracts/my-contract",
   ]
   ```

7. **Run audit**
   ```bash
   cargo test
   cargo clippy --all-targets
   cargo fmt --all
   ```

8. **Create PR** with:
   - Description of template
   - Security considerations
   - Example usage
   - Link to documentation

## Code Standards

### Naming Conventions

- Modules: `snake_case`
- Types: `PascalCase`
- Functions: `snake_case`
- Constants: `UPPER_SNAKE_CASE`

### Documentation

- All public items must have doc comments
- Use examples in doc comments where helpful
- Document panics and errors

```rust
/// Transfer tokens from sender to recipient
/// 
/// # Arguments
/// * `from` - Source account
/// * `to` - Destination account
/// * `amount` - Tokens to transfer
/// 
/// # Panics
/// Panics if sender doesn't have sufficient balance
pub fn transfer(from: Address, to: Address, amount: i128) {
    // ...
}
```

### Testing

- Test file location: `contracts/name/tests/` or module `tests` submodule
- Test naming: `test_<functionality>`
- Coverage target: >90%

```rust
#[test]
fn test_transfer_updates_balances() {
    // Arrange
    let env = TestEnv::new();
    // ...
    
    // Act
    contract.transfer(from, to, amount);
    
    // Assert
    assert_eq!(contract.balance(from), expected_balance);
}
```

### Security

- Use checked arithmetic for all numbers
- Always require auth for state-mutating operations
- Validate all inputs
- Emit events for all state changes
- Document assumptions and invariants

## Pull Request Process

1. **Update documentation** if needed
2. **Add tests** for new functionality
3. **Run full test suite** locally
4. **Create PR** with clear description
5. **Address review feedback**
6. **Get approval** from maintainers

### PR Template

```markdown
## Description
Brief description of changes

## Type
- [ ] Bug fix
- [ ] New feature
- [ ] Enhancement
- [ ] Documentation
- [ ] New template

## Security Considerations
Any security implications?

## Testing
How was this tested?

## Checklist
- [ ] Tests pass
- [ ] Code formatted with rustfmt
- [ ] No clippy warnings
- [ ] >90% test coverage
- [ ] Documentation updated
- [ ] Security checklist reviewed
```

## Issues and Discussions

- **Bug reports:** Use GitHub Issues with details about reproduction
- **Feature requests:** Propose on GitHub Discussions first
- **Questions:** Ask on GitHub Discussions

## Code of Conduct

See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)

## License

By contributing, you agree that your contributions will be licensed under Apache 2.0.

## Questions?

- 📖 Read the [README](README.md)
- 📚 Check [documentation](docs/)
- 💬 Ask on [GitHub Discussions](https://github.com/stellar-oss/soroban-starter-kit/discussions)
- 🐛 Report issues on [GitHub Issues](https://github.com/stellar-oss/soroban-starter-kit/issues)

Thank you for contributing! 🎉
