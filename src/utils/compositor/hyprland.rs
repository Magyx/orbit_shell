use std::sync::{Arc, Mutex as StdMutex};
use async_trait::async_trait;

use super::{Monitor, WaylandCompositor};
use super::hyprland_ipc::{HyprlandEvent, HyprlandIpc};

pub struct Hyprland {
    ipc: Arc<HyprlandIpc>,

    monitor_connected_callbacks: Arc<StdMutex<Vec<Arc<dyn Fn(Monitor) + Send + Sync>>>>,
    monitor_disconnected_callbacks: Arc<StdMutex<Vec<Arc<dyn Fn(String) + Send + Sync>>>>,
    config_update_callbacks: Arc<StdMutex<Vec<Arc<dyn Fn() + Send + Sync>>>>,
}

impl Hyprland {
    pub fn is_available() -> bool {
        std::env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok() && std::env::var("XDG_RUNTIME_DIR").is_ok()
    }

    pub async fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        if !Self::is_available() {
            return Err("No Hyprland available".into());
        }

        let ipc = HyprlandIpc::new().await?;
        let ipc = Arc::new(ipc);

        let monitor_connected_callbacks = Arc::new(StdMutex::new(Vec::new()));
        let monitor_disconnected_callbacks = Arc::new(StdMutex::new(Vec::new()));
        let config_update_callbacks = Arc::new(StdMutex::new(Vec::new()));

        let compositor = Hyprland {
            ipc: ipc.clone(),
            monitor_connected_callbacks: monitor_connected_callbacks.clone(),
            monitor_disconnected_callbacks: monitor_disconnected_callbacks.clone(),
            config_update_callbacks: config_update_callbacks.clone(),
        };

        // Register internal callbacks with HyprlandIpc to handle events.
        {
            let monitor_connected_callbacks = monitor_connected_callbacks.clone();
            ipc.register_event_callback(move |event| {
                if let HyprlandEvent::MonitorAdded(monitor) = event {
                    let callbacks = {
                        let cb = monitor_connected_callbacks.lock().unwrap().clone();
                        cb
                    };
                    for cb in callbacks {
                        cb(monitor.clone());
                    }
                }
            });

            let monitor_disconnected_callbacks = monitor_disconnected_callbacks.clone();
            ipc.register_event_callback(move |event| {
                if let HyprlandEvent::MonitorRemoved(name) = event {
                    let callbacks = {
                        let cb = monitor_disconnected_callbacks.lock().unwrap().clone();
                        cb
                    };
                    for cb in callbacks {
                        cb(name.clone());
                    }
                }
            });

            let config_update_callbacks = config_update_callbacks.clone();
            ipc.register_event_callback(move |event| {
                if let HyprlandEvent::ConfigReloaded = event {
                    let callbacks = {
                        let cb = config_update_callbacks.lock().unwrap().clone();
                        cb
                    };
                    for cb in callbacks {
                        cb();
                    }
                }
            });
        }

        Ok(compositor)
    }
}

#[async_trait]
impl WaylandCompositor for Hyprland {
    async fn get_monitors(&self) -> Result<Vec<Monitor>, Box<dyn std::error::Error + Send + Sync>> {
        self.ipc.send_command_json::<Vec<Monitor>>("monitors").await
    }

    fn on_monitor_connected(&self, callback: Box<dyn Fn(Monitor) + Send + Sync + 'static>)
    {
        let mut callbacks = self.monitor_connected_callbacks.lock().unwrap();
        callbacks.push(Arc::new(callback));
    }

    fn on_monitor_disconnected(&self, callback: Box<dyn Fn(String) + Send + Sync + 'static>)
    {
        let mut callbacks = self.monitor_disconnected_callbacks.lock().unwrap();
        callbacks.push(Arc::new(callback));
    }

    fn on_config_update(&self, callback: Box<dyn Fn() + Send + Sync + 'static>)
    {
        let mut callbacks = self.config_update_callbacks.lock().unwrap();
        callbacks.push(Arc::new(callback));
    }
}
