use libloading::{Library, Symbol};
use module::internal::{ModuleHandle, OrbitModuleSpec};
use std::fs;
use std::path::Path;
use std::thread::JoinHandle;

pub struct LoadedModule {
    pub module: Box<dyn OrbitModuleSpec>,
    pub handle: Option<Box<dyn ModuleHandle>>,
    join_handle: Option<JoinHandle<()>>,
    _library: Library,
}

impl LoadedModule {
    pub fn start(&mut self, config: &serde_yaml::Value) {
        self.stop();
        let (handle, join_handle) = self.module.spawn(config);
        self.handle = Some(handle);
        self.join_handle = Some(join_handle);
    }

    pub fn stop(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.shutdown();
        }

        if let Some(join_handle) = self.join_handle.take() {
            let _ = join_handle.join();
        }
    }
}

impl Drop for LoadedModule {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn load_modules(config_dir: &Path) -> Result<Vec<Box<LoadedModule>>, String> {
    let modules_dir = config_dir.join("modules");
    let mut loaded = vec![];

    let entries = fs::read_dir(&modules_dir)
        .map_err(|e| format!("Failed reading {}: {}", modules_dir.display(), e))?;

    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();

        if path.extension().and_then(|s| s.to_str()) == Some("so") {
            let library = unsafe { Library::new(&path) }
                .map_err(|e| format!("Could not load library {}: {}", path.display(), e))?;

            let constructor: Symbol<unsafe fn() -> Box<dyn OrbitModuleSpec>> =
                unsafe { library.get(b"create_module") }
                    .map_err(|e| format!("Could not find create_module symbol: {}", e))?;

            let module = unsafe { constructor() };

            println!("Loaded module: {}", module.manifest().name);

            loaded.push(Box::new(LoadedModule {
                module,
                handle: None,
                join_handle: None,
                _library: library,
            }));
        }
    }

    Ok(loaded)
}
