pub mod style {
    use iced::widget::container::Style;
    use iced::{Border, Theme};

    #[allow(dead_code)]
    pub fn border<'a>(theme: &'a Theme) -> Style {
        let palette = theme.extended_palette();
    
        Style {
            border: Border {
                width: 1.0,
                radius: 0.0.into(),
                color: palette.background.strong.color,
            },
            ..Style::default()
        }
    }
}