# Macros Documentation

## Overview

The `soroban-kit-macros` crate provides procedural macros to reduce boilerplate in Soroban contract development.

## Available Macros

### #[admin_only]

Automatic admin authorization check.

**Usage:**
```rust
#[admin_only]
pub fn set_fee(env: Env, new_fee: u64) {
    // Function body - automatically checked for admin role
}
```

**Generated Code:**
```rust
pub fn set_fee(env: Env, new_fee: u64) {
    require_admin(&env, &env.invoker());
    // Function body
}
```

### #[role_required("RoleName")]

Automatic role-based authorization check.

**Usage:**
```rust
#[role_required("Manager")]
pub fn update_config(env: Env, new_config: Config) {
    // Function body
}
```

### #[storage_key]

Type-safe storage accessor generation.

**Usage:**
```rust
#[storage_key]
pub enum StorageKey {
    Admin,
    Balance(Address),
    Config,
}
```

**Generated helpers:**
```rust
Persistent::get(&env, &StorageKey::Admin)
Persistent::set(&env, &StorageKey::Admin, &new_admin)
```

### #[emit_event]

Automatic event emission.

**Usage:**
```rust
#[emit_event]
pub fn transfer_event(env: &Env, from: Address, to: Address, amount: i128) {
    // Fields automatically published as event
}
```

### #[checked_arithmetic]

Overflow protection for arithmetic operations.

**Usage:**
```rust
#[checked_arithmetic]
pub fn add_balance(account: Address, amount: i128) -> Result<i128, Error> {
    let current = get_balance(account);
    Ok(current + amount)  // Auto-converted to checked_add
}
```

## Benefits

- **Reduced Boilerplate:** Less repetitive authorization/storage code
- **Consistency:** Enforces patterns across all contracts
- **Safety:** Automatic overflow protection and authorization checks
- **Readability:** Intent is clear from macro name

## Examples

See the contract templates in `contracts/` for real usage examples.

### Token Contract Example

```rust
use soroban_kit_macros::{admin_only, storage_key};

#[storage_key]
pub enum StorageKey {
    Admin,
    TotalSupply,
    Balance(Address),
}

#[admin_only]
pub fn mint(env: Env, to: Address, amount: i128) {
    // Admin authorization automatically checked
    let current = Persistent::get(&env, &StorageKey::Balance(to)).unwrap_or(0);
    Persistent::set(&env, &StorageKey::Balance(to), &(current + amount));
}
```

## Implementation Details

Each macro:
1. Parses the input Rust code using `syn`
2. Analyzes the structure
3. Generates additional code using `quote`
4. Returns the modified code as tokens

See `crates/soroban-kit-macros/src/lib.rs` for implementation.
