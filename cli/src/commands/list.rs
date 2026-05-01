/// List command - show available templates
/// 
/// Usage: soroban-kit list

/// Handle listing available templates
pub fn handle() {
    println!("Available Soroban contract templates:\n");
    
    let templates = vec![
        ("token", "SEP-41 compatible fungible token"),
        ("escrow", "Two-party conditional escrow"),
        ("multisig", "M-of-N multisignature wallet"),
        ("timelock", "Time-locked fund release"),
        ("vesting", "Token vesting schedule"),
        ("dao-voting", "On-chain DAO governance voting"),
        ("nft", "Non-fungible token (SEP-compatible)"),
        ("oracle", "Price oracle consumer template"),
        ("dex-pool", "Simple AMM liquidity pool"),
        ("staking", "Token staking with rewards"),
        ("access-control", "Role-based access control"),
        ("upgradeable", "Safe upgradeable contract pattern"),
    ];
    
    for (name, description) in templates {
        println!("  {} - {}", name, description);
    }
    
    println!();
    println!("Usage: soroban-kit init <name> --template <template>");
    println!("Example: soroban-kit init my-token --template token");
}
