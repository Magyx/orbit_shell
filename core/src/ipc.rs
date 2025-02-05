use config::{Command, Message};
use std::{
    sync::Arc,
    time::Duration,
};
use tokio::{
    fs,
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::{UnixListener, UnixStream},
    sync::mpsc::Sender,
    task,
};
use tokio_util::sync::CancellationToken;

pub const SOCKET: &str = "/tmp/orbit_shell.sock";

pub async fn run(
    tx: Sender<Message>,
    token: Arc<CancellationToken>,
) {
    _ = fs::remove_file(SOCKET).await;

    let listener = match UnixListener::bind(SOCKET) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to bind IPC socket: {e}");
            return;
        }
    };

    loop {
        if token.is_cancelled() {
            break;
        }

        tokio::select! {
            accept_res = listener.accept() => match accept_res {
                Ok((stream, _addr)) => {
                    let token = Arc::clone(&token);
                    let tx = tx.clone();
                    task::spawn(async move {
                        handle_client_async(stream, tx, token).await;
                    });
                }
                Err(e) => {
                    eprintln!("IPC connection failed: {e}");
                    break;
                }
            },
            _ = tokio::time::sleep(Duration::from_millis(31)) => (),
        }
    }
}

async fn handle_client_async(
    mut stream: UnixStream,
    tx: Sender<Message>,
    token: Arc<CancellationToken>,
) {
    let (reader, mut writer) = stream.split();
    let mut buf_reader = BufReader::new(reader);
    let mut line = String::new();

    while let Ok(n) = buf_reader.read_line(&mut line).await {
        if n == 0 {
            break;
        }

        let command_str = line.trim();
        let response = match command_str.parse::<Command>() {
            Ok(cmd) => match cmd {
                Command::Reload => {
                    println!("Reloading configuration...");
                    _ = tx.try_send(Message::Config);
                    "Configuration reloaded\n".to_string()
                }
                Command::Exit => {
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

pub async fn send_command(command: Command) -> Result<String, String> {
    match UnixStream::connect(SOCKET).await {
        Ok(mut stream) => {
            stream
                .write_all(command.to_string().as_bytes())
                .await
                .map_err(|e| format!("Failed to send command: {}", e))?;
            stream
                .write_all(b"\n")
                .await
                .map_err(|e| format!("Failed to send newline: {}", e))?;

            println!("written to socket");

            let mut response = String::new();
            stream
                .read_to_string(&mut response)
                .await
                .map_err(|e| format!("Failed to read response: {}", e))?;
            Ok(response.trim_end().to_string())
        }
        Err(_) => {
            Err("Orbit is not running!\nStart Orbit by running without commands!".to_string())
        }
    }
}
