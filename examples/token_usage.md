// Example: Simple Token Usage

This example demonstrates how to use the token contract template in a real scenario.

```rust
use token::Token;

fn main() {
    // In a Soroban environment:
    
    // 1. Initialize token
    let admin = Address::from_account_id(&env, &admin_account);
    Token::initialize(
        env,
        admin.clone(),
        Symbol::short("MyToken"),
        Symbol::short("MYT"),
        18,  // 18 decimals like Ethereum
    );
    
    // 2. Mint tokens to a user
    let user = Address::from_account_id(&env, &user_account);
    Token::mint(env, user.clone(), 1000_000_000_000_000_000); // 1000 MYT
    
    // 3. Check balance
    let balance = Token::balance(env, user.clone());
    println!("User balance: {}", balance);
    
    // 4. Transfer tokens
    let recipient = Address::from_account_id(&env, &recipient_account);
    Token::transfer(
        env,
        user.clone(),
        recipient.clone(),
        500_000_000_000_000_000,  // 500 MYT
    );
    
    // 5. Verify balances
    assert_eq!(Token::balance(env, user), 500_000_000_000_000_000);
    assert_eq!(Token::balance(env, recipient), 500_000_000_000_000_000);
}
```

## Deployment

```bash
# Build for deployment
cargo build --target wasm32-unknown-unknown --release

# Deploy using Stellar CLI
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/token.wasm \
  --source my_account \
  --network testnet

# Get deployed contract ID
export CONTRACT_ID=...

# Initialize via Stellar CLI
stellar contract invoke \
  --id $CONTRACT_ID \
  --network testnet \
  --source my_account \
  -- initialize \
  --admin GADMIN... \
  --name "MyToken" \
  --symbol "MYT" \
  --decimals 18
```

## Testing

See [docs/testing-guide.md](../testing-guide.md) for comprehensive testing examples.
