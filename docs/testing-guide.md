/// Testing Guide

# Testing Guide

## Overview

The Soroban Starter Kit provides comprehensive testing utilities and best practices for testing Soroban contracts.

## Quick Start

```rust
#[cfg(test)]
mod tests {
    use soroban_kit_testing::*;
    use super::*;

    #[test]
    fn test_mint() {
        let mut env = TestEnv::new();
        let admin = test_address(&env.env(), 0);
        let user = test_address(&env.env(), 1);
        
        // Initialize contract
        // Mint tokens
        // Assert results
    }
}
```

## Test Utilities

### TestEnv

```rust
let env = TestEnv::new();
let inner = env.env();

env.advance_ledger(10);
env.set_timestamp(1234567890);
```

### Test Addresses

```rust
let admin = test_address(&env, 0);
let user1 = test_address(&env, 1);
let user2 = test_address(&env, 2);

// Or use factory
let addrs = TestAddresses::new(&env, 10);
let admin = addrs.admin().unwrap();
let user = addrs.user(0).unwrap();
```

### Assertions

```rust
use soroban_kit_testing::*;

assert_eq_value(actual, expected);
assert_balance_changed(100, 150, 50);
assert_balance_positive(balance);
assert_balance_zero(balance);
assert_error(result, "Expected error message");
```

## Writing Tests

### Test Structure

Follow the Arrange-Act-Assert pattern:

```rust
#[test]
fn test_transfer() {
    // ARRANGE: Set up test environment and contracts
    let env = TestEnv::new();
    let admin = test_address(&env.env(), 0);
    let user1 = test_address(&env.env(), 1);
    let user2 = test_address(&env.env(), 2);
    
    // Initialize contract
    contract.initialize(&env.env(), admin.clone(), "Token", "TKN", 18);
    
    // Mint initial tokens
    contract.mint(&env.env(), user1.clone(), 1000_000_000_000_000_000);
    
    // ACT: Execute the behavior being tested
    contract.transfer(&env.env(), user1.clone(), user2.clone(), 100_000_000_000_000_000);
    
    // ASSERT: Verify the results
    assert_eq!(
        contract.balance(&env.env(), user1.clone()),
        900_000_000_000_000_000
    );
    assert_eq!(
        contract.balance(&env.env(), user2.clone()),
        100_000_000_000_000_000
    );
}
```

### Authorization Tests

```rust
#[test]
fn test_only_admin_can_mint() {
    let env = TestEnv::new();
    let admin = test_address(&env.env(), 0);
    let attacker = test_address(&env.env(), 1);
    let user = test_address(&env.env(), 2);
    
    contract.initialize(&env.env(), admin, "Token", "TKN", 18);
    
    // Attempt to mint as non-admin should fail
    let result = contract.mint(&env.env(), user, 1000);
    
    assert_error(result, "Unauthorized");
}
```

### Time-Based Tests

```rust
#[test]
fn test_timelock_release() {
    let mut env = TestEnv::new();
    let beneficiary = test_address(&env.env(), 0);
    
    // Lock funds for 1000 ledgers
    timelock.lock_funds(&env.env(), beneficiary.clone(), 1000, 1000);
    
    // Try to release too early - should fail
    let result = timelock.release(&env.env(), beneficiary.clone());
    assert_error(result, "Not yet released");
    
    // Advance time past lock period
    env.advance_ledger(1100);
    
    // Now release should succeed
    let result = timelock.release(&env.env(), beneficiary);
    assert!(result.is_ok());
}
```

### Error Case Testing

```rust
#[test]
fn test_insufficient_balance() {
    let env = TestEnv::new();
    let from = test_address(&env.env(), 0);
    let to = test_address(&env.env(), 1);
    
    contract.initialize(...);
    
    // User has no balance
    let result = contract.transfer(&env.env(), from, to, 1000);
    
    assert_error(result, "Insufficient balance");
}
```

## Test Coverage

### Coverage Target

- **Minimum:** 80% line coverage
- **Recommended:** >90% line coverage
- **Critical code:** 100% coverage

### Running Coverage

```bash
# Install tarpaulin
cargo install cargo-tarpaulin

# Generate coverage report
cargo tarpaulin --workspace --out Html

# View report
open tarpaulin-report.html
```

## Running Tests

```bash
# Run all tests
cargo test

# Run specific contract tests
cargo test -p token

# Run with output
cargo test -- --nocapture

# Run single test
cargo test test_transfer -- --exact

# Run tests in parallel (default)
cargo test -- --test-threads=4

# Run tests sequentially
cargo test -- --test-threads=1
```

## Test Performance

### Optimization Tips

1. **Reuse environments** - Create once, use multiple times
2. **Batch operations** - Group related operations
3. **Minimal state** - Only set up what tests need
4. **Cache values** - Avoid redundant reads

### Slow Test Warning

If tests take >1 second:
- Check for unnecessary state setup
- Look for inefficient loops
- Review storage operations
- Verify parallelism settings

## Fuzz Testing

For complex contracts, consider fuzz testing:

```bash
# Install cargo-fuzz
cargo install cargo-fuzz

# Create fuzz target
cargo fuzz add my_target

# Run fuzz tests (nightly required)
rustup override set nightly
cargo +nightly fuzz run my_target
```

## Common Testing Mistakes

### ❌ Not Testing Authorization

```rust
// ❌ WRONG - Doesn't verify authorization is required
#[test]
fn test_mint() {
    let env = TestEnv::new();
    contract.mint(&env, user, amount);
}

// ✅ CORRECT - Tests both authorized and unauthorized cases
#[test]
fn test_only_admin_can_mint() {
    let env = TestEnv::new();
    let admin = test_address(&env, 0);
    let attacker = test_address(&env, 1);
    
    contract.initialize(&env, admin.clone(), ...);
    
    // Admin can mint
    contract.mint(&env, admin.clone(), amount);
    
    // Attacker cannot
    let result = contract.mint(&env, attacker, amount);
    assert_error(result, "Unauthorized");
}
```

### ❌ Not Testing Error Cases

```rust
// ❌ WRONG - Only tests happy path
#[test]
fn test_transfer() {
    contract.transfer(user1, user2, 100);
}

// ✅ CORRECT - Tests error cases too
#[test]
fn test_transfer_success() {
    contract.transfer(user_with_balance, recipient, 100);
    assert_eq!(contract.balance(user_with_balance), original - 100);
}

#[test]
fn test_transfer_insufficient_balance() {
    let result = contract.transfer(user_with_no_balance, recipient, 100);
    assert_error(result, "Insufficient balance");
}
```

### ❌ Flaky Tests

```rust
// ❌ WRONG - Depends on timing or randomness
#[test]
fn test_timer() {
    env.advance_ledger(rand(0, 1000));
    // ...
}

// ✅ CORRECT - Deterministic and reproducible
#[test]
fn test_timer() {
    env.advance_ledger(1000);  // Fixed value
    // ...
}
```

## Resources

- [Testing Best Practices](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Soroban Test Examples](https://soroban.stellar.org/docs/learn/testing)
- [Property-Based Testing](https://docs.rs/proptest/latest/proptest/)

See also:
- [Security Checklist](security-checklist.md)
- [Storage Guide](storage-guide.md)
