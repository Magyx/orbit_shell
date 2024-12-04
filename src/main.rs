#[macro_use]
mod utils;
mod common;
mod feature;

use feature::settings;
use feature::wallpaper::Scene;

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use hyprland::event_listener::AsyncEventListener;
use hyprland::data::Monitors;
use hyprland::shared::HyprData;

use iced::futures::{SinkExt, Stream};
use iced::widget::horizontal_space;
use iced::{stream, window, Element, Settings, Subscription, Task, Theme};

#[tokio::main]
async fn main() -> iced::Result {
    iced::daemon(DesktopShell::title, DesktopShell::update, DesktopShell::view)
    .subscription(DesktopShell::subscribe)
    .theme(|_, _| Theme::default())
    .settings(Settings::default())
    .run_with(DesktopShell::new)
}

struct DesktopShell {
    wallpaper_scenes: Arc<RwLock<BTreeMap<u64, WallpaperScene>>>,
    settings: Arc<RwLock<Option<Arc<RwLock<feature::settings::Window>>>>>,
}

#[derive(Clone)]
struct WallpaperScene {
    monitor_name: String,
    scene: Arc<RwLock<Scene>>,
}

#[derive(Debug, Clone, PartialEq)]
enum WindowType {
    Wallpaper(u64, String),
    Settings,
}

#[derive(Debug, Clone)]
enum Message {
    MonitorConnected(String),
    MonitorDisconnected(String),
    ConfigReloaded,

    WindowOpened(WindowType),
    WindowClosed(WindowType),

    WallpaperMessage(u64, feature::wallpaper::Message),
    SettingsMessage(feature::settings::Message),
}

impl DesktopShell {
    fn new() -> (Self, Task<Message>) {
        (
            Self {
                wallpaper_scenes: Arc::new(RwLock::new(BTreeMap::new())),
                settings: Arc::new(RwLock::new(None)),
            },
            Task::stream(hyprland_listener()),
        )
    }

    fn title(&self, window: window::Id) -> String {
        format!("DesktopShell - {}", window)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowOpened(window_type) => {
                if let WindowType::Wallpaper(id, monitor_name) = window_type {
                    let wallpaper_scene = WallpaperScene {
                        monitor_name,
                        scene: Arc::new(RwLock::new(Scene::default())),
                    };
                    self.wallpaper_scenes.write().unwrap().insert(id, wallpaper_scene);
                    Task::none()
                } else if window_type == WindowType::Settings {
                    let settings = Arc::new(RwLock::new(feature::settings::Window::default()));
                    *self.settings.write().unwrap() = Some(settings);
                    Task::none()
                } else {
                    panic!("Unknown window type: {:?}", window_type);
                }
            },
            Message::WindowClosed(window_type) => {
                if let WindowType::Wallpaper(id, _) = window_type {
                    self.wallpaper_scenes.write().unwrap().remove(&id);
                    Task::none()
                } else if window_type == WindowType::Settings {
                    *self.settings.write().unwrap() = None;
                    Task::none()
                } else {
                    panic!("Unknown window type: {:?}", window_type);
                }
            },

            Message::MonitorConnected(monitor) => {
                window::open(window::Settings::default())
                .1
                .map(move |id| Message::WindowOpened(WindowType::Wallpaper(id.to_string().parse().unwrap(), monitor.clone())))
            },
            Message::MonitorDisconnected(monitor) => {
                self.wallpaper_scenes.write().unwrap().retain(|_, scene| scene.monitor_name != monitor);
                Task::none()
            },
            Message::ConfigReloaded => {
                Task::none()
            },

            Message::WallpaperMessage(id, message) => {
                if let Some(scene_wrapper) = self.wallpaper_scenes.read().unwrap().get(&id) {
                    if let Ok(mut scene) = scene_wrapper.scene.write() {
                        return scene.update(message).map(move |m| Message::WallpaperMessage(id, m));
                    }
                }
                Task::none()
            },
            Message::SettingsMessage(message) => {
                if let Some(settings_arc) = &*self.settings.read().unwrap() {
                    if let Ok(mut settings) = settings_arc.write() {
                        settings.update(message);
                    }
                }
                Task::none()
            },
        }
    }

    fn view(&self, id: window::Id) -> Element<Message> {
        let id = id.to_string().parse().unwrap();
        let wallpaper_scenes = self.wallpaper_scenes.read().unwrap();
        if let Some(scene_wrapper) = wallpaper_scenes.get(&id) {
            let scene = scene_wrapper.scene.read().unwrap();
            let view = scene.view();
            view.map(move |m| Message::WallpaperMessage(id, m)).into()
        } else if let Some(settings_arc) = &*self.settings.read().unwrap() {
            let settings = settings_arc.read().unwrap();
            let view = settings.view();
            view.map(Message::SettingsMessage).into()
        } else {
            horizontal_space().into()
        }
    }

    fn subscribe(&self) -> Subscription<Message> {
        Subscription::batch(vec![
            Scene::subscribe(),
            settings::Window::subscribe(),
            window::close_events().map(|id| Message::WindowClosed(WindowType::Wallpaper(id.to_string().parse().unwrap(), "".to_string())))
        ])
    }
}

fn hyprland_listener() -> impl Stream<Item = Message> {
    stream::channel(100, |mut sender| async move {
        println!("Starting Hyprland listener");
        let monitors = Monitors::get_async().await;
        if let Ok(monitors) = monitors {
            // for monitor in monitors {
            //     let _ = sender.send(Message::MonitorConnected(monitor.name)).await;
            // }
            let monitors: Vec<_> = monitors.into_iter().collect();
            let _ = sender.send(Message::MonitorConnected(monitors[0].name.clone())).await;
        }
        
        let mut event_listener = AsyncEventListener::new();
        let sender_clone = sender.clone();
        event_listener.add_monitor_added_handler(move |m| {
            let mut sender = sender_clone.clone();
            Box::pin(async move {
                println!("Monitor added");
                let _ = sender.send(Message::MonitorConnected(m.name)).await;
            })
        });
        let sender_clone = sender.clone();
        event_listener.add_monitor_removed_handler(move |m| {
            let mut sender = sender_clone.clone();
            Box::pin(async move {
                println!("Monitor removed");
                let _ = sender.send(Message::MonitorDisconnected(m)).await;
            })
        });
        let sender_clone = sender.clone();
        event_listener.add_config_reloaded_handler(move || {
            let mut sender = sender_clone.clone();
            Box::pin(async move {
                println!("Config reloaded");
                let _ = sender.send(Message::ConfigReloaded).await;
            })
        });
        let _ = event_listener.start_listener_async().await;
    })
}
