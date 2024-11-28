use iced::{Element, Renderer, Subscription, Task, window};
use iced_layershell::reexport::Anchor;
use iced_layershell::settings::LayerShellSettings;
use iced_layershell::{DefaultStyle, build_pattern::MainSettings};

/// Main trait a user implements to build a module.
#[allow(unused_variables)]
pub trait OrbitApp: Sized + 'static {
    type Executor: iced::Executor;
    type Message: std::fmt::Debug + Send + 'static;
    type Config: Default + Clone + Send + Sync + 'static;
    type Theme: Default + DefaultStyle + 'static;

    fn parse_config(value: &serde_yaml::Value) -> Result<Self::Config, String>;

    fn update_config(&mut self, config: &Self::Config) -> Task<Self::Message> {
        Task::none()
    }
    fn handle_command(&self, command: String) -> Task<Self::Message> {
        Task::none()
    }

    fn new(config: Self::Config) -> (Self, Task<Self::Message>);

    fn namespace(&self) -> String;
    fn update(&mut self, message: Self::Message) -> Task<Self::Message>;
    fn view(&self, window: window::Id) -> Element<'_, Self::Message, Self::Theme, Renderer>;

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::none()
    }

    fn remove_id(&mut self, id: window::Id) {}

    fn main_settings() -> MainSettings {
        MainSettings {
            layer_settings: LayerShellSettings {
                start_mode: iced_layershell::settings::StartMode::Active,
                layer: iced_layershell::reexport::Layer::Top,
                size: Some((720, 480)),
                anchor: Anchor::empty(),
                keyboard_interactivity: iced_layershell::reexport::KeyboardInteractivity::OnDemand,
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

/// Optional trait for setting up config defaults and validation.
pub trait OrbitModule {
    fn init_config(_config: &mut serde_yaml::Value) {}
    fn validate_config(_cfg: &serde_yaml::Value) -> Result<(), String> {
        Ok(())
    }
}
