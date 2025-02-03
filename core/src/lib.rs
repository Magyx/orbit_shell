use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::{fs, task};
use tokio_util::sync::CancellationToken;

pub const IPC_SOCKET: &str = "/tmp/orbit_shell.sock";

#[derive(Debug)]
pub enum IpcCommand {
    Reload,
    Exit,
}

impl std::str::FromStr for IpcCommand {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "reload" => Ok(IpcCommand::Reload),
            "exit" => Ok(IpcCommand::Exit),
            _ => Err(format!("Unknown command: {}", s)),
        }
    }
}

pub struct ShellCore {
    cancelation_token: Arc<CancellationToken>,
}

impl ShellCore {
    pub fn new() -> Self {
        Self {
            cancelation_token: Arc::new(CancellationToken::new()),
        }
    }

    pub async fn run(&self) {
        let token = Arc::clone(&self.cancelation_token);

        let ipc_thread = tokio::task::spawn(start_ipc_server(token));

        while !self.cancelation_token.is_cancelled() {
            self.handle_compositor_events();
            self.update_ui();
            tokio::time::sleep(Duration::from_millis(16)).await;
        }

        ipc_thread.await.unwrap();
    }

    fn handle_compositor_events(&self) {
        // TODO: Implement any monitor disconnects
    }

    fn update_ui(&self) {
        // TODO: Call every ui draw from plugins
    }
}

pub async fn send_command(command: &str) -> Result<String, String> {
    match UnixStream::connect(IPC_SOCKET).await {
        Ok(mut stream) => {
            stream
                .write_all(command.as_bytes())
                .await
                .map_err(|e| format!("Failed to send command: {}", e))?;
            stream
                .write_all(b"\n")
                .await
                .map_err(|e| format!("Failed to send newline: {}", e))?;

            let mut response = String::new();
            stream
                .read_to_string(&mut response)
                .await
                .map_err(|e| format!("Failed to read response: {}", e))?;
            Ok(response.trim_end().to_string())
        }
        Err(e) => Err(format!("Failed to connect to IPC server: {}", e)),
    }
}

async fn start_ipc_server(token: Arc<CancellationToken>) {
    _ = fs::remove_file(IPC_SOCKET).await;

    let listener = match UnixListener::bind(IPC_SOCKET) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to bind IPC socket: {e}");
            return;
        }
    };

    println!("IPC Server running at {IPC_SOCKET}");

    loop {
        if token.is_cancelled() {
            break;
        }

        tokio::select! {
            accept_res = listener.accept() => {
                match accept_res {
                    Ok((stream, _addr)) => {
                        let token = Arc::clone(&token);
                        task::spawn(async move {
                            handle_client_async(stream, token).await;
                        });
                    }
                    Err(e) => {
                        eprintln!("IPC connection failed: {e}");
                        break;
                    }
                }
            }

            _ = tokio::time::sleep(Duration::from_millis(31)) => {
            }
        }
    }

    println!("IPC server shutting down");
}

async fn handle_client_async(mut stream: UnixStream, token: Arc<CancellationToken>) {
    let (reader, mut writer) = stream.split();
    let mut buf_reader = BufReader::new(reader);
    let mut line = String::new();

    while let Ok(n) = buf_reader.read_line(&mut line).await {
        if n == 0 {
            break;
        }

        let command_str = line.trim();
        let response = match command_str.parse::<IpcCommand>() {
            Ok(cmd) => match cmd {
                IpcCommand::Reload => {
                    println!("Reloading configuration...");
                    "Configuration reloaded\n".to_string()
                }
                IpcCommand::Exit => {
                    println!("Exiting shell...");
                    token.cancel();
                    "Exited\n".to_string()
                }
            },
            Err(err) => format!("{err}\n"),
        };

        if let Err(e) = writer.write_all(response.as_bytes()).await {
            eprintln!("Failed to write to client: {e}");
            break;
        }

        line.clear();
    }
}
