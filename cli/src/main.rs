use clap::{Parser, Subcommand};
use core::{
    self,
    ipc::{self, IpcCommand},
};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "orbit-cli", about = "Control the modular Rust shell", version)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(long, value_name = "config")]
    config: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    Reload,
    Toggle {
        #[arg(help = "Module name to toggle")]
        module: String,
    },
    Exit,
}

#[tokio::main]
async fn main() {
    let args: Args = Args::parse();

    if let Some(cmd) = args.command {
        let ipc_cmd = match cmd {
            Commands::Reload => IpcCommand::Reload,
            Commands::Toggle { module } => IpcCommand::Toggle { module },
            Commands::Exit => IpcCommand::Exit,
        };
        ipc::send_ipc_command(ipc_cmd).await
    } else if let Err(e) = core::run(args.config).await {
        println!("{}", e)
    }
}
