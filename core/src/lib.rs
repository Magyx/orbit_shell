use std::path::PathBuf;

use ipc::start_ipc_listener;
use module_loader::LoadedModule;

mod config;
mod dialog;
mod helpers;
pub mod ipc;
mod module_loader;
mod path;

pub async fn run(config_path: Option<PathBuf>) {
    let config_dir = match config_path {
        Some(p) => p,
        None => path::xdg_config_home(),
    };

    let (ipc_task, mut ipc_rx) = start_ipc_listener();

    let (mut config_value, mut modules) = helpers::validate(&config_dir, &mut ipc_rx).await;

    for m in modules.iter_mut() {
        if m.module.manifest().spawn_on_startup {
            m.start(&config_value);
        }
    }

    println!("Orbit started. Press CTRL+C to exit.");
    loop {
        match ipc_rx.recv().await {
            Some(cmd) => match cmd {
                ipc::IpcCommand::Reload => match config::load_config(&config_dir) {
                    Ok(new_config) => {
                        for m in modules.iter_mut() {
                            if let Some(handle) = m.handle.as_ref() {
                                handle.update_config(&new_config);
                            }
                        }
                        config_value = new_config;
                        println!("Config reloaded")
                    }
                    Err(e) => {
                        eprintln!("Failed to reload config: {e}");
                    }
                },
                ipc::IpcCommand::Toggle { module } => {
                    match modules
                        .iter_mut()
                        .find(|m| m.module.manifest().name == module)
                    {
                        Some(m) => {
                            if m.handle.is_some() {
                                println!("Closing '{module}'");
                                m.stop();
                            } else {
                                println!("Showing '{module}'");
                                m.start(&config_value);
                            }
                        }
                        None => {
                            eprintln!("No loaded module named '{module}'");
                        }
                    }
                }
                ipc::IpcCommand::Exit => break,
            },
            None => break,
        }
    }

    for m in modules.iter_mut() {
        m.stop();
    }

    ipc_task.abort();
}
