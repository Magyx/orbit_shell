use iced::{Theme, executor};
use iced_layershell::to_layer_message;
use module::{OrbitApp, OrbitModule, orbit_module};

#[to_layer_message(multi)]
#[derive(Debug)]
pub enum Message {}

pub struct Wallpaper;

impl OrbitModule for Wallpaper {}

impl OrbitApp for Wallpaper {
    type Executor = executor::Default;
    type Message = Message;
    type Config = ();
    type Theme = Theme;

    fn parse_config(value: &toml::Value) -> Result<Self::Config, String> {
        todo!()
    }

    fn new(config: Self::Config) -> (Self, iced::Task<Self::Message>) {
        todo!()
    }

    fn namespace(&self) -> String {
        todo!()
    }

    fn update(&mut self, message: Self::Message) -> iced::Task<Self::Message> {
        todo!()
    }

    fn view(
        &self,
        window: iced::window::Id,
    ) -> iced::Element<'_, Self::Message, Self::Theme, iced::Renderer> {
        todo!()
    }
}

orbit_module! {
    name = "wallpaper",
    app = crate::Wallpaper,
    spawn_on_startup = true,
    commands = [],
}
