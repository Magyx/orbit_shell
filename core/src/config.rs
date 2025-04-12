use std::io::{self, Write};
use std::{fs, path::PathBuf};

pub fn ensure_modules_dir(config_dir: &PathBuf) -> Result<(), String> {
    let modules_dir = config_dir.join("modules");

    fs::create_dir_all(&modules_dir)
        .map_err(|e| format!("Failed to create modules directory: {}", e))?;

    Ok(())
}

pub fn ensure_config_file(config_dir: &PathBuf) -> Result<PathBuf, String> {
    if config_dir.exists() {
        let entries = fs::read_dir(config_dir)
            .map_err(|e| format!("Failed to read config directory: {}", e))?;

        let mut unexpected = vec![];
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name();
            if name != "config.toml" && name != "modules" {
                unexpected.push(name.to_string_lossy().to_string());
            }
        }

        if !unexpected.is_empty() {
            println!(
                "⚠️  Warning: unexpected files found in config directory '{}':",
                config_dir.display()
            );
            for file in &unexpected {
                println!("  - {}", file);
            }

            print!("Do you want to continue using this directory? [y/N] ");
            io::stdout().flush().unwrap();

            let mut response = String::new();
            io::stdin()
                .read_line(&mut response)
                .map_err(|e| format!("Failed to read user input: {}", e))?;

            let trimmed = response.trim().to_lowercase();
            if trimmed != "y" && trimmed != "yes" {
                return Err("Aborted due to unexpected files in config directory.".into());
            }
        }
    } else {
        fs::create_dir_all(config_dir)
            .map_err(|e| format!("Failed to create config directory: {}", e))?;
    }

    let config_path = config_dir.join("config.toml");

    if !config_path.exists() {
        let mut file = fs::File::create(&config_path)
            .map_err(|e| format!("Failed to create config file: {}", e))?;
        file.write_all(b"# Orbit config\n")
            .map_err(|e| format!("Failed to write default config: {}", e))?;
    }

    Ok(config_path)
}

pub fn load_config(config_dir: &PathBuf) -> Result<toml::Value, String> {
    let config_path = config_dir.join("config.toml");

    let config_content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read config file: {}", e))?;

    toml::from_str(&config_content).map_err(|e| format!("Failed to parse TOML: {}", e))
}
