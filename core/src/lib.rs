use std::{collections::HashMap, path::PathBuf, sync::Arc};

use derive_debug::Dbg;
use iced::{
    futures::{SinkExt, Stream},
    stream,
    widget::text,
    window, Subscription, Task,
};
use iced_layershell::{
    build_pattern::{self, MainSettings},
    settings::{LayerShellSettings, StartMode},
    to_layer_message, MultiApplication,
};

use ipc::IpcCommand;
use module::{ShellApplication, ShellMessage};
use module_loader::{load_modules, Module};

mod config;
mod error_display;
mod helpers;
pub mod ipc;
mod module_loader;

pub async fn run(config_path: Option<PathBuf>) -> Result<(), String> {
    println!("Starting Orbit...");

    let config_dir = match config_path {
        Some(path) => path,
        None => helpers::xdg_config_home(),
    };
    let _ = config::ensure_config_file(&config_dir);
    let _ = config::ensure_modules_dir(&config_dir);

    let config = config::load_config(&config_dir)?;

    let modules = load_modules(&config_dir)?;
    for module in modules.iter() {
        module.module.init_config(&config);
    }

    build_pattern::daemon(
        OrbitCore::namespace,
        OrbitCore::update,
        OrbitCore::view,
        OrbitCore::remove_id,
    )
    .theme(OrbitCore::theme)
    .style(OrbitCore::style)
    .subscription(OrbitCore::subscription)
    .scale_factor(OrbitCore::scale_factor)
    .settings(MainSettings {
        layer_settings: LayerShellSettings {
            start_mode: StartMode::Background,
            ..Default::default()
        },
        ..Default::default()
    })
    .run_with(|| OrbitCore::new((config_dir, config, modules)))
    .map_err(|error| format!("Orbit failed to start: {}", error))
}

#[to_layer_message(multi)]
#[derive(Dbg, Clone)]
enum OrbitMessage {
    Startup,
    IpcReceived(IpcCommand),
    Module {
        id: window::Id,
        #[dbg(skip)]
        message: Arc<dyn ShellMessage>,
    },
}

struct OrbitCore {
    error_window_id: window::Id,
    config_path: PathBuf,
    config: toml::Value,
    modules: Vec<Module>,
    windows: HashMap<window::Id, Box<dyn ShellApplication>>,
}

impl OrbitCore {
    fn get_validation_errors(&self, config: &toml::Value) -> Vec<String> {
        let mut errors = vec!["Test".to_string()];
        for module in self.modules.iter() {
            if let Err(e) = module.module.validate_config(&config) {
                errors.push(format!(
                    "Validation failed for module {}: {}",
                    module.manifest.name, e
                ));
            }
        }
        errors
    }

    fn spawn_layer_window(
        &mut self,
        id: window::Id,
        app: Box<dyn ShellApplication>,
    ) -> Task<OrbitMessage> {
        let exists = self.windows.remove(&id).is_some();
        self.windows.insert(id, app);

        let spawn_task = Task::done(OrbitMessage::NewLayerShell {
            id,
            settings: self.windows[&id].layer_settings(),
        });
        if exists {
            window::close(id).chain(spawn_task)
        } else {
            spawn_task
        }
    }

    fn close_layer_window(&mut self, id: window::Id) -> Task<OrbitMessage> {
        if self.windows.remove(&id).is_some() {
            iced::window::close(id)
        } else {
            Task::none()
        }
    }

    fn ipc_subscription() -> impl Stream<Item = OrbitMessage> {
        stream::channel(100, |output| async move {
            tokio::spawn(async move {
                ipc::subscribe_ipc(|cmd| {
                    let mut output = output.clone();
                    async move {
                        output.send(OrbitMessage::IpcReceived(cmd)).await.unwrap();
                    }
                })
                .await;
            });
        })
    }
}

impl MultiApplication for OrbitCore {
    type Executor = iced::executor::Default;
    type Message = OrbitMessage;
    type Flags = (PathBuf, toml::Value, Vec<Module>);
    type Theme = iced::Theme;

    fn new(flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let (config_path, config, modules) = flags;
        (
            Self {
                error_window_id: window::Id::unique(),
                config_path,
                config,
                modules,
                windows: HashMap::new(),
            },
            Task::done(OrbitMessage::Startup),
        )
    }

    fn namespace(&self) -> String {
        "orbit_shell".into()
    }

    fn remove_id(&mut self, id: window::Id) {
        if let Some(module) = self.windows.get_mut(&id) {
            module.shutdown();
        }
        self.windows.remove(&id);
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            OrbitMessage::Startup => {
                let errors = self.get_validation_errors(&self.config);

                if !errors.is_empty() {
                    let error_bar = error_display::ErrorBar::new(errors);
                    self.spawn_layer_window(self.error_window_id, error_bar)
                } else {
                    Task::none()
                }
            }
            OrbitMessage::IpcReceived(cmd) => {
                match cmd {
                    IpcCommand::Reload => {
                        let new_config = match config::load_config(&self.config_path) {
                            Ok(cfg) => cfg,
                            Err(e) => {
                                println!("Config reload failed: {}", e);
                                return Task::none();
                            }
                        };

                        let errors = self.get_validation_errors(&new_config);

                        if !errors.is_empty() {
                            let error_bar = error_display::ErrorBar::new(errors);
                            self.spawn_layer_window(self.error_window_id, error_bar)
                        } else {
                            self.config = new_config;
                            self.close_layer_window(self.error_window_id)
                        }
                    }
                    IpcCommand::Toggle { module: _module } => {
                        // TODO: look for an existing shellapp and window::close(id)
                        // or create new through shellmodule
                        Task::none()
                    }
                    IpcCommand::Exit => iced::exit(),
                }
            }
            OrbitMessage::Module {
                id: window_id,
                message: msg,
            } => {
                if let Some(module) = self.windows.get_mut(&window_id) {
                    let task = module.update(msg);
                    return task.map(move |m| OrbitMessage::Module {
                        id: window_id,
                        message: m,
                    });
                }
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn view(
        &self,
        window: iced::window::Id,
    ) -> iced::Element<'_, Self::Message, Self::Theme, iced::Renderer> {
        if let Some(module) = self.windows.get(&window) {
            return module
                .view()
                .map(move |msg| OrbitMessage::Module {
                    id: window,
                    message: msg,
                })
                .into();
        }
        text("Uh oh ;-;").into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::batch([Subscription::run(Self::ipc_subscription)])
    }
}
