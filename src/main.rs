use clap::{CommandFactory, Parser, Subcommand};
use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "hyprthemed")]
#[command(version, about = "a Hyprland wallpaper theme daemon", long_about = None)]
struct CliArgs {
    #[command(subcommand)]
    command: Option<CliCommands>,

    /// Load Hyprthemed configuration from <FILE>
    #[arg(short, long, value_name = "FILE")]
    config: Option<PathBuf>,
}

#[derive(Subcommand)]
enum CliCommands {
    /// Run Hyprthemed as daemon
    Daemon,
    /// List available theme sets
    List,
    /// Show Hyprthemed status
    Status,
    /// Reload Hyprthemed configuration
    Reload,
    /// Check configuration file
    Check,
    /// Activate next set, previous set, random set or set name
    #[command(subcommand)]
    Activate(CliActivateTargets),
}

#[derive(Subcommand)]
enum CliActivateTargets {
    /// Activate next theme set
    Next,
    /// Activate previous theme set
    Previous,
    /// Activate Random theme set
    Random,
    /// Activate theme set by name
    #[command(external_subcommand)]
    SetName(Vec<OsString>),
}

fn main() {
    let cli = CliArgs::parse();

    if cli.config.is_some() {
        match &cli.command {
            Some(CliCommands::Daemon) | Some(CliCommands::Check) => {} // Valid, continue
            _ => {
                eprintln!(
                    "Error: The --config flag can only be used with 'daemon' or 'check' commands"
                );
                eprintln!("Usage examples:");
                eprintln!("  hyprthemed --config=/path/to/config.conf daemon");
                eprintln!("  hyprthemed --config=/path/to/config.conf check");
                std::process::exit(1);
            }
        }
    }
    if let Some(config_path) = cli.config.as_deref() {
        println!("Value for config: {:?}", config_path.display());
    }

    match cli.command {
        Some(CliCommands::Daemon) => {
            println!("Running Daemon ...");
        }
        Some(CliCommands::List) => {
            println!("Running List ...");
        }
        Some(CliCommands::Status) => {
            println!("Running Status ...");
        }
        Some(CliCommands::Reload) => {
            println!("Running Reload ...");
        }
        Some(CliCommands::Check) => {
            println!("Running Check ...");
        }
        Some(CliCommands::Activate(target)) => match target {
            CliActivateTargets::Next => {
                println!("Running Activate Next ...");
            }
            CliActivateTargets::Previous => {
                println!("Running Activate Previous ...");
            }
            CliActivateTargets::Random => {
                println!("Running Activate Random ...");
            }
            CliActivateTargets::SetName(arg) => {
                if arg.is_empty() {
                    eprintln!("Error: Please provide the name of the se to activate");
                    std::process::exit(1);
                }
                if arg.len() > 1 {
                    eprintln!("Error: Please provide only one name set to activate");
                    std::process::exit(1);
                }
                let name = arg[0].to_string_lossy();
                println!("Running Activate Set Name to ... {}", name);
            }
        },
        None => {
            println!("No command specified.");
            println!("{}", CliArgs::command().render_help());
            std::process::exit(1);
        }
    }
}
