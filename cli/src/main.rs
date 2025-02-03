use core::{self, ShellCore};
use std::env;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        if !std::path::Path::new(core::IPC_SOCKET).exists() {
            eprintln!("Orbit is not running!\nPlease start it first by running without arguments or options!");
            return;
        }
        match core::send_command(&args[1..].join(" ")).await {
            Ok(response) => println!("{}", response),
            Err(err) => eprintln!("{}", err),
        }
    } else {
        let core = ShellCore::new();
        core.run().await;
    }
}
