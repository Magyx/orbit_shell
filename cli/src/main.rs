use std::path::PathBuf;
use clap::Parser;

#[derive(Parser)]
struct Args {
    commmand: Option<config::Command>,

    #[arg(long, value_name = "config")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() {
    let args: Args = Args::parse();

    if args.commmand.is_some() {
        match core::ipc::send_command(args.commmand.unwrap()).await {
            Ok(response) => println!("{}", response),
            Err(err) => eprintln!("{}", err),
        }
    } else {
        let mut shell = core::DesktopShell::new(args.config);
        shell.run().await;
    }
}
