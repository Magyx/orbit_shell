use std::path::PathBuf;

use iced::{
    Length::Fill,
    Task, Theme, executor,
    widget::{container, text},
};
use iced_layershell::to_layer_message;
use module::{OrbitApp, OrbitModule, orbit_module};

#[derive(Clone, Default)]
pub struct Config {
    directory: PathBuf,
}

#[to_layer_message(multi)]
#[derive(Debug)]
pub enum Message {}

pub struct Wallpaper {
    config: Config,
}

impl OrbitModule for Wallpaper {
    fn init_config(_config: &mut serde_yaml::Value) {
        println!("init_config called");
    }

    fn validate_config(_cfg: &serde_yaml::Value) -> Result<(), String> {
        println!("validate_config called");
        Ok(())
    }
}

impl OrbitApp for Wallpaper {
    type Executor = executor::Default;
    type Message = Message;
    type Config = Config;
    type Theme = Theme;

    fn update_config(&mut self, config: &Self::Config) -> iced::Task<Self::Message> {
        self.config = config.clone();
        Task::none()
    }
    fn parse_config(value: &serde_yaml::Value) -> Result<Self::Config, String> {
        // let config = value.
        Ok(Config {
            directory: PathBuf::new(),
        })
    }

    fn new(config: Self::Config) -> (Self, iced::Task<Self::Message>) {
        (Self { config }, Task::none())
    }

    fn namespace(&self) -> String {
        "wallpaper".to_string()
    }

    fn update(&mut self, message: Self::Message) -> iced::Task<Self::Message> {
        match message {
            _ => Task::none(),
        }
    }

    fn view(
        &self,
        _window: iced::window::Id,
    ) -> iced::Element<'_, Self::Message, Self::Theme, iced::Renderer> {
        container(text!("<my wallpaper>"))
            .width(Fill)
            .height(Fill)
            .into()
    }
}

orbit_module! {
    name = "wallpaper",
    app = crate::Wallpaper,
    spawn_on_startup = true,
    commands = [],
}
