use clap::{Parser, Subcommand};
use core;
use ipc::{self, IpcCommand, IpcResponse};
use std::{io::ErrorKind, path::PathBuf};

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

        match ipc::send_with_response(&ipc_cmd).await {
            Ok(IpcResponse::Ok) => println!("Success"),
            Ok(IpcResponse::Error(err)) => eprintln!("Error: {err}"),
            Ok(IpcResponse::Message(msg)) => println!("{msg}"),
            Err(e) if e.kind() == ErrorKind::ConnectionRefused => {
                eprintln!("Orbit is not running!\nStart Orbit by running cli without commands.")
            }
            Err(e) => eprintln!("IPC error: {e}"),
        }
    } else {
        core::run(args.config).await
    }
}
