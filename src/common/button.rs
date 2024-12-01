pub mod style {
    use iced::widget::button::{danger, primary, secondary, Status, Style};
    use iced::{border::radius, Theme};

    #[allow(dead_code)]
    #[derive(Default, Debug, Clone, Copy)]
    pub enum Class {
        #[default]
        Primary,
        Secondary,
        Danger,
    }

    fn get_style(theme: &Theme, status: Status, class: Class) -> Style {
        match class {
            Class::Primary => primary(theme, status),
            Class::Secondary => secondary(theme, status),
            Class::Danger => danger(theme, status),
        }
    }

    #[allow(dead_code)]
    pub fn rounded_button(theme: &Theme, status: Status, class: Class) -> Style
    {
        let mut style = get_style(theme, status, class);
        style.border.radius = radius(10);
        style
    }
}

use iced::widget::{button, Button};
use iced::{Element, Theme};
use iced::advanced;

#[macro_export]
macro_rules! rounded_button {
    ($content:expr) => {
        rounded_button($content, None)
    };
    ($content:expr, $class:expr) => {
        rounded_button($content, Some($class))
    };
}

#[allow(dead_code)]
pub fn rounded_button<'a, Message, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    class: Option<style::Class>,
) -> Button<'a, Message, Theme, Renderer>
where
    Renderer: advanced::Renderer,
{
    button(content)
        .style(move |theme, status| style::rounded_button(theme, status, class.unwrap_or_default()))
}


