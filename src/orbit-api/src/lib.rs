use std::{any::Any, fmt, pin::Pin, sync::Arc, time::Duration};

use serde::{Serialize, de::DeserializeOwned};
use ui::{sctk::SctkEvent, widget::Element};

pub use orbit_macros::orbit_config;
pub use orbit_macros::orbit_plugin;
pub use tracing;
pub use ui;
pub use ui::render::texture::TextureHandle;
pub use ui::task::RawImage;
#[doc(hidden)]
pub mod runtime;
pub use resource::*;
#[doc(hidden)]
pub use schemars;
#[doc(hidden)]
pub use serde;
#[doc(hidden)]
pub use serde_json;
#[doc(hidden)]
pub use yaml_serde;

mod resource;

pub type Event<M> = ui::event::Event<M, SctkEvent>;
pub type Engine<'a> = ui::graphics::Engine<'a>;

pub type AnyMsg = Box<dyn Any>;
pub type SendMsg = Box<dyn Any + Send>;
pub type MsgFactory = Box<dyn Fn() -> SendMsg + Send + 'static>;

pub type BoxFuture<M> = Pin<Box<dyn Future<Output = M> + Send + 'static>>;

pub enum Task<M: 'static> {
    None,
    Batch(Vec<Task<M>>),

    RedrawTarget,
    RedrawModule,
    ExitModule,
    ExitOrbit,

    Ui(ui::task::Task<M>),
}
impl<M: 'static> Task<M> {
    pub fn batch(tasks: impl IntoIterator<Item = Task<M>>) -> Self {
        Self::Batch(tasks.into_iter().collect())
    }

    pub fn perform<T, Fut, F>(work: Fut, then: F) -> Self
    where
        T: Send + 'static,
        Fut: Future<Output = T> + Send + 'static,
        F: FnOnce(T) -> M + 'static,
    {
        Self::Ui(ui::task::Task::perform(work, then))
    }

    /// Run a blocking closure off-thread — decode, IO, hashing.
    pub fn blocking<T, W, F>(work: W, then: F) -> Self
    where
        T: Send + 'static,
        W: FnOnce() -> T + Send + 'static,
        F: FnOnce(T) -> M + 'static,
    {
        Self::Ui(ui::task::Task::blocking(work, then))
    }

    /// Decode off-thread, upload on the main thread, get a TextureHandle back.
    pub fn load_image<W, F>(loader: W, then: F) -> Self
    where
        W: FnOnce() -> ui::task::RawImage + Send + 'static,
        F: FnOnce(ui::render::texture::TextureHandle) -> M + 'static,
    {
        Self::Ui(ui::task::Task::load_image(loader, then))
    }

    pub fn map<N: Send + 'static>(self, f: impl Fn(M) -> N + Clone + 'static) -> Task<N> {
        match self {
            Task::None => Task::None,
            Task::Batch(v) => Task::Batch(v.into_iter().map(|t| t.map(f.clone())).collect()),
            Task::RedrawTarget => Task::RedrawTarget,
            Task::RedrawModule => Task::RedrawModule,
            Task::ExitModule => Task::ExitModule,
            Task::ExitOrbit => Task::ExitOrbit,
            Task::Ui(t) => Task::Ui(t.map(f)),
        }
    }
}
impl<M: Send + 'static> Task<M> {
    /// Run a future off-thread and feed its output back as a message.
    ///
    /// Prefer [`Task::perform`], which lets the work resolve to something off-thread
    /// than `M` and does the conversion on the main thread.
    pub fn spawn<F>(fut: F) -> Self
    where
        F: Future<Output = M> + Send + 'static,
    {
        Self::Ui(ui::task::Task::perform(fut, |m| m))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendError {
    Disconnected,
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "SubscriptionSender: failed to send message (receiver dropped)"
        )
    }
}

impl std::error::Error for SendError {}

pub struct SubscriptionSender<M> {
    pub(crate) inner: Arc<dyn Fn(M) -> Result<(), SendError> + Send + Sync + 'static>,
}

impl<M: Send + 'static> SubscriptionSender<M> {
    #[doc(hidden)]
    pub fn new(f: Arc<dyn Fn(M) -> Result<(), SendError> + Send + Sync + 'static>) -> Self {
        Self { inner: f }
    }

    pub fn send(&self, msg: M) -> Result<(), SendError> {
        (self.inner)(msg)
    }
}

pub type BoxStreamFactory<M> =
    Box<dyn FnOnce(SubscriptionSender<M>) -> BoxFuture<()> + Send + 'static>;

pub enum Subscription<M: Send + 'static> {
    None,
    Batch(Vec<Subscription<M>>),
    Interval { every: Duration, message: M },
    Timeout { after: Duration, message: M },
    SyncedInterval { every: Duration, message: M },
    SyncedTimeout { after: Duration, message: M },
    Stream(BoxStreamFactory<M>),
}

impl<M: Send + 'static> Subscription<M> {
    pub fn stream<F, Fut>(f: F) -> Self
    where
        F: FnOnce(SubscriptionSender<M>) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        Self::Stream(Box::new(|tx| Box::pin(f(tx))))
    }
}

impl<M: Send + Clone + 'static> Clone for Subscription<M> {
    fn clone(&self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Batch(v) => Self::Batch(v.clone()),
            Self::Interval { every, message } => Self::Interval {
                every: *every,
                message: message.clone(),
            },
            Self::Timeout { after, message } => Self::Timeout {
                after: *after,
                message: message.clone(),
            },
            Self::SyncedInterval { every, message } => Self::SyncedInterval {
                every: *every,
                message: message.clone(),
            },
            Self::SyncedTimeout { after, message } => Self::SyncedTimeout {
                after: *after,
                message: message.clone(),
            },
            // FnOnce factories are non-clonable; degrade gracefully.
            Self::Stream(_) => Self::None,
        }
    }
}

pub trait OrbitModule: Default + 'static {
    type Config: Serialize + DeserializeOwned + Default;
    type Message: Send + Clone + 'static;

    fn cleanup<'a>(&mut self, engine: &mut Engine<'a>);

    // Config
    fn validate_config_raw(cfg: &yaml_serde::Value) -> Result<(), String> {
        let _ = cfg;
        Ok(())
    }
    fn validate_config(cfg: Self::Config) -> Result<(), String> {
        let _ = cfg;
        Ok(())
    }
    fn apply_config<'a>(
        &mut self,
        engine: &mut Engine<'a>,
        cfg: Self::Config,
        options: &mut ui::sctk::Options,
    ) -> bool {
        let _ = (engine, cfg, options);
        false
    }

    // UI
    fn update<'a>(
        &mut self,
        ctl: &mut OrbitCtl<'_>,
        tid: Option<ui::graphics::TargetId>,
        engine: &mut Engine<'a>,
        event: &Event<Self::Message>,
    ) -> Task<Self::Message> {
        let _ = (ctl, tid, engine, event);
        Task::None
    }
    fn on_broadcast(
        &mut self,
        ctl: &mut OrbitCtl<'_>,
        tid: Option<ui::graphics::TargetId>,
        key: &'static str,
    ) -> Task<Self::Message> {
        let _ = (ctl, tid, key);
        Task::None
    }
    fn view(&self, tid: &ui::graphics::TargetId, theme: &ui::theme::Theme) -> Element;

    fn subscriptions(&self) -> Subscription<Self::Message> {
        Subscription::None
    }
}
