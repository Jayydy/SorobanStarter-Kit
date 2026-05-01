# Security Checklist

## Contract Security Patterns

All Soroban Starter Kit templates include the following security patterns. Use this checklist when developing new contracts.

## ✅ Pre-Flight Checks

- [ ] **Admin Initialization Guard** - Contract prevents re-initialization
  ```rust
  if Persistent::has(&env, &StorageKey::Admin) {
      panic!("Already initialized");
  }
  ```

- [ ] **Zero Address Validation** - Rejects invalid addresses
  ```rust
  if to == Address::zero() {
      panic!("Cannot transfer to zero address");
  }
  ```

- [ ] **Parameter Validation** - All inputs are validated
  ```rust
  if amount <= 0 {
      panic!("Amount must be positive");
  }
  ```

## ✅ Authorization

- [ ] **Auth Requirement** - State-mutating functions require auth
  ```rust
  env.require_auth(&caller);
  ```

- [ ] **Admin Checks** - Admin-only operations verified
  ```rust
  require_admin(&env, &caller);
  ```

- [ ] **Role-Based Access** - Complex permissions use roles
  ```rust
  require_role(&env, Role::Manager, &caller);
  ```

## ✅ Arithmetic Safety

- [ ] **Overflow Protection** - Using checked arithmetic
  ```rust
  let new_balance = current.checked_add(amount)
      .ok_or("Overflow")?;
  ```

- [ ] **Underflow Protection** - Verified sufficient balance
  ```rust
  let new_balance = current.checked_sub(amount)
      .ok_or("Insufficient balance")?;
  ```

- [ ] **No Integer Wrapping** - Avoid implicit modular arithmetic

## ✅ Storage Safety

- [ ] **Storage TTL Managed** - Temporary storage has appropriate TTL
- [ ] **No Unsafe Serialization** - All data properly serialized
- [ ] **Storage Consistency** - Related values updated together

## ✅ Event Emission

- [ ] **Events for State Changes** - All mutations emit events
  ```rust
  emit_transfer(&env, &from, &to, amount);
  ```

- [ ] **Event Data Complete** - Enough data for external tracking
- [ ] **Event Indexing** - Events are easily queryable

## ✅ Reentrancy Protection

- [ ] **No External Calls in Loop** - Avoid making external calls in loops
- [ ] **State Updated Before Calls** - Update state before cross-contract calls
- [ ] **Check-Effects-Interactions Pattern** - Verify state first, then call external contracts

## ✅ Testing

- [ ] **Unit Tests** - >90% code coverage
- [ ] **Error Cases Tested** - All error paths verified
- [ ] **Authorization Tests** - Unauthorized calls properly rejected
- [ ] **Integration Tests** - Contract interactions verified

## ✅ Documentation

- [ ] **Function Comments** - All public functions documented
- [ ] **Invariants Documented** - Contract invariants explained
- [ ] **Storage Structure** - Storage keys documented
- [ ] **Security Notes** - Security decisions explained

## ✅ Code Quality

- [ ] **Clippy Passes** - `cargo clippy` without warnings
- [ ] **Format Correct** - `cargo fmt` applied
- [ ] **No Unsafe Code** - Avoid unsafe blocks
- [ ] **Dependencies Audited** - Check dependency security

## Common Vulnerabilities to Avoid

### 1. Re-initialization Attack
```rust
// ❌ WRONG - Can be called multiple times
pub fn initialize(env: Env, admin: Address) {
    set_admin(&env, admin);
}

// ✅ CORRECT - Guard against re-initialization
pub fn initialize(env: Env, admin: Address) {
    if Persistent::has(&env, &StorageKey::Admin) {
        panic!("Already initialized");
    }
    set_admin(&env, admin);
}
```

### 2. Missing Authorization
```rust
// ❌ WRONG - No auth check
pub fn transfer(from: Address, to: Address, amount: i128) {
    update_balance(&from, -amount);
    update_balance(&to, amount);
}

// ✅ CORRECT - Require auth from sender
pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
    env.require_auth(&from);
    update_balance(&env, &from, -amount);
    update_balance(&env, &to, amount);
}
```

### 3. Integer Overflow
```rust
// ❌ WRONG - Can overflow silently
pub fn add_balance(balance: i128, amount: i128) -> i128 {
    balance + amount
}

// ✅ CORRECT - Use checked arithmetic
pub fn add_balance(balance: i128, amount: i128) -> Result<i128, &str> {
    balance.checked_add(amount).ok_or("Overflow")
}
```

### 4. Insufficient Validation
```rust
// ❌ WRONG - No validation
pub fn set_fee(fee: u64) {
    store_fee(fee);
}

// ✅ CORRECT - Validate inputs
pub fn set_fee(fee: u64) {
    if fee > MAX_FEE {
        panic!("Fee too high");
    }
    if fee == 0 {
        panic!("Fee cannot be zero");
    }
    store_fee(fee);
}
```

## Audit Checklist

Before deploying a contract:

- [ ] Security review completed
- [ ] All tests passing (>90% coverage)
- [ ] No unsafe code
- [ ] No clippy warnings
- [ ] Dependencies audited
- [ ] Code formatted with rustfmt
- [ ] Events properly emitted
- [ ] Storage keys documented
- [ ] Authorization checks in place
- [ ] No re-initialization vulnerabilities
- [ ] Arithmetic is checked
- [ ] Zero address validated
- [ ] External code review performed
- [ ] Testnet deployment successful

## Resources

- [Soroban Security Best Practices](https://soroban.stellar.org/docs/learn/security)
- [OWASP Smart Contract Top 10](https://owasp.org/www-community/vulnerabilities/)
- [Stellar Documentation](https://developers.stellar.org/)

## Reporting Security Issues

If you discover a security vulnerability, please report it responsibly to:

**security@stellar-oss.dev**

See [SECURITY.md](../SECURITY.md) for more details.
