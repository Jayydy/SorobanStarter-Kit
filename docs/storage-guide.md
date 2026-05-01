# Storage Guide

## Overview

The `soroban-kit-storage` crate provides type-safe abstractions for Soroban storage operations.

## Storage Types

### Persistent Storage

Data persists indefinitely across ledger closures.

**Usage:**
```rust
use soroban_kit_storage::Persistent;

// Get value
let admin: Address = Persistent::get(&env, &StorageKey::Admin)?;

// Set value
Persistent::set(&env, &StorageKey::Admin, &new_admin);

// Remove value
Persistent::remove(&env, &StorageKey::Admin);

// Check existence
if Persistent::has(&env, &StorageKey::Admin) {
    // ...
}

// Get or insert default
let value = Persistent::get_or_insert(&env, &key, default_value);
```

**Use Cases:**
- Contract configuration
- User balances
- Admin addresses
- Contract state

### Temporary Storage

Data automatically cleaned up after a TTL (time-to-live) period.

**Usage:**
```rust
use soroban_kit_storage::Temporary;

// Set with TTL (in ledgers)
Temporary::set_with_ttl(&env, &key, &value, 1000);

// Get value
let value: Option<T> = Temporary::get(&env, &key);

// Update TTL
Temporary::set_ttl(&env, &key, 2000);

// Get remaining TTL
let ttl: Option<u32> = Temporary::get_ttl(&env, &key);

// Check if expired
if Temporary::is_expired(&env, &key) {
    // Value no longer available
}
```

**Use Cases:**
- Recent transaction cache
- Temporary session data
- Rate limiting counters
- Nonce tracking

### Instance Storage

Persists with the contract instance itself.

**Usage:**
```rust
use soroban_kit_storage::Instance;

let value: Option<T> = Instance::get(&env, &key);
Instance::set(&env, &key, &value);
Instance::remove(&env, &key);
```

**Use Cases:**
- Contract code references
- Static configuration

## Storage Key Design Patterns

### Enum-based Keys

```rust
#[derive(Serialize)]
pub enum StorageKey {
    Admin,
    TotalSupply,
    Balance(Address),
    Allowance(Address, Address),
    Config,
}
```

**Benefits:**
- Type-safe
- Self-documenting
- Easy to refactor

### Symbol-based Keys

```rust
const KEY_ADMIN: Symbol = symbol_short!("admin");
const KEY_TOTAL: Symbol = symbol_short!("total");
```

**Benefits:**
- Lightweight
- Good for simple contracts

## Best Practices

1. **Use enums for keys** - More maintainable than magic strings
2. **Group related data** - Use nested enums for organization
3. **Plan storage upgrades** - Leave room for future fields
4. **Set appropriate TTLs** - Balance cleanup vs. data freshness
5. **Validate on read** - Always check for None/expiration

## Storage Migration

When upgrading contracts:

```rust
// Old storage structure
#[derive(Serialize)]
pub enum StorageKeyV1 {
    Admin,
    Balance(Address),
}

// New storage structure
#[derive(Serialize)]
pub enum StorageKeyV2 {
    Admin,
    Balance(Address),
    NewField,  // Added in v2
}

// Migration function
pub fn migrate(env: &Env) {
    // Copy old data to new keys
    if let Some(admin) = Persistent::get(&env, &StorageKeyV1::Admin) {
        Persistent::set(&env, &StorageKeyV2::Admin, &admin);
    }
    // ... copy other data
}
```

## Performance Considerations

- **Persistent reads:** Slower but guaranteed
- **Temporary reads:** Faster, ideal for frequent access
- **Batch operations:** Combine multiple operations in single ledger
- **TTL management:** Shorter TTLs = more cleanup overhead

## See Also

- [Testing Guide](testing-guide.md)
- [Security Checklist](security-checklist.md)
- Individual template documentation in `templates/`
