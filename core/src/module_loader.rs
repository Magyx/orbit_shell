use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use libloading::{Library, Symbol};
use module::{ModuleManifest, ShellModule};

pub struct Module {
    pub manifest: ModuleManifest,
    pub module: Box<dyn ShellModule>,
    _library: Library,
}

impl Module {
    pub unsafe fn load_from_manifest(
        manifest_path: &PathBuf,
        modules_dir: &Path,
    ) -> Result<Self, Box<dyn Error>> {
        let content = fs::read_to_string(manifest_path)?;
        let manifest: ModuleManifest = toml::from_str(&content)?;

        let lib_path = modules_dir.join(&manifest.library);
        let library = unsafe { Library::new(lib_path) }?;

        let constructor: Symbol<unsafe fn() -> Box<dyn ShellModule>> =
            unsafe { library.get(b"create_module") }?;
        let module = unsafe { constructor() };

        Ok(Module {
            manifest,
            module,
            _library: library,
        })
    }
}

pub fn load_modules(config_dir: &Path) -> Result<Vec<Module>, String> {
    let modules_dir = &config_dir.join("modules");
    let mut loaded_modules = Vec::new();
    match fs::read_dir(modules_dir) {
        Ok(entries) => {
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                if path.extension().and_then(|ext| ext.to_str()) == Some("toml") {
                    match unsafe { Module::load_from_manifest(&path, modules_dir) } {
                        Ok(loaded) => {
                            println!("Loaded module: {}", loaded.manifest.name);
                            loaded_modules.push(loaded);
                        }
                        Err(e) => {
                            return Err(format!(
                                "Failed to load module from {}: {}",
                                path.display(),
                                e
                            ));
                        }
                    }
                }
            }
        }
        Err(e) => {
            return Err(format!(
                "Error reading modules directory {}: {}",
                modules_dir.display(),
                e
            ));
        }
    }
    Ok(loaded_modules)
}
