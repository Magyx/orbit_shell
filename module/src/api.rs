use iced::{Element, Renderer, Subscription, Task, window};
use iced_layershell::{DefaultStyle, build_pattern::MainSettings};

/// Main trait a user implements to build a module.
pub trait OrbitApp: Sized + 'static {
    type Executor: iced::Executor;
    type Message: std::fmt::Debug + Send + 'static;
    type Config: Default + Clone + Send + Sync + 'static;
    type Theme: Default + DefaultStyle + 'static;

    fn parse_config(value: &toml::Value) -> Result<Self::Config, String>;

    fn update_config(&self, _config: &Self::Config) -> Task<Self::Message> {
        Task::none()
    }
    fn handle_command(&self, _command: String) -> Task<Self::Message> {
        Task::none()
    }

    fn new(config: Self::Config) -> (Self, Task<Self::Message>);

    fn namespace(&self) -> String;
    fn update(&mut self, message: Self::Message) -> Task<Self::Message>;
    fn view(&self, window: window::Id) -> Element<'_, Self::Message, Self::Theme, Renderer>;

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::none()
    }

    fn remove_id(&mut self, _id: window::Id) {}

    fn main_settings() -> MainSettings {
        MainSettings::default()
    }
}

/// Optional trait for setting up config defaults and validation.
pub trait OrbitModule {
    fn init_config(_config: &mut toml::Value) {}
    fn validate_config(_cfg: &toml::Value) -> Result<(), String> {
        Ok(())
    }
}
