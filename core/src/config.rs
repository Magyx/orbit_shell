use std::io::Write;
use std::sync::{Arc, Mutex};
use std::{fs, path::PathBuf};

use tokio::sync::oneshot;

pub fn ensure_modules_dir(config_dir: &PathBuf) -> Result<(), String> {
    let modules_dir = config_dir.join("modules");

    fs::create_dir_all(&modules_dir)
        .map_err(|e| format!("Failed to create modules directory: {}", e))?;

    Ok(())
}

pub async fn ensure_config_file(config_dir: &PathBuf) -> Result<PathBuf, String> {
    if config_dir.exists() {
        let entries = fs::read_dir(config_dir)
            .map_err(|e| format!("Failed to read config directory: {}", e))?;

        let mut unexpected = vec![];
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name();
            if name != "config.yaml" && name != "modules" {
                unexpected.push(name.to_string_lossy().to_string());
            }
        }

        if !unexpected.is_empty() {
            let message = format!(
                "⚠️Unexpected files found in config directory '{}':\n{}",
                config_dir.display(),
                unexpected
                    .iter()
                    .map(|f| format!("  - {}", f))
                    .collect::<Vec<_>>()
                    .join("\n")
            );

            let (tx, rx) = oneshot::channel();
            let tx = Arc::new(Mutex::new(Some(tx)));
            let set = |r| {
                let tx = Arc::clone(&tx);
                Some(Box::new(move || {
                    let _ = tx.lock().unwrap().take().map(|t| t.send(r));
                }) as Box<dyn FnOnce() + Send>)
            };
            crate::dialog::show(crate::dialog::Kind::Confirmation {
                message,
                on_yes: set(true),
                on_no: set(false),
            });

            if !rx.await.unwrap_or(false) {
                return Err("Aborted due to unexpected files in config directory.".into());
            }
        }
    } else {
        fs::create_dir_all(config_dir)
            .map_err(|e| format!("Failed to create config directory: {}", e))?;
    }

    let config_path = config_dir.join("config.yaml");

    if !config_path.exists() {
        let mut file = fs::File::create(&config_path)
            .map_err(|e| format!("Failed to create config file: {}", e))?;
        file.write_all(b"# Orbit config\n")
            .map_err(|e| format!("Failed to write default config: {}", e))?;
    }

    Ok(config_path)
}

pub fn load_config(config_dir: &PathBuf) -> Result<serde_yaml::Value, String> {
    let config_path = config_dir.join("config.yaml");

    let config_content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read config file: {}", e))?;

    serde_yaml::from_str(&config_content).map_err(|e| format!("Failed to parse YAML: {}", e))
}
