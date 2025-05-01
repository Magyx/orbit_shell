use ipc::{IpcCommand, IpcRequest, IpcResponse};
use module_loader::LoadedModule;
use std::path::PathBuf;

mod config;
mod dialog;
mod helpers;
mod module_loader;
mod path;

pub async fn run(config_path: Option<PathBuf>) {
    let config_dir = match config_path {
        Some(p) => p,
        None => path::xdg_config_home(),
    };

    let (ipc_task, mut ipc_rx) = ipc::start_listener();

    let (mut config_value, mut modules) = helpers::validate(&config_dir, &mut ipc_rx).await;

    for m in modules.iter_mut() {
        if m.module.manifest().spawn_on_startup {
            m.start(&config_value);
        }
    }

    let mut dialog_handle: Option<dialog::DialogHandle> = None;

    println!("Orbit started. Press CTRL+C to exit.");
    loop {
        if let Some(req) = ipc_rx.recv().await {
            let IpcRequest { cmd, responder } = req;
            let response = IpcResponse::Ok;

            if let Some(handle) = dialog_handle.take() {
                handle.stop();
            }

            match cmd {
                IpcCommand::Reload => match config::load_config(&config_dir) {
                    Ok(new_config) => {
                        for m in modules.iter_mut() {
                            if let Some(handle) = m.handle.as_ref() {
                                handle.update_config(&new_config);
                            }
                        }
                        config_value = new_config;
                        println!("Config reloaded")
                    }
                    Err(errors) => {
                        eprintln!("Errors in config during reload.");
                        dialog_handle = Some(dialog::show(dialog::Kind::Error(vec![errors])));
                    }
                },
                IpcCommand::Toggle { module } => {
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
                IpcCommand::Exit => break,
            }

            let _ = responder.send(response);
        } else {
            break;
        }
    }

    for m in modules.iter_mut() {
        m.stop();
    }

    ipc_task.abort();
}
