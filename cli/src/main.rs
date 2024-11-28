use core::{self, ShellCore};
use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();

    if fs::exists(core::IPC_SOCKET).unwrap_or(false) && args.len() == 1 {
        print!("Orbit seems to be already running!\nIf this is not the case remove '/tmp/orbit_shell.sock'.");
        return;
    }

    if args.len() > 1 {
        println!("{}", args[1..].join(" "));
    } else {
        let core = ShellCore::new();
        core.run();
    }
}
