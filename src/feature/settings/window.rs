use iced::{Element, Subscription};
use iced::widget::container;

#[derive(Default, Clone)]
pub struct Window;

#[derive(Debug, Clone)]
pub enum Message {
    
}

impl Window {
    pub fn update(&mut self, _message: Message) {}

    pub fn view(&self) -> Element<'static, Message> {
        container("No settings available")
        .into()
    }

    pub fn subscribe() -> Subscription<crate::Message> {
        Subscription::none()
    }
}