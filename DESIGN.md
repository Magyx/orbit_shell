# Modular Rust Desktop Shell – DESIGN.md

## 1. Overview

This project is a **modular, configurable desktop shell** built in Rust, using [iced-layershell](https://github.com/IcyDefiance/iced-layershell) as its primary UI backbone. Originally designed for **Hyprland**, it aims to support **sway** and **river** via a compositor abstraction layer. A single Iced-LayerShell process (the "core") manages multiple windows/layer surfaces, with modules providing independent functionality (wallpaper, status bar, app launcher, etc.) that plug into this core at runtime.

A **central config file** drives the system configuration with hot reloading and validation. Communication between the CLI, the core, and (optionally) any out-of-process components is done via a secure **IPC** mechanism, ensuring loosely coupled modules and flexible extensibility.

**Key Design Goals:**
- **Single-Context Architecture:** A single Iced-LayerShell process can spawn multiple windows/layers on behalf of different modules.
- **Modularity & Separation of Concerns:** Each subsystem (config, compositor backend, CLI, modules, etc.) is implemented as a separate crate or plugin-like component.
- **Dynamic Configuration:** The core watches a single config file, validating and broadcasting changes to modules in real time.
- **Robust Compositor Abstraction:** A unified trait-based interface (in future expansions) will abstract differences between Hyprland, sway, and river.
- **IPC-Centric Commands:** Both the CLI and any runtime calls (e.g. from separate utilities or modules) go through a structured IPC layer to request actions from the core.
- **Validation & Error Handling:** A "validate-then-apply" pattern ensures invalid config changes never partially break the shell.

---

## 2. Crate and Module Structure

Below is a sample Cargo workspace layout:

```
my_shell/
├── shell-core/
│   ├── Cargo.toml
│   └── src/lib.rs
├── shell-compositor/
│   ├── Cargo.toml
│   └── src/lib.rs
├── shell-config/
│   ├── Cargo.toml
│   └── src/lib.rs
├── shell-cli/
│   ├── Cargo.toml
│   └── src/main.rs
├── shell-modules/
│   ├── wallpaper/
│   ├── status-bar/
│   ├── notifications/
│   ├── app-launcher/
│   ├── session-lock/
│   ├── scratchpads/
│   └── task-switcher/
├── Cargo.toml            # Workspace manifest
└── README.md
```

> **Note:** If you want to dynamically load modules at runtime, you can put each module in its own crate with a small "manifest" file. The core can discover them by scanning a `modules/` directory, either loading them as libraries (plugins) or referencing them at build time.

---

## 3. Detailed Design

### 3.1. Core (shell-core)

**Responsibilities:**
- Runs the single **Iced-LayerShell** application that can open multiple windows or layers on behalf of modules.
- Maintains a registry of modules and orchestrates config updates, IPC commands, and events.
- Manages the main event loop:
  1. Receives commands from IPC.
  2. Routes these commands to the correct module.
  3. Performs layout updates or window creation/closing in Iced-LayerShell.

**Key Components:**
- **IPC Subscription:** Receives CLI commands.
- **Config Subscription:** Watches config file for changes, triggers validation, and calls each module’s `update_config(...)` if valid.
- **Iced-LayerShell:** Spawns new windows (e.g., anchored layers) for each module upon request.

**Example:**
```rust
fn run_core() -> iced::Result<()> {
    let modules = load_and_init_modules();
    IcedLayershellApp::run(Settings::default())
}

pub struct OrbitCore {
    modules: Vec<Box<dyn ShellModule>>,
    config: toml::Value,
    windows: BTreeMap<window::Id, WindowRecord>,
}
```

### 3.2. Compositor Abstraction (shell-compositor)

**Responsibilities:**
- Provide a unified interface to set wallpapers, respond to new output events, etc.
- Manage protocol differences between Hyprland, sway, and river.

**Example Trait:**
```rust
pub trait CompositorBackend {
    fn initialize(&mut self) -> Result<(), CompositorError>;
    fn set_wallpaper(&self, output_id: &str, path: &str) -> Result<(), CompositorError>;
    fn on_new_output<F>(&mut self, callback: F)
    where F: Fn(OutputInfo) + Send + 'static;
}
```

### 3.3. Configuration Management (shell-config)

**Responsibilities:**
- Watch for file changes and debounce events.
- Parse config into `toml::Value` or typed structs.
- Validate using a two-step process:
  1. Validate each module.
  2. Apply only if all succeed.

**Example Flow:**
```rust
fn on_config_changed(new_config: Value) {
    for module in &self.modules {
        if let Err(e) = module.validate_config(&new_config) {
            log::error!("Validation error in module {}: {}", module.name(), e);
            return;
        }
    }
    for module in &mut self.modules {
        module.update_config(&new_config, &mut self.window_context);
    }
    self.active_config = new_config;
}
```

### 3.4. CLI & IPC (shell-cli)

**Responsibilities:**
- A separate binary that communicates with the core via IPC (e.g., UNIX domain socket).

**Usage:**
```
$ shell-cli --reload
$ shell-cli --open wallpaper
$ shell-cli --close status-bar
```

**Flow:**
1. CLI checks for IPC socket.
2. Sends structured message (JSON/protobuf) to core.
3. Core locates the module and routes the command.

### 3.5. Modules (shell-modules)

Each module (e.g., WallpaperModule) implements a `ShellModule` trait:

```rust
pub trait ShellModule: Send {
    fn name(&self) -> &'static str;
    fn validate_config(&self, new_config: &toml::Value) -> Result<(), String>;
    fn init(&mut self, ctx: &mut WindowContext);
    fn handle_command(&mut self, command: &str, args: &[String], ctx: &mut WindowContext);
    fn update_config(&mut self, new_config: &toml::Value, ctx: &mut WindowContext);
    fn shutdown(&mut self);
}
```

**WindowContext Example:**
```rust
impl WindowContext {
    pub fn open_layer(&mut self, settings: NewLayerShellSettings) -> window::Id {}
    pub fn close_layer(&mut self, id: window::Id) {}
}
```

### 3.6. Using iced-layershell for Multiple Windows

Iced-LayerShell allows spawning multiple surfaces. Core delegates view logic:

```rust
fn view_id(&self, window_id: window::Id) -> iced::Element<Self::Message> {
    if let Some(module_index) = self.window_owner.get(&window_id) {
        self.modules[*module_index].view(window_id)
    } else {
        iced::widget::text("Unknown window").into()
    }
}
```

---

## 4. Cross-Cutting Concerns

### 4.1. Validation & Error Handling
- Two-phase reload: validate first, apply second.
- Revert to last-known-good config on failure.
- Unified logging system.

### 4.2. Security & Robustness
- IPC secured via file permissions and possible authentication.
- Consider isolating modules in separate processes.

### 4.3. Dynamic Module Discovery
- Each module includes a `module_manifest.toml`:

```toml
name = "wallpaper"
library = "libwallpaper.so"
commands = ["open", "close", "toggle"]
```

- Core scans a directory like `~/.config/orbit/modules/` and loads dynamically.

---

## 5. Conclusion

This design reflects a single-process, Iced-LayerShell-based desktop shell architecture with:

- A core that manages configuration, events, and surfaces.
- IPC support for modular, external interaction.
- Independently implemented modules.
- Safe, hot-reloadable configuration support.

By combining `iced-layershell`, a consistent `ShellModule` trait, and clean IPC/config interfaces, this shell is built for extensibility, safety, and modular runtime behavior.


