# Examples

This directory contains example usage patterns for Soroban Starter Kit contracts.

## Available Examples

### token_usage.md
Simple example showing how to:
- Initialize a token contract
- Mint tokens
- Transfer tokens
- Check balances
- Deploy to testnet

## Running Examples

Most examples are in markdown format for documentation. To run actual contract examples:

```bash
# Build all contracts
cargo build --target wasm32-unknown-unknown --release

# Run contract tests (includes examples)
cargo test --all

# Run specific contract tests
cargo test -p token
cargo test -p escrow
```

## Example Structure

Each example demonstrates:
1. **Initialization** - Setting up the contract
2. **Basic Operations** - Core functionality
3. **Error Handling** - What happens on failure
4. **Events** - State changes emitted as events
5. **Testing** - How to verify behavior

## Creating Your Own Example

1. Create a new `.md` or `.rs` file in this directory
2. Document the pattern clearly
3. Include setup, usage, and expected output
4. Link to relevant contracts and documentation

## Quick Start

```bash
# Clone the repository
git clone https://github.com/stellar-oss/soroban-starter-kit.git
cd soroban-starter-kit

# Install dependencies
rustup target add wasm32-unknown-unknown

# Build all contracts
cargo build --target wasm32-unknown-unknown --release

# Run all tests
cargo test --all

# Run specific example
cargo test -p token test_transfer -- --nocapture
```

## More Information

- See [../docs/](../docs/) for comprehensive guides
- See [../README.md](../README.md) for project overview
- See individual contract directories for detailed implementations
