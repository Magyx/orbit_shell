use iced::{
    Length, Task,
    widget::{button, column, row, text},
    window,
};
use iced_layershell::{
    MultiApplication,
    reexport::{Anchor, KeyboardInteractivity, Layer},
    settings::{LayerShellSettings, Settings, StartMode},
    to_layer_message,
};
use tokio::task::JoinHandle;

const LAYER_SETTINGS: LayerShellSettings = LayerShellSettings {
    keyboard_interactivity: KeyboardInteractivity::None,
    size: Some((0, 40)),
    exclusive_zone: 40,
    anchor: Anchor::Top.union(Anchor::Left).union(Anchor::Right),
    start_mode: StartMode::AllScreens,
    layer: Layer::Top,
    margin: (0, 0, 0, 0),
    events_transparent: false,
};

pub fn show(kind: Kind) -> JoinHandle<()> {
    tokio::task::spawn(async {
        let flags = match kind {
            Kind::Error(items) => (DialogStyle::Error, items, None, None),
            Kind::Confirmation {
                message,
                on_yes,
                on_no,
            } => (DialogStyle::Info, vec![message], on_yes, on_no),
        };
        if let Err(e) = Dialog::run(Settings {
            flags,
            layer_settings: LAYER_SETTINGS,
            ..Default::default()
        }) {
            eprintln!("Dialog failed: {e}");
            std::process::exit(1);
        }
    })
}

pub enum Kind {
    Error(Vec<String>),
    Confirmation {
        message: String,
        on_yes: Option<Box<dyn FnOnce() + Send>>,
        on_no: Option<Box<dyn FnOnce() + Send>>,
    },
}

#[derive(Default)]
enum DialogStyle {
    #[default]
    Error,
    Info,
}

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
enum Message {
    Yes,
    No,
}

struct Dialog {
    name: String,
    style: DialogStyle,
    messages: Vec<String>,
    on_yes: Option<Box<dyn FnOnce() + Send>>,
    on_no: Option<Box<dyn FnOnce() + Send>>,
}

impl MultiApplication for Dialog {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Flags = (
        DialogStyle,
        Vec<String>,
        Option<Box<dyn FnOnce() + Send>>,
        Option<Box<dyn FnOnce() + Send>>,
    );
    type Theme = iced::Theme;

    fn new(flags: Self::Flags) -> (Self, iced::Task<Self::Message>) {
        let (style, messages, on_yes, on_no) = flags;
        (
            Self {
                name: match style {
                    DialogStyle::Error => "error".to_string(),
                    DialogStyle::Info => "confirmation".to_string(),
                },
                style,
                messages,
                on_yes,
                on_no,
            },
            Task::none(),
        )
    }

    fn namespace(&self) -> String {
        format!("orbit_{}", self.name)
    }

    fn update(&mut self, message: Self::Message) -> iced::Task<Self::Message> {
        match message {
            Message::Yes => {
                if let Some(f) = self.on_yes.take() {
                    f();
                }
                iced::exit()
            }
            Message::No => {
                if let Some(f) = self.on_no.take() {
                    f();
                }
                iced::exit()
            }
            _ => Task::none(),
        }
    }

    fn view(
        &self,
        _window: window::Id,
    ) -> iced::Element<'_, Self::Message, Self::Theme, iced::Renderer> {
        let errors = self
            .messages
            .iter()
            .map(|e| text(e))
            .fold(column!().spacing(2), |col, line| col.push(line));

        let buttons = if self.on_yes.is_some() || self.on_no.is_some() {
            Some(
                row!()
                    .push_maybe(
                        self.on_yes
                            .as_ref()
                            .map(|_| button("Yes").on_press(Message::Yes)),
                    )
                    .push_maybe(
                        self.on_no
                            .as_ref()
                            .map(|_| button("No").on_press(Message::No)),
                    ),
            )
        } else {
            None
        };

        column![errors]
            .push_maybe(buttons)
            .padding(10)
            .width(Length::Fill)
            .into()
    }
}
