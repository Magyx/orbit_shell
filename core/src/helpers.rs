use crate::LoadedModule;
use crate::config;
use crate::dialog;
use crate::module_loader;
use ipc::IpcCommand;
use ipc::IpcRequest;
use std::path::PathBuf;
use std::process;
use tokio::sync::mpsc::Receiver;

async fn try_validate(
    config_dir: &PathBuf,
) -> Result<(serde_yaml::Value, Vec<Box<LoadedModule>>), Vec<String>> {
    let mut errors = vec![];

    if let Err(e) = config::ensure_config_file(config_dir).await {
        errors.push(e);
    }
    if let Err(e) = config::ensure_modules_dir(config_dir) {
        errors.push(e);
    }

    let mut config_value = match config::load_config(config_dir) {
        Ok(c) => c,
        Err(e) => {
            errors.push(e);
            return Err(errors);
        }
    };

    let mut modules = match module_loader::load_modules(config_dir) {
        Ok(m) => m,
        Err(e) => {
            errors.push(e);
            return Err(errors);
        }
    };

    for m in modules.iter_mut() {
        m.module.init_config(&mut config_value);
        if let Err(error) = m.module.validate_config(&config_value) {
            errors.push(error);
        }
    }

    if errors.is_empty() {
        Ok((config_value, modules))
    } else {
        Err(errors)
    }
}

pub async fn validate(
    config_dir: &PathBuf,
    ipc_rx: &mut Receiver<IpcRequest>,
) -> (serde_yaml::Value, Vec<Box<LoadedModule>>) {
    loop {
        match try_validate(config_dir).await {
            Ok(result) => return result,
            Err(errors) => {
                let handle = dialog::show(dialog::Kind::Error(errors));

                match ipc_rx.recv().await {
                    Some(req) => {
                        let _ = req.responder.send(ipc::IpcResponse::Ok);

                        match req.cmd {
                            IpcCommand::Exit => process::exit(0),
                            _ => handle.abort(),
                        }
                    }
                    None => process::exit(0),
                }
            }
        }
    }
}
