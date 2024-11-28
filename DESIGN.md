# Modular Rust Desktop Shell – DESIGN.md

## 1. Overview

This project is a modular, configurable desktop shell built in Rust, using [smithay-egui](https://github.com/Smithay/smithay-egui) as its UI backbone. The shell is designed primarily for Hyprland, with the potential to support sway and river via a compositor abstraction layer. Configuration is driven by a central config file (with hot reloading and validation) and is accessible both through a graphical config manager and a CLI.

**Key Design Goals:**

- **Modularity & Separation of Concerns:** Each subsystem (config management, compositor abstraction, UI, CLI, etc.) is implemented as a separate crate or module.
- **Extensibility:** New features (e.g., scratchpads, task switcher) can be added without modifying core logic.
- **Dynamic Configuration:** A central config manager supports live updates with debouncing, validation, and graceful degradation.
- **Robust Compositor Abstraction:** A unified trait-based interface abstracts differences between compositors.
- **Responsive UI:** An immediate-mode UI built on smithay-egui is used for the shell’s interface.
- **Concurrency & IPC:** Use asynchronous patterns or multithreading where necessary, and a secure IPC mechanism is provided for CLI interactions.

---

## 2. Crate and Module Structure

The project is organized as a Cargo workspace with the following structure:

```
my_shell/
├── shell-core/              # Core orchestration & event loop.
│   ├── Cargo.toml
│   └── src/lib.rs
├── shell-compositor/        # Abstraction layer for different compositors.
│   ├── Cargo.toml
│   └── src/lib.rs
├── shell-config/            # Configuration management and hot reloading.
│   ├── Cargo.toml
│   └── src/lib.rs
├── shell-ui/                # Reusable UI components (smithay-egui based).
│   ├── Cargo.toml
│   └── src/lib.rs
├── shell-cli/               # CLI binary communicating via IPC.
│   ├── Cargo.toml
│   └── src/main.rs
├── shell-modules/           # Feature modules, each in its own subdirectory.
│   ├── wallpaper/
│   ├── status-bar/
│   ├── notifications/
│   ├── app-launcher/
│   ├── session-lock/
│   ├── scratchpads/
│   └── task-switcher/
├── Cargo.toml               # Workspace manifest.
└── README.md
```

Each crate is designed to be as independent as possible, with well-defined interfaces for interaction.

---

## 3. Detailed Design and Improvements

### 3.1. Core and Event Loop

**Responsibilities:**
- Initialize all modules.
- Manage global state.
- Orchestrate startup, shutdown, and configuration updates.
- Dispatch compositor events (e.g., new outputs, input events) and UI updates.

**Improvements:**
- **Concurrency:**  
  - Separate long-running or blocking tasks (e.g., config file watching, IPC commands) into asynchronous tasks or dedicated threads.
  - Use channels (or an event bus) to decouple event dispatch and processing.

**Example Pseudocode:**

```rust
fn main_loop() {
    while !self.should_exit {
        // Process incoming events (from compositor, config, IPC)
        self.dispatch_events();
        
        // Update UI
        self.ui_manager.render_frame();
        
        // Sleep or yield if no events
        std::thread::sleep(Duration::from_millis(16));
    }
}
```

### 3.2. Compositor Abstraction (shell-compositor)

**Responsibilities:**
- Provide a unified interface for Hyprland, sway, and river.
- Handle compositor-specific events and operations (e.g., wallpaper setting, output management).

**Improvements:**
- **Capability Sets:**  
  - Define minimal common functionality in a trait and implement backend-specific extensions.
  - Gracefully degrade features unsupported by a compositor.

**Example Trait:**

```rust
pub trait CompositorBackend {
    fn initialize(&mut self) -> Result<(), CompositorError>;
    fn set_wallpaper(&self, output_id: &str, path: &str) -> Result<(), CompositorError>;
    fn show_overlay(&self, overlay: &Overlay) -> Result<(), CompositorError>;
    // Register callbacks for output changes and input events.
    fn on_new_output<F: Fn(OutputInfo) + Send + 'static>(&mut self, callback: F);
}
```

### 3.3. Configuration Management (shell-config)

**Responsibilities:**
- Parse the configuration file into typed data structures.
- Watch for file changes and validate new configurations.
- Dispatch configuration change events to all subscribers.

**Improvements:**
- **Debouncing:**  
  - Implement a debounce mechanism to handle rapid successive file change events.
- **Fallback Mechanism:**  
  - Maintain a “last known good configuration” so that if validation fails, the system can revert rather than halting or displaying errors.

**Example Flow:**
1. File change detected by the watcher.
2. Debounce events to prevent multiple triggers.
3. Validate new configuration:
   - If valid: Notify shell-core and modules.
   - If invalid: Revert to last known good configuration and trigger an error notification.

### 3.4. UI Layer (shell-ui)

**Responsibilities:**
- Provide reusable immediate-mode UI components using smithay-egui.
- Offer consistent theming and styling across modules.

**Improvements:**
- **State Management:**  
  - Maintain persistent module state separately from transient UI rendering to better support animations and edit modes.
- **Module Isolation:**  
  - Each module should expose its own `ui(&egui::Context)` function while relying on a global UI manager to integrate these components.

**Example UI Module:**

```rust
pub struct StatusBar {
    // Persistent state separate from immediate mode rendering.
    state: StatusBarState,
}

impl StatusBar {
    pub fn ui(&mut self, ctx: &egui::Context) {
        egui::Window::new("Status Bar").show(ctx, |ui| {
            // Use self.state to determine widget layout.
        });
    }
}
```

### 3.5. CLI and IPC (shell-cli)

**Responsibilities:**
- Provide a command-line interface for interacting with the shell.
- Communicate commands to shell-core using a secure IPC mechanism (e.g., UNIX domain sockets).

**Improvements:**
- **Security & Robustness:**  
  - Design a secure protocol with proper authentication and error handling.
  - Ensure that commands (such as toggling UI elements, reloading config, etc.) are processed reliably, even when arriving concurrently.

**Example Flow:**
- The CLI sends a command (e.g., `--reload`) to a UNIX socket.
- Shell-core listens on the socket and dispatches the command to the relevant module.

### 3.6. Feature Modules (shell-modules)

Each module (wallpaper, status bar, notifications, etc.) follows a similar pattern:

- **Initialization:**  
  - Modules are instantiated with references to configuration and the compositor abstraction.
  
- **Configuration Updates:**  
  - Each module implements an `update_config(new_config: &ConfigPart)` function that safely updates its state.
  - Modules declare which parts of the configuration can be hot reloaded and which require a restart.

- **Event Handling:**  
  - Modules subscribe to compositor or global events via the event bus.
  - Multi-monitor setups are handled by listening to output changes, recalculating positions and configurations accordingly.

**Improvements:**
- **Dynamic UI and Edit Modes:**  
  - For widgets (e.g., wallpaper widgets), implement an “edit mode” that cleanly separates UI configuration from persistent state.
- **Inter-Module Communication:**  
  - Use a strongly-typed event system (pub/sub) to minimize coupling between modules.

---

## 4. Cross-Cutting Concerns

### 4.1. Error Handling & Logging

- Use a centralized logging framework (e.g., `tracing` or `log` crate).
- Each module returns well-defined errors, which are logged and can be displayed in the UI as notifications.

### 4.2. Testing and Robustness

- **Unit Tests:** Each module and library crate should have comprehensive unit tests.
- **Integration Tests:** Simulate compositor events, configuration changes, and IPC commands to test cross-module interactions.
- **Dynamic Output Testing:** Special tests for scenarios like monitor plug/unplug events.

### 4.3. Documentation

- Maintain clear inline documentation and a developer guide describing the module interactions, expected lifecycle events, and how to extend functionality.
- Provide a high-level diagram that shows module interactions, event flow, and the IPC mechanism.

---

## 5. Conclusion

This design file presents an improved architecture for the modular desktop shell, incorporating:

- A lean, capability-based compositor abstraction.
- Robust configuration management with debouncing and fallback.
- An event loop that leverages asynchronous patterns and channels for decoupled module communication.
- A secure and reliable CLI/IPC mechanism.
- Careful separation between persistent state and immediate-mode UI rendering.
- Detailed attention to multi-monitor and dynamic output scenarios.

This modular design not only meets current needs for Hyprland but also paves the way for future expansion to other compositors and additional features.

---

*This document serves as a living design artifact. As the project evolves, further refinements and additional modules may be integrated while keeping the overall modular and robust architecture intact.*
