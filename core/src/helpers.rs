use std::env;
use std::path::PathBuf;

pub fn xdg_config_home() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut home = env::var_os("HOME")
                .map(PathBuf::from)
                .expect("HOME not set");
            home.push(".config");
            home
        });

    base.join("orbit")
}
