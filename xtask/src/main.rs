use std::{env, fs, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let profile = "release";

    build_workspace(profile)?;

    let target_dir = project_root().join("target").join(profile);
    let modules_dir = project_root().join("modules");
    let config_modules_dir = xdg_config_home().join("modules");

    fs::create_dir_all(&config_modules_dir)?;

    println!("Copying modules to {:?}", config_modules_dir);

    for entry in fs::read_dir(&modules_dir)? {
        let entry = entry?;
        let module_path = entry.path();

        if module_path.is_dir() {
            let module_name = module_path
                .file_name()
                .expect("module name missing")
                .to_string_lossy();

            let so_src = target_dir.join(format!("lib{module_name}.so"));
            let toml_src = module_path.join(format!("{module_name}.toml"));

            let so_dst = config_modules_dir.join(format!("{module_name}.so"));
            let toml_dst = config_modules_dir.join(format!("{module_name}.toml"));

            println!("> Copying {so_src:?} -> {so_dst:?}");
            println!("> Copying {toml_src:?} -> {toml_dst:?}");

            fs::copy(&so_src, &so_dst)?;
            fs::copy(&toml_src, &toml_dst)?;
        }
    }

    run_package("cli")?;
    Ok(())
}

fn build_workspace(profile: &str) -> Result<(), Box<dyn std::error::Error>> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());

    let status = Command::new(cargo)
        .current_dir(project_root())
        .args(&["build", "--workspace", "--profile", profile])
        .status()?;

    if !status.success() {
        Err("cargo build failed")?;
    }

    Ok(())
}

fn run_package(package: &str) -> Result<(), Box<dyn std::error::Error>> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());

    let args = std::env::args_os().skip(2);

    let status = Command::new(cargo)
        .current_dir(project_root())
        .args(&["run", "-p", package, "--"])
        .args(args)
        .status()?;

    if !status.success() {
        Err("cargo run failed")?;
    }

    Ok(())
}

fn xdg_config_home() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut home = env::var_os("HOME")
                .map(PathBuf::from)
                .expect("HOME not set");
            home.push(".config");
            home
        })
        .join("orbit")
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}
