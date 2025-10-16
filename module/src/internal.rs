use std::{
    hash::Hash,
    pin::Pin,
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender},
    },
    thread::JoinHandle,
};

use iced::advanced::subscription::{Event, Recipe};
use iced::{Element, Renderer, Subscription, Task, futures::Stream, window};
use iced_layershell::{MultiApplication, to_layer_message};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ModuleManifest {
    pub name: String,
    pub library: String,
    pub commands: Vec<String>,
    pub spawn_on_startup: bool,
}

pub trait ModuleHandle: Send + Sync {
    fn update_config(&self, config: &serde_yaml::Value);
    fn send_command(&self, cmd: String);
    fn shutdown(&self);
}

pub trait OrbitModuleSpec: Send + Sync {
    fn manifest(&self) -> ModuleManifest;
    fn init_config(&self, _config: &mut serde_yaml::Value);
    fn validate_config(&self, _cfg: &serde_yaml::Value) -> Result<(), String>;
    fn spawn(&self, config: &serde_yaml::Value) -> (Box<dyn ModuleHandle>, JoinHandle<()>);
}

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
pub enum OrbitMessage<M> {
    Message(M),
    ConfigReload(serde_yaml::Value),
    Command(String),
    Shutdown,
}

#[allow(dead_code)]
pub struct Relay<M> {
    sender: Sender<OrbitMessage<M>>,
    receiver: Arc<Mutex<Receiver<OrbitMessage<M>>>>,
}

#[allow(dead_code)]
impl<M: Send> Relay<M> {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Self {
            sender: tx,
            receiver: Arc::new(Mutex::new(rx)),
        }
    }

    pub fn sender(&self) -> &Sender<OrbitMessage<M>> {
        &self.sender
    }

    pub fn receiver(&self) -> Arc<Mutex<Receiver<OrbitMessage<M>>>> {
        self.receiver.clone()
    }
}

impl<M: Send> Default for Relay<M> {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
pub struct AppModuleHandle<M> {
    tx: Sender<OrbitMessage<M>>,
}

#[allow(dead_code)]
impl<M: Send + 'static> AppModuleHandle<M> {
    pub fn new(tx: Sender<OrbitMessage<M>>) -> Self {
        Self { tx }
    }
}

impl<M: Send + 'static> ModuleHandle for AppModuleHandle<M> {
    fn update_config(&self, config: &serde_yaml::Value) {
        let _ = self.tx.send(OrbitMessage::ConfigReload(config.clone()));
    }

    fn send_command(&self, cmd: String) {
        let _ = self.tx.send(OrbitMessage::Command(cmd));
    }

    fn shutdown(&self) {
        let _ = self.tx.send(OrbitMessage::Shutdown);
    }
}

pub struct OrbitAdapter<A: super::OrbitApp> {
    app: A,
    relay: Relay<A::Message>,
}

impl<A: super::OrbitApp> OrbitAdapter<A> {
    pub fn new(
        (app, task): (A, Task<A::Message>),
        relay: Relay<A::Message>,
    ) -> (Self, Task<OrbitMessage<A::Message>>) {
        (Self { app, relay }, task.map(OrbitMessage::Message))
    }
}

impl<A> MultiApplication for OrbitAdapter<A>
where
    A: super::OrbitApp,
{
    type Executor = A::Executor;
    type Message = OrbitMessage<A::Message>;
    type Flags = (A, Task<A::Message>);
    type Theme = A::Theme;

    fn new(flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let (app, task) = flags;
        (
            Self {
                app,
                relay: Relay::new(),
            },
            task.map(OrbitMessage::Message),
        )
    }

    fn namespace(&self) -> String {
        self.app.namespace()
    }

    fn update(&mut self, msg: Self::Message) -> Task<Self::Message> {
        match msg {
            OrbitMessage::Message(m) => self.app.update(m).map(OrbitMessage::Message),
            OrbitMessage::ConfigReload(cfg) => {
                if let Ok(parsed) = A::parse_config(&cfg) {
                    self.app = A::new(parsed).0;
                }
                Task::none()
            }
            OrbitMessage::Command(cmd) => self.app.handle_command(cmd).map(OrbitMessage::Message),
            OrbitMessage::Shutdown => iced::exit(),
            _ => Task::none(),
        }
    }

    fn view(&self, id: window::Id) -> Element<'_, Self::Message, Self::Theme, Renderer> {
        self.app.view(id).map(OrbitMessage::Message)
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        iced::Subscription::batch([
            iced::advanced::subscription::from_recipe(ReceiverRecipe {
                id: "orbit-relay",
                receiver: self.relay.receiver(),
            }),
            self.app.subscription().map(OrbitMessage::Message),
        ])
    }

    fn remove_id(&mut self, id: window::Id) {
        self.app.remove_id(id)
    }
}

struct ReceiverRecipe<M> {
    id: &'static str,
    receiver: Arc<Mutex<Receiver<OrbitMessage<M>>>>,
}

impl<M> Recipe for ReceiverRecipe<M>
where
    M: Send + 'static,
{
    type Output = OrbitMessage<M>;

    fn hash(&self, h: &mut iced::advanced::subscription::Hasher) {
        self.id.hash(h)
    }

    fn stream(
        self: Box<Self>,
        _i: Pin<Box<dyn Stream<Item = Event> + Send>>,
    ) -> Pin<Box<dyn Stream<Item = Self::Output> + Send>> {
        let rx = self.receiver.clone();
        let s = iced::futures::stream::unfold(rx, |rx| async move {
            let msg = rx.lock().unwrap().recv().ok();
            msg.map(|m| (m, rx))
        });
        Box::pin(s)
    }
}
