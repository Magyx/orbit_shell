use iced::{
    widget::{column, container, text},
    Element, Length, Theme,
};
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings};
use std::sync::Arc;

use module::{ShellApplication, ShellMessage};

#[derive(Default)]
pub struct ErrorBar {
    errors: Vec<String>,
}

impl ErrorBar {
    pub fn new(errors: Vec<String>) -> Box<dyn ShellApplication> {
        Box::new(Self { errors })
    }
}

impl ShellApplication for ErrorBar {
    fn update(&mut self, _message: Arc<dyn ShellMessage>) -> iced::Task<Arc<dyn ShellMessage>> {
        iced::Task::none()
    }

    fn view(&self) -> Element<'_, Arc<dyn ShellMessage>, Theme> {
        let error_column = self
            .errors
            .iter()
            .map(|err| text(err))
            .fold(column!().spacing(2), |col, line| col.push(line));

        container(error_column)
            .padding(10)
            .width(Length::Fill)
            .into()
    }

    fn update_config(&mut self, _new_config: &toml::Value) {}

    fn shutdown(&mut self) {}

    fn layer_settings(&self) -> NewLayerShellSettings {
        NewLayerShellSettings {
            size: Some((400, 40)),
            anchor: Anchor::Bottom | Anchor::Right,
            layer: Layer::Overlay,
            margin: Some((0, 20, 20, 0)),
            keyboard_interactivity: KeyboardInteractivity::None,
            ..Default::default()
        }
    }
}
