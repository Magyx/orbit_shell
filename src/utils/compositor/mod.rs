mod hyprland_ipc;
mod hyprland;

pub use hyprland::Hyprland;

use async_trait::async_trait;
use serde::Deserialize;
use once_cell::sync::OnceCell;
use std::sync::Arc;

static COMPOSITOR: OnceCell<Arc<dyn WaylandCompositor + Send + Sync>> = OnceCell::new();

pub struct Compositor {}

impl Compositor {
    pub async fn initialize() {
        if COMPOSITOR.get().is_some() {
            return;
        }

        let compositor = if Hyprland::is_available() {
            Hyprland::new().await.map_err(|_| ())
        } else {
            Err(())
        }
        .expect("Failed to initialize compositor");

        _ = COMPOSITOR.set(Arc::new(compositor));
    }

    pub fn get() -> &'static Arc<dyn WaylandCompositor + Send + Sync> {
        COMPOSITOR.get().expect("Compositor is not initialized. Call Compositor::initialize().await first.")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Monitor {
    pub id: i32,
    pub name: String,
    pub description: String,
}

#[async_trait]
pub trait WaylandCompositor {
    async fn get_monitors(&self) -> Result<Vec<Monitor>, Box<dyn std::error::Error + Send + Sync>>;

    fn on_monitor_connected(&self, callback: Box<dyn Fn(Monitor) + Send + Sync + 'static>);

    fn on_monitor_disconnected(&self, callback: Box<dyn Fn(String) + Send + Sync + 'static>);

    fn on_config_update(&self, callback: Box<dyn Fn() + Send + Sync + 'static>);
}
