<!-- Token Template Documentation -->

# Token Contract Template

## Overview

The Token contract is a SEP-41 compatible fungible token implementation. It provides standard token operations: mint, burn, transfer, and balance queries with proper authorization and event emission.

## Features

- ✅ Fungible token with configurable decimals
- ✅ Mint and burn operations (admin-only)
- ✅ Secure transfer with authorization
- ✅ Event emission for all operations
- ✅ Overflow protection with checked arithmetic
- ✅ Admin role management

## Key Functions

### initialize(admin, name, symbol, decimals)

Initialize the token with admin address and metadata.

**Parameters:**
- `admin`: Account that can mint and burn tokens
- `name`: Token name (e.g., "My Token")
- `symbol`: Token symbol (e.g., "MYT")
- `decimals`: Number of decimal places

**Guards:**
- Prevent re-initialization attacks
- Validate admin is not zero address

### transfer(from, to, amount)

Transfer tokens from one account to another.

**Parameters:**
- `from`: Source account (must authenticate)
- `to`: Destination account
- `amount`: Tokens to transfer

**Guards:**
- Require authentication from sender
- Check sender has sufficient balance
- Prevent transfers to zero address

### mint(to, amount)

Mint new tokens (admin-only).

**Parameters:**
- `to`: Account receiving new tokens
- `amount`: Tokens to mint

**Guards:**
- Only admin can mint
- Prevent zero-address minting
- Prevent integer overflow

### burn(from, amount)

Burn tokens (admin-only).

**Parameters:**
- `from`: Account to burn tokens from
- `amount`: Tokens to burn

**Guards:**
- Only admin can burn
- Verify account has sufficient balance
- Prevent underflow

## Storage Structure

```rust
enum StorageKey {
    Admin,
    TotalSupply,
    Balance(Address),
    Allowance(Address, Address),
}
```

## Events

- `transfer` - Emitted when tokens are transferred
- `mint` - Emitted when tokens are minted
- `burn` - Emitted when tokens are burned

## Testing

```bash
cargo test -p token -- --nocapture
```

## Security Considerations

1. **Reentrancy:** Not vulnerable - no external calls in state-changing functions
2. **Integer Overflow:** Protected with checked arithmetic
3. **Authorization:** All admin functions require authorization
4. **Initialization:** Guard against re-initialization attacks

## Usage Example

```rust
use token::Token;

// In test:
let token_contract = Token;
token_contract.initialize(admin, "MyToken", "MYT", 18);
token_contract.mint(user, 1000_000_000_000_000_000); // 1000 tokens
token_contract.transfer(user1, user2, 100_000_000_000_000_000); // 100 tokens
```
