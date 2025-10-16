use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::Duration,
};

use iced::{
    Length, Task,
    widget::{button, column, container, row, scrollable, text},
    window,
};
use iced_layershell::{
    MultiApplication,
    reexport::{Anchor, KeyboardInteractivity, Layer},
    settings::{LayerShellSettings, Settings, StartMode},
    to_layer_message,
};
use tokio::sync::Notify;

const LAYER_SETTINGS: LayerShellSettings = LayerShellSettings {
    keyboard_interactivity: KeyboardInteractivity::None,
    size: Some((0, 40)),
    exclusive_zone: 40,
    anchor: Anchor::Top.union(Anchor::Left).union(Anchor::Right),
    start_mode: StartMode::AllScreens,
    layer: Layer::Top,
    margin: (4, 4, 4, 4),
    events_transparent: false,
};

pub struct DialogHandle {
    handle: JoinHandle<()>,
    shutdown_flag: Arc<AtomicBool>,
}

impl DialogHandle {
    pub fn stop(self) {
        self.shutdown_flag
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let _ = self.handle.join();
    }
}

pub fn show(kind: Kind) -> DialogHandle {
    let shutdown_flag = Arc::new(AtomicBool::new(false));
    let flag_for_thread = Arc::clone(&shutdown_flag);

    let handle = std::thread::spawn(move || {
        let flags = match kind {
            Kind::Error(items) => (DialogStyle::Error, items, None, flag_for_thread),
            Kind::Confirmation { message, ctx } => {
                (DialogStyle::Info, vec![message], Some(ctx), flag_for_thread)
            }
        };

        let settings = Settings {
            flags,
            layer_settings: LAYER_SETTINGS,
            ..Default::default()
        };

        if let Err(e) = Dialog::run(settings) {
            eprintln!("Dialog failed: {e}");
            std::process::exit(1);
        }
    });

    DialogHandle {
        handle,
        shutdown_flag,
    }
}

#[derive(Clone)]
pub struct ConfirmCtx {
    pub confirmed: Arc<AtomicBool>,
    pub notify: Arc<Notify>,
}

impl ConfirmCtx {
    pub fn new() -> Self {
        let confirmed = Arc::new(AtomicBool::new(false));
        let notify = Arc::new(Notify::new());

        Self { confirmed, notify }
    }

    pub async fn confirmed(&self) -> bool {
        self.notify.notified().await;
        self.confirmed.load(Ordering::SeqCst)
    }

    pub fn yes(&self) {
        self.confirmed
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.notify.notify_one();
    }

    pub fn no(&self) {
        self.confirmed
            .store(false, std::sync::atomic::Ordering::SeqCst);
        self.notify.notify_one();
    }
}

pub enum Kind {
    Error(Vec<String>),
    Confirmation { message: String, ctx: ConfirmCtx },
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
    CheckShutdown,
    Yes,
    No,
}

struct Dialog {
    shutdown_flag: Arc<AtomicBool>,
    name: String,
    style: DialogStyle,
    messages: Vec<String>,
    ctx: Option<ConfirmCtx>,
}

impl MultiApplication for Dialog {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Flags = (
        DialogStyle,
        Vec<String>,
        Option<ConfirmCtx>,
        Arc<AtomicBool>,
    );
    type Theme = iced::Theme;

    fn new(flags: Self::Flags) -> (Self, iced::Task<Self::Message>) {
        let (style, messages, ctx, shutdown_flag) = flags;
        (
            Self {
                shutdown_flag,
                name: match style {
                    DialogStyle::Error => "error".to_string(),
                    DialogStyle::Info => "confirmation".to_string(),
                },
                style,
                messages,
                ctx,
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
                if let Some(ctx) = self.ctx.as_mut() {
                    ctx.yes()
                }
                iced::exit()
            }
            Message::No => {
                if let Some(ctx) = self.ctx.as_mut() {
                    ctx.no()
                }
                iced::exit()
            }
            Message::CheckShutdown => {
                if self.shutdown_flag.load(std::sync::atomic::Ordering::SeqCst) {
                    iced::exit()
                } else {
                    Task::none()
                }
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
            .map(text)
            .fold(column!().spacing(2), |col, line| col.push(line));

        let buttons = self.ctx.as_ref().map(|_| {
            row![
                button("Yes").on_press(Message::Yes),
                button("No").on_press(Message::No)
            ]
        });
        container(scrollable(column![errors].push_maybe(buttons).padding(10)).width(Length::Fill))
            .style(|theme| {
                let mut style = container::rounded_box(theme);
                match self.style {
                    DialogStyle::Error => {
                        style.background =
                            Some(theme.extended_palette().danger.strong.color.into());
                        style.text_color = Some(theme.extended_palette().danger.strong.text);
                    }
                    DialogStyle::Info => {
                        style.background =
                            Some(theme.extended_palette().primary.strong.color.into());
                        style.text_color = Some(theme.extended_palette().primary.strong.text);
                    }
                }
                style
            })
            .width(Length::Fill)
            .into()
    }

    fn subscription(&self) -> iced::Subscription<Self::Message> {
        iced::time::every(Duration::from_millis(200)).map(|_| Message::CheckShutdown)
    }
}
