/// Soroban Kit CLI - Project Scaffolding Tool
/// 
/// The CLI tool allows developers to quickly generate new Soroban contracts
/// from templates. Run `soroban-kit init my-contract --template token` to create
/// a new contract project.

mod commands;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "soroban-kit")]
#[command(about = "Soroban contract scaffolding and templates CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new contract project from a template
    Init {
        /// Project name
        #[arg(value_name = "NAME")]
        name: String,

        /// Template to use (token, escrow, multisig, etc.)
        #[arg(long)]
        template: String,
    },

    /// Add a template to an existing project
    Add {
        /// Template name to add
        #[arg(value_name = "TEMPLATE")]
        template: String,
    },

    /// Run security pattern audit on contract
    Audit {
        /// Path to contract directory (optional)
        #[arg(value_name = "PATH")]
        path: Option<String>,
    },

    /// List available templates
    List,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { name, template } => {
            commands::init::handle(&name, &template);
        }
        Commands::Add { template } => {
            commands::add::handle(&template);
        }
        Commands::Audit { path } => {
            commands::audit::handle(path.as_deref());
        }
        Commands::List => {
            commands::list::handle();
        }
    }
}
