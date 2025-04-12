use iced::Task;
use iced_layershell::reexport::NewLayerShellSettings;
use serde::Deserialize;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct ModuleManifest {
    pub name: String,
    pub library: String,
    pub commands: Vec<String>,
}

pub trait ShellModule: Send {
    fn create_application(&self, config: &toml::Value) -> Box<dyn ShellApplication>;

    fn init_config(&self, config: &toml::Value);
    fn validate_config(&self, new_config: &toml::Value) -> Result<(), String>;
}

pub trait ShellMessage: Send + Sync {}

pub trait ShellApplication {
    fn layer_settings(&self) -> NewLayerShellSettings;

    fn update(&mut self, message: Arc<dyn ShellMessage>) -> Task<Arc<dyn ShellMessage>>;
    fn view(&self) -> iced::Element<'_, Arc<dyn ShellMessage>>;
    fn update_config(&mut self, new_config: &toml::Value);
    fn shutdown(&mut self);
}
