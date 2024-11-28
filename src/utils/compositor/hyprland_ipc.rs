use std::env;
use std::path::PathBuf;
use std::sync::{Arc, Mutex as StdMutex};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, ReadHalf, WriteHalf};
use tokio::net::UnixStream;
use tokio::sync::Mutex as AsyncMutex;
use tokio::task;

use super::Monitor;

#[derive(Debug, Clone)]
pub enum HyprlandEvent {
    MonitorAdded(Monitor),
    MonitorRemoved(String),
    ConfigReloaded,
}

type EventCallback = Arc<dyn Fn(HyprlandEvent) + Send + Sync>;

pub struct HyprlandIpc {
    command_write: Arc<AsyncMutex<WriteHalf<UnixStream>>>,
    command_read: Arc<AsyncMutex<BufReader<ReadHalf<UnixStream>>>>,

    event_callbacks: Arc<StdMutex<Vec<EventCallback>>>,
}

impl HyprlandIpc {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let his = env::var("HYPRLAND_INSTANCE_SIGNATURE")
            .map_err(|_| "HYPRLAND_INSTANCE_SIGNATURE not set")?;

        let runtime_dir = env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
        let base_path = PathBuf::from(runtime_dir)
            .join("hypr")
            .join(&his);

        let command_socket_path = base_path.join(".socket.sock");
        let event_socket_path = base_path.join(".socket2.sock");

        let command_stream = UnixStream::connect(&command_socket_path).await?;
        let (cmd_read, cmd_write) = tokio::io::split(command_stream);
        let command_write = Arc::new(AsyncMutex::new(cmd_write));
        let command_read = Arc::new(AsyncMutex::new(BufReader::new(cmd_read)));

        let event_stream = UnixStream::connect(&event_socket_path).await?;

        let event_callbacks = Arc::new(StdMutex::new(Vec::new()));

        let ipc = HyprlandIpc {
            command_write: command_write.clone(),
            command_read: command_read.clone(),
            event_callbacks: event_callbacks.clone(),
        };

        ipc.start_event_loop(event_stream);

        Ok(ipc)
    }

    pub async fn send_command(&self, command: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let command = if command.ends_with('\n') {
            command.to_string()
        } else {
            format!("{}\n", command)
        };

        {
            let mut write_half = self.command_write.lock().await;
            write_half.write_all(command.as_bytes()).await?;
            write_half.flush().await?;
        }

        let mut response = String::new();
        {
            let mut read_half = self.command_read.lock().await;
            read_half.read_to_string(&mut response).await?;
        }

        Ok(response.trim().to_string())
    }

    pub async fn send_command_json<T>(&self, command: &str) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned,
    {
        let response = self.send_command(&format!("j/{}", command)).await?;
        let parsed: T = serde_json::from_str(&response)?;
        Ok(parsed)
    }

    pub fn register_event_callback<F>(&self, callback: F)
    where
        F: Fn(HyprlandEvent) + Send + Sync + 'static,
    {
        let callback = Arc::new(callback) as EventCallback;
        let mut callbacks = self.event_callbacks.lock().unwrap();
        callbacks.push(callback);
    }

    fn start_event_loop(&self, event_stream: UnixStream) {
        let event_callbacks = self.event_callbacks.clone();

        task::spawn(async move {
            let reader = BufReader::new(event_stream);
            let mut lines = reader.lines();

            while let Ok(Some(line)) = lines.next_line().await {
                if let Some((event, data)) = line.split_once(">>") {
                    let hypr_event = match event {
                        "monitoradded" => {
                            HyprlandEvent::MonitorAdded(Monitor {
                                id: 0,
                                name: data.to_string(),
                                description: String::new(),
                            })
                        }
                        "monitoraddedv2" => {
                            let parts: Vec<&str> = data.split(',').collect();
                            if parts.len() >= 3 {
                                if let Ok(id) = parts[0].parse::<i32>() {
                                    HyprlandEvent::MonitorAdded(Monitor {
                                        id,
                                        name: parts[1].to_string(),
                                        description: parts[2].to_string(),
                                    })
                                } else {
                                    continue;
                                }
                            } else {
                                continue;
                            }
                        }
                        "monitorremoved" => {
                            HyprlandEvent::MonitorRemoved(data.to_string())
                        }
                        "monitorremovedv2" => {
                            let parts: Vec<&str> = data.split(',').collect();
                            if parts.len() >= 2 {
                                HyprlandEvent::MonitorRemoved(parts[1].to_string())
                            } else {
                                continue;
                            }
                        }
                        "configreloaded" => HyprlandEvent::ConfigReloaded,
                        // Add more event mappings as needed
                        _ => continue,
                    };

                    let callbacks = {
                        let cb = event_callbacks.lock().unwrap().clone();
                        cb
                    };
                    for cb in callbacks {
                        cb(hypr_event.clone());
                    }
                }
            }
        });
    }
}